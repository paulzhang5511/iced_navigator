//! 集成测试 — 缓存策略端到端验证。
//!
//! 验证 SC-2: KeepAlive 页面离开后再次进入时保留状态
//! 验证 SC-1: Lru 容量真正生效（C-1）
//! 验证 SC-4: 缓存恢复不重复 created（R-1）
//! 验证 SC-10: back 返回条目状态准确（R-7）

use iced::widget::text;
use iced::{Element, Subscription, Task};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum AppRoute {
    Home,
    User(u64),
}

#[derive(Debug, Clone)]
enum AppMessage {
    Home(HomeMessage),
    User(UserMessage),
}

#[derive(Default)]
struct HomePage;

#[derive(Debug, Clone)]
enum HomeMessage {}

impl Page for HomePage {
    type Message = HomeMessage;
    fn update(&mut self, _: HomeMessage) -> Task<HomeMessage> {
        Task::none()
    }
    fn view(&self) -> Element<'_, HomeMessage> {
        text("home").into()
    }
}

/// 共享观察钩子 — 工厂捕获同一份，可跨实例观察生命周期调用
#[derive(Default, Clone)]
struct UserHooks {
    /// 销毁计数（观察被淘汰/销毁实例的 destroyed 调用）
    destroyed: Arc<AtomicUsize>,
    /// 全局时序计数器（deactivated/activated 调用顺序）
    seq: Arc<AtomicUsize>,
    /// 最近一次 deactivated 的时序值
    last_deactivated_seq: Arc<AtomicUsize>,
    /// 最近一次 activated 的时序值
    last_activated_seq: Arc<AtomicUsize>,
    /// deactivated 总调用次数
    deactivated_total: Arc<AtomicUsize>,
}

#[derive(Default)]
struct UserPage {
    count: i32,
    created_count: usize,
    activated_count: usize,
    deactivated_count: usize,
    hooks: UserHooks,
}

#[derive(Debug, Clone)]
enum UserMessage {
    Increment,
}

impl Page for UserPage {
    type Message = UserMessage;
    fn created(&mut self, _ctx: &PageContext) -> Task<UserMessage> {
        self.created_count += 1;
        Task::none()
    }
    fn activated(&mut self, _ctx: &PageContext) -> Task<UserMessage> {
        self.activated_count += 1;
        let s = self.hooks.seq.fetch_add(1, Ordering::SeqCst) + 1;
        self.hooks.last_activated_seq.store(s, Ordering::SeqCst);
        Task::none()
    }
    fn deactivated(&mut self) {
        self.deactivated_count += 1;
        let s = self.hooks.seq.fetch_add(1, Ordering::SeqCst) + 1;
        self.hooks.last_deactivated_seq.store(s, Ordering::SeqCst);
        self.hooks.deactivated_total.fetch_add(1, Ordering::SeqCst);
    }
    fn destroyed(&mut self) {
        self.hooks.destroyed.fetch_add(1, Ordering::SeqCst);
    }
    fn update(&mut self, _message: UserMessage) -> Task<UserMessage> {
        match _message {
            UserMessage::Increment => self.count += 1,
        }
        Task::none()
    }
    fn view(&self) -> Element<'_, UserMessage> {
        text(format!("count: {}", self.count)).into()
    }
}

enum AppPage {
    Home(HomePage),
    User(UserPage),
}

impl Page for AppPage {
    type Message = AppMessage;

    fn created(&mut self, ctx: &PageContext) -> Task<AppMessage> {
        match self {
            AppPage::Home(p) => p.created(ctx).map(AppMessage::Home),
            AppPage::User(p) => p.created(ctx).map(AppMessage::User),
        }
    }

    fn activated(&mut self, ctx: &PageContext) -> Task<AppMessage> {
        match self {
            AppPage::Home(p) => p.activated(ctx).map(AppMessage::Home),
            AppPage::User(p) => p.activated(ctx).map(AppMessage::User),
        }
    }

    fn deactivated(&mut self) {
        match self {
            AppPage::Home(p) => p.deactivated(),
            AppPage::User(p) => p.deactivated(),
        }
    }

    fn destroyed(&mut self) {
        match self {
            AppPage::Home(p) => p.destroyed(),
            AppPage::User(p) => p.destroyed(),
        }
    }

    fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match (self, message) {
            (AppPage::Home(p), AppMessage::Home(m)) => p.update(m).map(AppMessage::Home),
            (AppPage::User(p), AppMessage::User(m)) => p.update(m).map(AppMessage::User),
            _ => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        match self {
            AppPage::Home(p) => p.view().map(AppMessage::Home),
            AppPage::User(p) => p.view().map(AppMessage::User),
        }
    }

    fn subscription(&self) -> Subscription<AppMessage> {
        match self {
            AppPage::Home(p) => p.subscription().map(AppMessage::Home),
            AppPage::User(p) => p.subscription().map(AppMessage::User),
        }
    }
}

fn user_page(hooks: UserHooks) -> AppPage {
    AppPage::User(UserPage {
        hooks,
        ..Default::default()
    })
}

fn make_navigator() -> Navigator<AppRoute, AppPage> {
    NavigatorBuilder::new()
        .route(AppRoute::Home, || AppPage::Home(HomePage))
        .route(AppRoute::User(0), || AppPage::User(UserPage::default()))
        .root(AppRoute::Home)
        .try_build()
        .unwrap()
}

/// 带共享观察钩子的导航器（可观察被淘汰实例的 destroyed 调用与生命周期时序）
fn make_navigator_with_hooks(
    hooks: UserHooks,
    routes: &[AppRoute],
) -> Navigator<AppRoute, AppPage> {
    let mut builder = NavigatorBuilder::new().route(AppRoute::Home, || AppPage::Home(HomePage));
    for route in routes {
        let h = hooks.clone();
        builder = builder.route(route.clone(), move || user_page(h.clone()));
    }
    builder.root(AppRoute::Home).try_build().unwrap()
}

#[test]
fn test_keepalive_preserves_state() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User(0), CachePolicy::KeepAlive).unwrap();

    // 修改 UserPage 状态
    let _ = nav
        .current_instance_mut()
        .unwrap()
        .page_mut()
        .update(AppMessage::User(UserMessage::Increment));

    // back 后 UserPage 应被缓存
    let _ = nav.back();
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);

    // 再次 push User，应从缓存恢复（状态保留）
    nav.push(AppRoute::User(0), CachePolicy::KeepAlive).unwrap();
    if let AppPage::User(user) = nav.current_instance().unwrap().page() {
        assert_eq!(user.count, 1, "KeepAlive 应保留状态");
    } else {
        panic!("expected UserPage");
    }
}

#[test]
fn test_destroy_loses_state() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User(0), CachePolicy::Destroy).unwrap();

    // 修改 UserPage 状态
    let _ = nav
        .current_instance_mut()
        .unwrap()
        .page_mut()
        .update(AppMessage::User(UserMessage::Increment));

    // back 后 UserPage 被销毁（Destroy 不缓存）
    let _ = nav.back();
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);

    // 再次 push User，应创建新实例（状态重置）
    nav.push(AppRoute::User(0), CachePolicy::Destroy).unwrap();
    if let AppPage::User(user) = nav.current_instance().unwrap().page() {
        assert_eq!(user.count, 0, "Destroy 应重置状态");
    } else {
        panic!("expected UserPage");
    }
}

#[test]
fn test_lru_evicts_oldest() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User(0), CachePolicy::Lru(1)).unwrap();
    assert_eq!(nav.depth(), 2);

    let _ = nav.back();
    assert_eq!(nav.depth(), 1);

    // 再次 push User，应从缓存恢复
    nav.push(AppRoute::User(0), CachePolicy::Lru(1)).unwrap();
    let instance = nav.current_instance().unwrap();
    assert_eq!(*instance.route(), AppRoute::User(0));
}

#[test]
fn test_multiple_push_back_cycle() {
    let mut nav = make_navigator();

    for _ in 0..3 {
        nav.push(AppRoute::User(0), CachePolicy::KeepAlive).unwrap();
        assert_eq!(nav.depth(), 2);
        let _ = nav.back();
        assert_eq!(nav.depth(), 1);
    }

    assert_eq!(nav.current().unwrap(), &AppRoute::Home);
    let instance = nav.current_instance().unwrap();
    let _element = instance.page().view();
}

