//! PageStack — 页面历史栈，管理导航状态与页面生命周期。
//!
//! PageStack 直接持有泛型 P: Page（而非 Box<dyn ErasedPage>），
//! 这确保 Navigator 能对当前页面调用 view()/update()/subscription()，
//! 且应用层获得静态类型的 Element<M>（无类型擦除开销）。

use crate::cache::CachePolicy;
use crate::page::Page;
use crate::route::Route;

/// 页面生命周期状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LifecycleState {
    /// 页面创建
    Created,
    /// 当前显示
    Active,
    /// 后台隐藏
    Suspended,
    /// 已销毁
    Destroyed,
}

/// 页面栈条目 — 仅包含元数据，用于公开 API。
#[derive(Debug, Clone)]
pub struct PageEntry<R: Route> {
    pub route: R,
    pub state: LifecycleState,
    pub cache: CachePolicy,
}

impl<R: Route> PageEntry<R> {
    pub fn new(route: R, cache: CachePolicy) -> Self {
        Self {
            route,
            state: LifecycleState::Created,
            cache,
        }
    }
}

impl<R: Route, P: Page> From<&PageInstance<R, P>> for PageEntry<R> {
    fn from(instance: &PageInstance<R, P>) -> Self {
        Self {
            route: instance.route.clone(),
            state: instance.state,
            cache: instance.cache,
        }
    }
}

/// 页面实例 — 包含路由、页面对象、缓存策略和生命周期状态。
///
/// 这是 PageStack 的基本存储单元。
/// 泛型 P 直接持有具体页面类型（非 Box<dyn ErasedPage>），
/// 确保 view()/update()/subscription() 静态分发。
pub struct PageInstance<R: Route, P: Page> {
    pub(crate) route: R,
    pub(crate) page: P,
    pub(crate) cache: CachePolicy,
    pub(crate) state: LifecycleState,
}

impl<R: Route, P: Page> PageInstance<R, P> {
    pub fn new(route: R, page: P, cache: CachePolicy) -> Self {
        Self {
            route,
            page,
            cache,
            state: LifecycleState::Created,
        }
    }

    /// 创建带指定生命周期状态的实例。
    pub fn with_state(route: R, page: P, cache: CachePolicy, state: LifecycleState) -> Self {
        Self {
            route,
            page,
            cache,
            state,
        }
    }

    /// 路由引用。
    pub fn route(&self) -> &R {
        &self.route
    }

    /// 页面不可变引用。
    pub fn page(&self) -> &P {
        &self.page
    }

    /// 页面可变引用。
    pub fn page_mut(&mut self) -> &mut P {
        &mut self.page
    }

    /// 缓存策略。
    pub fn cache(&self) -> CachePolicy {
        self.cache
    }

    /// 生命周期状态。
    pub fn state(&self) -> LifecycleState {
        self.state
    }
}

/// 页面历史栈 — 持有 PageInstance（含页面对象）。
///
/// 管理页面导航历史（push/pop/replace/reset），
/// 并维护每个页面的生命周期状态。
pub struct PageStack<R: Route, P: Page> {
    entries: Vec<PageInstance<R, P>>,
}

impl<R: Route, P: Page> PageStack<R, P> {
    /// 创建新栈，以 root 实例为初始页面。
    pub fn new(root: PageInstance<R, P>) -> Self {
        let mut instance = root;
        instance.state = LifecycleState::Active;
        Self {
            entries: vec![instance],
        }
    }

    /// 入栈新页面实例，挂起当前页面。
    pub fn push(&mut self, mut instance: PageInstance<R, P>) {
        // 当前页面挂起
        if let Some(current) = self.entries.last_mut() {
            current.state = LifecycleState::Suspended;
        }
        instance.state = LifecycleState::Active;
        self.entries.push(instance);
    }

    /// 出栈（返回上一页），返回被移除的页面实例。
    pub fn pop(&mut self) -> Option<PageInstance<R, P>> {
        if self.entries.len() <= 1 {
            return None;
        }
        let removed = self.entries.pop();
        // 恢复上一页
        if let Some(current) = self.entries.last_mut() {
            current.state = LifecycleState::Active;
        }
        removed
    }

    /// 替换当前页面，返回被替换的页面实例。
    pub fn replace(&mut self, mut instance: PageInstance<R, P>) -> Option<PageInstance<R, P>> {
        let removed = self.entries.pop();
        instance.state = LifecycleState::Active;
        self.entries.push(instance);
        removed
    }

    /// 重置栈（清空历史），返回被清除的所有页面实例（不含新 root）。
    ///
    /// 调用方应对返回的实例调用 destroy()。
    pub fn reset(&mut self, root: PageInstance<R, P>) -> Vec<PageInstance<R, P>> {
        let removed = std::mem::take(&mut self.entries);
        let mut instance = root;
        instance.state = LifecycleState::Active;
        self.entries.push(instance);
        removed
    }

    /// 当前页面路由。
    pub fn current(&self) -> Option<&R> {
        self.entries.last().map(|e| &e.route)
    }

    /// 当前页面实例（不可变引用）。
    pub fn current_instance(&self) -> Option<&PageInstance<R, P>> {
        self.entries.last()
    }

    /// 当前页面实例（可变引用）。
    pub fn current_instance_mut(&mut self) -> Option<&mut PageInstance<R, P>> {
        self.entries.last_mut()
    }

    /// 当前页面条目（元数据视图）。
    pub fn current_entry(&self) -> Option<PageEntry<R>> {
        self.entries.last().map(PageEntry::from)
    }

    /// 栈深度。
    pub fn depth(&self) -> usize {
        self.entries.len()
    }

    /// 是否可返回（栈深度 > 1）。
    pub fn can_go_back(&self) -> bool {
        self.entries.len() > 1
    }

    /// 所有页面实例（不可变引用）。
    pub fn instances(&self) -> &[PageInstance<R, P>] {
        &self.entries
    }

    /// 所有页面实例（可变引用）。
    pub fn instances_mut(&mut self) -> &mut [PageInstance<R, P>] {
        &mut self.entries
    }
}
