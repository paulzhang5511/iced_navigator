//! 集成测试 — Subscription 支持。
//!
//! 验证 SC-1: Page::subscription 默认返回 none
//! 验证 SC-2: 页面 subscription 静态分发，无 Box<dyn Any>

use iced::widget::text;
use iced::{Element, Subscription, Task};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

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
struct HomePage {
    count: i32,
}

#[derive(Debug, Clone)]
enum HomeMessage {
    #[allow(dead_code)]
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
    subscription_called: Arc<AtomicBool>,
}

#[derive(Debug, Clone)]
enum UserMessage {}

impl Page for UserPage {
    type Message = UserMessage;

    fn update(&mut self, _message: UserMessage) -> Task<UserMessage> {
        Task::none()
    }

    fn view(&self) -> Element<'_, UserMessage> {
        text("user").into()
    }

    fn subscription(&self) -> Subscription<UserMessage> {
        self.subscription_called.store(true, Ordering::SeqCst);
        Subscription::none()
    }
}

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

#[test]
fn test_page_subscription_default_none() {
    let page = HomePage::default();
    let _sub: Subscription<HomeMessage> = page.subscription();
}

#[test]
fn test_page_subscription_custom_called() {
    let called = Arc::new(AtomicBool::new(false));
    let page = UserPage {
        subscription_called: called.clone(),
    };
    let _sub = page.subscription();
    assert!(called.load(Ordering::SeqCst));
}

#[test]
fn test_subscription_static_dispatch_no_box() {
    let page = HomePage::default();
    let sub: Subscription<HomeMessage> = page.subscription();
    let _mapped: Subscription<AppMessage> = sub.map(AppMessage::Home);
}

#[test]
fn test_subscription_batch_global_and_page() {
    let global_sub: Subscription<AppMessage> = Subscription::none();
    let page_sub: Subscription<AppMessage> = Subscription::none();
    let _batched: Subscription<AppMessage> = Subscription::batch([global_sub, page_sub]);
}

#[test]
fn test_subscription_with_navigator() {
    let nav = NavigatorBuilder::new()
        .route(AppRoute::Home, || AppPage::Home(HomePage::default()))
        .route(AppRoute::User, || {
            AppPage::User(UserPage {
                subscription_called: Arc::new(AtomicBool::new(false)),
            })
        })
        .root(AppRoute::Home)
        .try_build()
        .unwrap();

    assert_eq!(nav.current().unwrap(), &AppRoute::Home);

    // 通过 Navigator 获取当前页面 subscription（静态分发）
    let _sub = nav.current_instance().unwrap().page().subscription();
}