#[test]
fn test_lru_capacity_evicts() {
    // SC-1（C-1 回归）：Lru(1) 容量真正生效。
    // User(1) 入缓存后，User(2) 入缓存触发淘汰；
    // 再进 User(1) 时应为重建实例（状态归零）。
    let hooks = UserHooks::default();
    let mut nav = make_navigator_with_hooks(hooks, &[AppRoute::User(1), AppRoute::User(2)]);

    nav.push(AppRoute::User(1), CachePolicy::Lru(1)).unwrap();
    let _ = nav
        .current_instance_mut()
        .unwrap()
        .page_mut()
        .update(AppMessage::User(UserMessage::Increment));
    let _ = nav.back(); // User(1) 入缓存

    nav.push(AppRoute::User(2), CachePolicy::Lru(1)).unwrap();
    let _ = nav.back(); // User(2) 入缓存，Lru(1) 应淘汰 User(1)

    nav.push(AppRoute::User(1), CachePolicy::Lru(1)).unwrap();
    if let AppPage::User(user) = nav.current_instance().unwrap().page() {
        assert_eq!(user.count, 0, "User(1) 应已被 LRU 淘汰并重建（状态归零）");
    } else {
        panic!("expected UserPage");
    }
}

#[test]
fn test_evicted_page_destroyed() {
    // SC-1（R-2 之 back 路径）：被 LRU 淘汰的页面 destroyed() 被调用。
    let hooks = UserHooks::default();
    let destroyed = hooks.destroyed.clone();
    let mut nav = make_navigator_with_hooks(hooks, &[AppRoute::User(1), AppRoute::User(2)]);

    nav.push(AppRoute::User(1), CachePolicy::Lru(1)).unwrap();
    let _ = nav.back(); // User(1) 入缓存

    nav.push(AppRoute::User(2), CachePolicy::Lru(1)).unwrap();
    assert_eq!(destroyed.load(Ordering::SeqCst), 0, "此时尚无淘汰");
    let _ = nav.back(); // User(2) 入缓存 → 淘汰 User(1) → destroyed

    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        1,
        "被淘汰的 User(1) 的 destroyed() 应被调用 1 次"
    );
}

#[test]
fn test_keepalive_not_evicted_by_lru() {
    // SC-2：KeepAlive 条目不参与 LRU 淘汰、不占容量。
    let hooks = UserHooks::default();
    let mut nav = make_navigator_with_hooks(
        hooks,
        &[AppRoute::User(1), AppRoute::User(2), AppRoute::User(3)],
    );

    // User(1) KeepAlive 入缓存
    nav.push(AppRoute::User(1), CachePolicy::KeepAlive).unwrap();
    let _ = nav
        .current_instance_mut()
        .unwrap()
        .page_mut()
        .update(AppMessage::User(UserMessage::Increment));
    let _ = nav.back();

    // User(2)、User(3) 以 Lru(1) 先后入缓存，User(2) 被淘汰
    nav.push(AppRoute::User(2), CachePolicy::Lru(1)).unwrap();
    let _ = nav.back();
    nav.push(AppRoute::User(3), CachePolicy::Lru(1)).unwrap();
    let _ = nav.back();

    // User(1) 仍在缓存：恢复后状态保留
    nav.push(AppRoute::User(1), CachePolicy::KeepAlive).unwrap();
    if let AppPage::User(user) = nav.current_instance().unwrap().page() {
        assert_eq!(user.count, 1, "KeepAlive 页面不得被 LRU 淘汰");
    } else {
        panic!("expected UserPage");
    }
}

#[test]
fn test_cache_hit_skips_created() {
    // SC-4（R-1）：缓存恢复只调 activated，不重复 created。
    let mut nav = make_navigator();
    nav.push(AppRoute::User(0), CachePolicy::KeepAlive).unwrap();
    let _ = nav.back();
    nav.push(AppRoute::User(0), CachePolicy::KeepAlive).unwrap();

    if let AppPage::User(user) = nav.current_instance().unwrap().page() {
        assert_eq!(user.created_count, 1, "缓存恢复不得重复调用 created");
        assert_eq!(user.activated_count, 2, "两次进入各调用 activated 一次");
    } else {
        panic!("expected UserPage");
    }
}

