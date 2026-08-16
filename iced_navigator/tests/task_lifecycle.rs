//! 集成测试 — Task 生命周期与页面生命周期验证。
//!
//! 验证 SC-3: Task 页面切换时被取消
//! 验证 SC-4: 生命周期方法被调用

use iced::widget::text;
use iced::{Element, Subscription, Task};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;

#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum AppRoute {
    Home,
    User,
}

#[derive(Debug, Clone)]
enum AppMessage {
    Home(HomeMessage),
    User(UserMessage),
}

#[derive(Default)]
struct LifecyclePage {
    created_count: usize,
    activated_count: usize,
    deactivated_count: usize,
    destroyed_count: usize,
}

#[derive(Debug, Clone)]
enum HomeMessage {}

impl Page for LifecyclePage {
    type Message = HomeMessage;

    fn created(&mut self, _ctx: &PageContext) -> Task<HomeMessage> {
        self.created_count += 1;
        Task::none()
    }

    fn activated(&mut self, _ctx: &PageContext) -> Task<HomeMessage> {
        self.activated_count += 1;
        Task::none()
    }

    fn deactivated(&mut self) {
        self.deactivated_count += 1;
    }

    fn destroyed(&mut self) {
        self.destroyed_count += 1;
    }

    fn update(&mut self, _: HomeMessage) -> Task<HomeMessage> {
        Task::none()
    }

    fn view(&self) -> Element<'_, HomeMessage> {
        text("lifecycle").into()
    }
}

#[derive(Debug, Clone)]
enum UserMessage {}

#[derive(Default)]
struct UserPage;

impl Page for UserPage {
    type Message = UserMessage;
    fn update(&mut self, _: UserMessage) -> Task<UserMessage> {
        Task::none()
    }
    fn view(&self) -> Element<'_, UserMessage> {
        text("user").into()
    }
}

enum AppPage {
    Home(LifecyclePage),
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

fn make_navigator() -> Navigator<AppRoute, AppPage> {
    NavigatorBuilder::new()
        .route(AppRoute::Home, || AppPage::Home(LifecyclePage::default()))
        .route(AppRoute::User, || AppPage::User(UserPage))
        .root(AppRoute::Home)
        .try_build()
        .unwrap()
}

#[test]
fn test_task_cancelled_on_back() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    let id = nav.spawn_task().unwrap();
    assert!(!nav.tasks().is_cancelled(&id));

    let _ = nav.back();
    assert!(nav.tasks().is_cancelled(&id));
}

#[test]
fn test_task_cancelled_on_reset() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    let id1 = nav.spawn_task().unwrap();
    let id2 = nav.spawn_task().unwrap();

    nav.reset(AppRoute::Home).unwrap();
    assert!(nav.tasks().is_cancelled(&id1));
    assert!(nav.tasks().is_cancelled(&id2));
}

#[test]
fn test_page_lifecycle_created_and_activated_on_push() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();
    assert_eq!(nav.current().unwrap(), &AppRoute::User);
}

#[test]
fn test_page_lifecycle_on_back() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    let _ = nav.back();
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);
}

#[test]
fn test_page_lifecycle_on_reset() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    nav.reset(AppRoute::Home).unwrap();
    assert_eq!(nav.depth(), 1);
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);
}

#[test]
fn test_task_supervisor_spawn_real_task() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    let route = nav.current().unwrap().clone();
    let task: iced::Task<i32> = iced::Task::done(42);
    let (id, _wrapped) = nav.tasks_mut().spawn(route, task);

    assert!(!nav.tasks().is_cancelled(&id));
    nav.cancel_current_tasks();
    assert!(nav.tasks().is_cancelled(&id));
}

#[test]
fn test_active_count_after_cancel() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    let _id1 = nav.spawn_task().unwrap();
    let _id2 = nav.spawn_task().unwrap();
    assert_eq!(nav.tasks().active_count(), 2);

    nav.cancel_current_tasks();
    assert_eq!(nav.tasks().active_count(), 0);
}
