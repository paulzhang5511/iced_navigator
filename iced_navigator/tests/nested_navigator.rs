//! 集成测试 — 嵌套导航器验证。

use iced::widget::text;
use iced::{Element, Subscription, Task};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;

#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum AppRoute {
    Home,
    Dashboard,
}

#[derive(Debug, Clone)]
enum AppMessage {
    Home(HomeMessage),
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

enum AppPage {
    Home(HomePage),
}

impl Page for AppPage {
    type Message = AppMessage;

    fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match (self, message) {
            (AppPage::Home(p), AppMessage::Home(m)) => p.update(m).map(AppMessage::Home),
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        match self {
            AppPage::Home(p) => p.view().map(AppMessage::Home),
        }
    }

    fn subscription(&self) -> Subscription<AppMessage> {
        match self {
            AppPage::Home(p) => p.subscription().map(AppMessage::Home),
        }
    }
}

fn make_navigator(root: AppRoute) -> Navigator<AppRoute, AppPage> {
    NavigatorBuilder::new()
        .route(root.clone(), || AppPage::Home(HomePage))
        .root(root)
        .try_build()
        .unwrap()
}

#[test]
fn test_nested_child_navigation() {
    let root = make_navigator(AppRoute::Home);
    let mut nested = NestedNavigator::new(root);

    let child = make_navigator(AppRoute::Home);
    nested.add_child(AppRoute::Dashboard, child);

    assert!(nested.child(&AppRoute::Dashboard).is_some());
    assert!(nested.child(&AppRoute::Home).is_none());
}

#[test]
fn test_nested_root_and_child_independent() {
    let root = make_navigator(AppRoute::Home);
    let mut nested = NestedNavigator::new(root);

    let child = make_navigator(AppRoute::Home);
    nested.add_child(AppRoute::Dashboard, child);

    assert_eq!(nested.root().current().unwrap(), &AppRoute::Home);
    assert_eq!(
        nested
            .child(&AppRoute::Dashboard)
            .unwrap()
            .current()
            .unwrap(),
        &AppRoute::Home
    );
}

#[test]
fn test_nested_child_mut() {
    let root = make_navigator(AppRoute::Home);
    let mut nested = NestedNavigator::new(root);

    let child = make_navigator(AppRoute::Home);
    nested.add_child(AppRoute::Dashboard, child);

    {
        let child_nav = nested.child_mut(&AppRoute::Dashboard).unwrap();
        assert_eq!(child_nav.depth(), 1);
    }
}
