//! Navigator — 页面导航核心引擎。
//!
//! 集成 PageStack、PageCache、PageHost、TaskSupervisor、PageContext，
//! 提供完整的页面导航与生命周期管理。
//!
//! 泛型 R 是 Route 类型，泛型 P 是具体的 Page 类型（通常是用户定义的枚举 Page）。
//! Navigator 直接持有 P（非 Box<dyn ErasedPage>），确保 view()/update()/subscription()
//! 静态分发，无类型擦除开销。

use std::collections::HashMap;

use iced::Task;

use crate::{
    cache::{CachePolicy, PageCache},
    context::PageContext,
    error::NavigatorError,
    host::PageHost,
    page::Page,
    route::Route,
    stack::{LifecycleState, PageEntry, PageInstance, PageStack},
    task::TaskSupervisor,
};

/// 页面导航器 — iced_navigator 的核心。
///
/// 持有 PageStack（页面实例栈）、PageCache（缓存）、PageHost（页面工厂）、
/// TaskSupervisor（任务管理）和 PageContext（运行上下文）。
///
/// 泛型 P 是具体的 Page 类型（通常是用户定义的枚举 Page），
/// 确保 view()/update()/subscription() 静态分发。
pub struct Navigator<R: Route, P: Page> {
    stack: PageStack<R, P>,
    cache: PageCache<R, PageInstance<R, P>>,
    host: PageHost<R, P>,
    task: TaskSupervisor<R>,
    context: PageContext,
    default_cache: CachePolicy,
    /// 生命周期方法返回的待处理 Task，由应用层通过 `drain_page_tasks()` 收集。
    pending_tasks: Vec<iced::Task<P::Message>>,
}

impl<R: Route, P: Page> Navigator<R, P> {
    /// 创建新导航器。
    ///
    /// 返回 `Ok` 如果 root 路由已在 host 中注册，否则返回 `NavigatorError::PageNotFound`。
    pub fn try_new(
        root: R,
        host: PageHost<R, P>,
        context: PageContext,
        default_cache: CachePolicy,
    ) -> Result<Self, NavigatorError> {
        let root_instance = host.create_with_cache(&root, default_cache)?;
        Ok(Self {
            stack: PageStack::new(root_instance),
            cache: PageCache::new(),
            host,
            task: TaskSupervisor::new(),
            context,
            default_cache,
            pending_tasks: Vec::new(),
        })
    }

    /// 入栈新页面。
    ///
    /// 流程: 查 Cache → 未命中则 Host.create → 生命周期 → 入栈
    /// 生命周期方法返回的 Task 被收集到 pending_tasks，由 drain_page_tasks() 取出。
    ///
    /// 生命周期语义：
    /// - 新建实例：`created` → 挂起当前页 → `activated`
    /// - 缓存恢复：仅 `activated`（不重复 `created`，避免重复初始化）
    pub fn push(&mut self, route: R, cache: CachePolicy) -> Result<(), NavigatorError> {
        // 先查缓存
        let (mut instance, from_cache) = match self.cache.take(&route) {
            Some(mut page) => {
                page.cache = cache;
                (page, true)
            }
            None => (self.host.create_with_cache(&route, cache)?, false),
        };

        // created 仅在新建实例时调用（R-1：缓存恢复不重复 created）
        if !from_cache {
            self.pending_tasks
                .push(instance.page.created(&self.context));
        }

        // 挂起当前页面（调用 deactivated）
        if let Some(current) = self.stack.current_instance_mut() {
            current.page.deactivated();
        }

        // 激活新页面
        self.pending_tasks
            .push(instance.page.activated(&self.context));

        self.stack.push(instance);
        Ok(())
    }