#[test]
fn test_back_entry_state() {
    // SC-10（R-7）：back 返回条目的生命周期状态准确。
    let mut nav = make_navigator();

    // Destroy 页：弹出后状态为 Destroyed
    nav.push(AppRoute::User(0), CachePolicy::Destroy).unwrap();
    let entry = nav.back().unwrap();
    assert_eq!(entry.state, LifecycleState::Destroyed);

    // KeepAlive 页：弹出后状态为 Suspended
    nav.push(AppRoute::User(0), CachePolicy::KeepAlive).unwrap();
    let entry = nav.back().unwrap();
    assert_eq!(entry.state, LifecycleState::Suspended);
}

#[test]
fn test_reset_destroys_cached_pages() {
    // SC-5（R-2 之 reset 路径）：reset 时缓存中的页面 destroyed() 被调用。
    let hooks = UserHooks::default();
    let destroyed = hooks.destroyed.clone();
    let mut nav = make_navigator_with_hooks(hooks, &[AppRoute::User(1)]);

    // User(1) 以 KeepAlive 进入缓存
    nav.push(AppRoute::User(1), CachePolicy::KeepAlive).unwrap();
    let _ = nav.back();
    assert_eq!(destroyed.load(Ordering::SeqCst), 0);

    nav.reset(AppRoute::Home).unwrap();
    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        1,
        "缓存中的 User(1) 在 reset 时应被 destroyed"
    );
}

#[test]
fn test_replace_honors_policy_and_order() {
    // SC-11（O-1）：replace 先挂起旧页再激活新页；被替换页按自身策略入缓存。
    let hooks = UserHooks::default();
    let last_deact = hooks.last_deactivated_seq.clone();
    let last_act = hooks.last_activated_seq.clone();
    let mut nav = make_navigator_with_hooks(hooks, &[AppRoute::User(1), AppRoute::User(2)]);

    // User(1) KeepAlive 入栈
    nav.push(AppRoute::User(1), CachePolicy::KeepAlive).unwrap();

    // replace 为 User(2)：旧页 User(1) 应先 deactivated，新页后 activated
    nav.replace(AppRoute::User(2), CachePolicy::Destroy)
        .unwrap();
    assert!(
        last_deact.load(Ordering::SeqCst) < last_act.load(Ordering::SeqCst),
        "replace 应先挂起旧页（deactivated）再激活新页（activated）"
    );

    // 被替换的 User(1) 策略为 KeepAlive：应入缓存，再次 push 可恢复状态
    nav.push(AppRoute::User(1), CachePolicy::KeepAlive).unwrap();
    if let AppPage::User(user) = nav.current_instance().unwrap().page() {
        // 缓存恢复：created 仅首次调用（1 次）
        assert_eq!(user.created_count, 1, "KeepAlive 恢复不得重复 created");
    } else {
        panic!("expected UserPage");
    }
}

#[test]
fn test_reset_no_double_deactivate() {
    // SC-12（O-2）：reset 对已挂起页面不重复调用 deactivated。
    let hooks = UserHooks::default();
    let deactivated_total = hooks.deactivated_total.clone();
    let destroyed = hooks.destroyed.clone();
    let mut nav = make_navigator_with_hooks(hooks, &[AppRoute::User(1), AppRoute::User(2)]);

    // 两层栈：User(1) 在 push User(2) 时已被 deactivated 一次
    nav.push(AppRoute::User(1), CachePolicy::Destroy).unwrap();
    nav.push(AppRoute::User(2), CachePolicy::Destroy).unwrap();
    assert_eq!(
        deactivated_total.load(Ordering::SeqCst),
        1,
        "push 时底层页 deactivated 一次"
    );

    nav.reset(AppRoute::Home).unwrap();
    // User(2)（Active）reset 时 deactivated 一次；User(1)（已 Suspended）不再重复
    assert_eq!(
        deactivated_total.load(Ordering::SeqCst),
        2,
        "reset 仅对 Active 页面调用 deactivated，挂起页不重复"
    );
    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        2,
        "两层栈页面均应被 destroyed"
    );
}
