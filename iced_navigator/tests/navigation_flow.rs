//! 集成测试 — 导航流程端到端验证。
//!
//! 验证 SC-1: push 后页面实例可被 view/update

use iced::widget::text;
use iced::{Element, Subscription, Task};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;

#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum AppRoute {
    Home,
    User,
    Setting,
}

#[derive(Debug, Clone)]
enum AppMessage {
    Home(HomeMessage),
    User(UserMessage),
}

#[derive(Default)]
struct HomePage {
    count: i32,
}

#[derive(Debug, Clone)]
enum HomeMessage {
    Increment,
}

impl Page for HomePage {
    type Message = HomeMessage;

    fn update(&mut self, message: HomeMessage) -> Task<HomeMessage> {
        match message {
            HomeMessage::Increment => self.count += 1,
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, HomeMessage> {
        text(format!("count: {}", self.count)).into()
    }
}

#[derive(Default)]
struct UserPage {
    name: String,
}

#[derive(Debug, Clone)]
enum UserMessage {
    #[allow(dead_code)]
    SetName(String),
}

impl Page for UserPage {
    type Message = UserMessage;

    fn update(&mut self, message: UserMessage) -> Task<UserMessage> {
        match message {
            UserMessage::SetName(name) => self.name = name,
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, UserMessage> {
        text(format!("user: {}", self.name)).into()
    }
}

// 统一 AppPage 枚举（泛型分发）
enum AppPage {
    Home(HomePage),
    User(UserPage),
}

impl Page for AppPage {
    type Message = AppMessage;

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
        .route(AppRoute::Home, || AppPage::Home(HomePage::default()))
        .route(AppRoute::User, || AppPage::User(UserPage::default()))
        .root(AppRoute::Home)
        .try_build()
        .unwrap()
}

#[test]
fn test_push_then_view_current_page() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();

    let instance = nav.current_instance().unwrap();
    assert_eq!(*instance.route(), AppRoute::User);
    // 验证能调用 view（静态分发，完整 UI）
    let _element = instance.page().view();
}

#[test]
fn test_back_returns_to_previous_and_viewable() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();
    assert_eq!(nav.current().unwrap(), &AppRoute::User);

    let _ = nav.back();
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);

    let instance = nav.current_instance().unwrap();
    assert_eq!(*instance.route(), AppRoute::Home);
    let _element = instance.page().view();
}

#[test]
fn test_replace_swaps_page() {
    let mut nav = make_navigator();
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);

    nav.replace(AppRoute::User, CachePolicy::Destroy).unwrap();
    assert_eq!(nav.depth(), 1);
    assert_eq!(nav.current().unwrap(), &AppRoute::User);

    let instance = nav.current_instance().unwrap();
    let _element = instance.page().view();
}

#[test]
fn test_reset_clears_stack_and_root_viewable() {
    let mut nav = make_navigator();
    nav.push(AppRoute::User, CachePolicy::Destroy).unwrap();
    assert_eq!(nav.depth(), 2);

    nav.reset(AppRoute::Home).unwrap();
    assert_eq!(nav.depth(), 1);
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);

    let instance = nav.current_instance().unwrap();
    let _element = instance.page().view();
}

#[test]
fn test_push_unregistered_returns_page_not_found() {
    let mut nav = make_navigator();
    let result = nav.push(AppRoute::Setting, CachePolicy::Destroy);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), NavigatorError::PageNotFound);
    assert_eq!(nav.depth(), 1);
    assert_eq!(nav.current().unwrap(), &AppRoute::Home);
}

#[test]
fn test_update_current_page() {
    let mut nav = make_navigator();
    // 通过 Navigator 更新当前页面
    let _ = nav
        .current_instance_mut()
        .unwrap()
        .page_mut()
        .update(AppMessage::Home(HomeMessage::Increment));
    // 验证状态已更新
    if let AppPage::Home(home) = nav.current_instance().unwrap().page() {
        assert_eq!(home.count, 1);
    } else {
        panic!("expected HomePage");
    }
}