    /// 返回上一页。
    ///
    /// 根据 CachePolicy 决定保留或销毁当前页面。
    /// - Destroy: 调用 destroyed，页面实例被丢弃，条目状态为 Destroyed
    /// - KeepAlive/Lru: 存入缓存，条目状态为 Suspended；
    ///   若触发 LRU 淘汰，被淘汰页面补调 destroyed()
    pub fn back(&mut self) -> Option<PageEntry<R>> {
        let mut removed = self.stack.pop()?;

        // 取消该页面的所有任务（用 R 作为 key，避免 format! 字符串冲突）
        self.task.cancel_page(&removed.route);

        // 离开页面：调用 deactivated
        removed.page.deactivated();

        // 按 CachePolicy 处置，并构造状态准确的条目（R-7）
        let entry = match removed.cache {
            CachePolicy::Destroy => {
                removed.state = LifecycleState::Destroyed;
                removed.page.destroyed();
                PageEntry::from(&removed)
                // removed 在此被丢弃，页面实例释放
            }
            CachePolicy::KeepAlive | CachePolicy::Lru(_) => {
                removed.state = LifecycleState::Suspended;
                // 先构造条目（状态已更新，R-7），再移入缓存
                let entry = PageEntry::from(&removed);
                let policy = removed.cache;
                // 存入缓存；若返回被淘汰条目，补调 destroyed()（R-2）
                if let Some((_, mut evicted, _)) =
                    self.cache.insert(removed.route.clone(), removed, policy)
                {
                    evicted.page.destroyed();
                }
                entry
            }
        };

        self.reactivate_previous();
        Some(entry)
    }

    /// 恢复上一页：调用 activated（back/replace 共用）。
    fn reactivate_previous(&mut self) {
        if let Some(current) = self.stack.current_instance_mut() {
            self.pending_tasks
                .push(current.page.activated(&self.context));
        }
    }

    /// 替换当前页面。
    ///
    /// 时序：先挂起旧页（deactivated），再激活新页（activated）。
    /// 被替换页按其自身 CachePolicy 处置：Destroy 销毁，KeepAlive/Lru 入缓存。
    /// 缓存命中的新页面不重复调用 created。
    pub fn replace(&mut self, route: R, cache: CachePolicy) -> Result<(), NavigatorError> {
        // 先查缓存，未命中则创建
        let (mut instance, from_cache) = match self.cache.take(&route) {
            Some(mut page) => {
                page.cache = cache;
                (page, true)
            }
            None => (self.host.create_with_cache(&route, cache)?, false),
        };

        // created 仅在新建实例时调用
        if !from_cache {
            self.pending_tasks
                .push(instance.page.created(&self.context));
        }

        // O-1 时序：先挂起旧页，再激活新页
        if let Some(mut removed) = self.stack.replace(instance) {
            removed.page.deactivated();
            // 取消该页面任务
            self.task.cancel_page(&removed.route);
            // 按自身策略处置被替换页
            match removed.cache {
                CachePolicy::Destroy => {
                    removed.state = LifecycleState::Destroyed;
                    removed.page.destroyed();
                }
                CachePolicy::KeepAlive | CachePolicy::Lru(_) => {
                    removed.state = LifecycleState::Suspended;
                    let policy = removed.cache;
                    if let Some((_, mut evicted, _)) =
                        self.cache.insert(removed.route.clone(), removed, policy)
                    {
                        evicted.page.destroyed();
                    }
                }
            }
        }

        // 激活新页面
        if let Some(current) = self.stack.current_instance_mut() {
            self.pending_tasks
                .push(current.page.activated(&self.context));
        }
        Ok(())
    }

    /// 重置导航栈（清空历史，设置 root）。
    ///
    /// 先验证 root 可创建，再执行清理操作，避免 root 创建失败时导航器损坏。
    /// 栈内页面与缓存中的页面均被销毁（destroyed）；
    /// 已挂起（Suspended）的页面不重复调用 deactivated。
    /// 返回 `Err` 如果 root 路由未注册。
    pub fn reset(&mut self, route: R) -> Result<(), NavigatorError> {
        // 先创建 root 实例，验证成功后再做清理
        let root_instance = self.host.create_with_cache(&route, self.default_cache)?;

        self.task.cancel_all();

        let removed = self.stack.reset(root_instance);

        // 对所有被清除的栈内页面调用 destroyed；
        // O-2：仅 Active 页面调用 deactivated（挂起页已在 push 时 deactivated）
        for mut inst in removed {
            if inst.state == LifecycleState::Active {
                inst.page.deactivated();
            }
            inst.page.destroyed();
        }

        // R-2：排空缓存，对缓存中的页面补调 destroyed()
        for (_, mut inst, _) in self.cache.drain() {
            inst.page.destroyed();
        }

        // 激活新 root（新建实例：created + activated）
        if let Some(current) = self.stack.current_instance_mut() {
            self.pending_tasks.push(current.page.created(&self.context));
            self.pending_tasks
                .push(current.page.activated(&self.context));
        }
        Ok(())
    }

    /// 当前页面路由。
    pub fn current(&self) -> Option<&R> {
        self.stack.current()
    }

    /// 当前页面实例（不可变引用）。
    pub fn current_instance(&self) -> Option<&PageInstance<R, P>> {
        self.stack.current_instance()
    }

    /// 当前页面实例（可变引用）。
    pub fn current_instance_mut(&mut self) -> Option<&mut PageInstance<R, P>> {
        self.stack.current_instance_mut()
    }

    /// 栈深度。
    pub fn depth(&self) -> usize {
        self.stack.depth()
    }

    /// 是否可返回。
    pub fn can_go_back(&self) -> bool {
        self.stack.can_go_back()
    }

    /// 注册页面工厂。
    pub fn register_factory(&mut self, route: R, factory: impl Fn() -> P + 'static) {
        self.host.registry_mut().register_factory(route, factory);
    }

    /// 任务管理器（不可变引用）。
    pub fn tasks(&self) -> &TaskSupervisor<R> {
        &self.task
    }

    /// 任务管理器（可变引用）。
    pub fn tasks_mut(&mut self) -> &mut TaskSupervisor<R> {
        &mut self.task
    }

    /// 页面上下文（不可变引用）。
    pub fn context(&self) -> &PageContext {
        &self.context
    }

    /// 页面上下文（可变引用）。
    pub fn context_mut(&mut self) -> &mut PageContext {
        &mut self.context
    }

    /// 默认缓存策略。
    pub fn default_cache(&self) -> CachePolicy {
        self.default_cache
    }

    /// 注册占位任务，返回任务 ID。
    pub fn spawn_task(&mut self) -> Option<uuid::Uuid> {
        let route = self.current()?.clone();
        let id = self.task.spawn_id(route);
        Some(id)
    }

    /// 取消当前页面的所有任务。
    pub fn cancel_current_tasks(&mut self) {
        if let Some(route) = self.current().cloned() {
            self.task.cancel_page(&route);
        }
    }

    /// 取出生命周期方法返回的待处理 Task。
    ///
    /// 应用层应在每次 `update` 调用后调用此方法，
    /// 将收集到的 Task 合并到 `iced::Task::batch` 中执行。
    ///
    /// 例如：`commands.extend(nav.drain_page_tasks());`
    pub fn drain_page_tasks(&mut self) -> Vec<Task<P::Message>> {
        std::mem::take(&mut self.pending_tasks)
    }
}

/// 嵌套导航器 — 支持 Navigator Tree。
///
/// 每个嵌套导航器独立管理自己的路由栈。
/// 子导航器用 HashMap 存储，O(1) 查找。
pub struct NestedNavigator<R: Route, P: Page> {
    root: Navigator<R, P>,
    children: HashMap<R, Navigator<R, P>>,
}

impl<R: Route, P: Page> NestedNavigator<R, P> {
    pub fn new(root: Navigator<R, P>) -> Self {
        Self {
            root,
            children: HashMap::new(),
        }
    }

    /// 添加子导航器。
    pub fn add_child(&mut self, route: R, child: Navigator<R, P>) {
        self.children.insert(route, child);
    }

    pub fn root(&self) -> &Navigator<R, P> {
        &self.root
    }

    pub fn root_mut(&mut self) -> &mut Navigator<R, P> {
        &mut self.root
    }

    pub fn child(&self, route: &R) -> Option<&Navigator<R, P>> {
        self.children.get(route)
    }

    pub fn child_mut(&mut self, route: &R) -> Option<&mut Navigator<R, P>> {
        self.children.get_mut(route)
    }
}
