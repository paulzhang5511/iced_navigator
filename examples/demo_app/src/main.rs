//! iced_navigator 示例应用
//!
//! 演示: 多页面导航、嵌套导航器、异步 Task 取消、NavigatorBuilder、derive 宏
//! 演示: 泛型分发（无类型擦除），AppPage 枚举统一页面类型

use iced::{
    Element, Length, Subscription, Task, Theme,
    widget::{button, column, container, row, scrollable, text},
};

use iced_navigator::prelude::*;
use iced_navigator_macros::Route;

// ─── 路由定义 ─────────────────────────────────────────────────────────────────

#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum AppRoute {
    Home,
    User,
    Setting,
    Dashboard,
}

// ─── 应用消息 ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
enum AppMessage {
    Home(HomeMessage),
    User(UserMessage),
    Setting(SettingMessage),
    Dashboard(DashboardMessage),
    Navigate(AppRoute),
    GoBack,
}

// ─── Home 页面（计数器） ──────────────────────────────────────────────────────

#[derive(Default)]
struct HomePage {
    count: i32,
}

#[derive(Debug, Clone)]
enum HomeMessage {
    Increment,
    Decrement,
}

impl Page for HomePage {
    type Message = HomeMessage;

    fn update(&mut self, message: HomeMessage) -> Task<HomeMessage> {
        match message {
            HomeMessage::Increment => self.count += 1,
            HomeMessage::Decrement => self.count -= 1,
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, HomeMessage> {
        container(
            column![
                text("Home 页面").size(24),
                text(format!("计数: {}", self.count)).size(20),
                row![
                    button("+1").on_press(HomeMessage::Increment),
                    button("-1").on_press(HomeMessage::Decrement),
                ]
                .spacing(10),
            ]
            .spacing(20)
            .padding(20),
        )
        .into()
    }
}

// ─── User 页面（用户列表 + 异步加载） ─────────────────────────────────────────

#[derive(Default)]
struct UserPage {
    users: Vec<String>,
    loading: bool,
    next_id: u32,
}

#[derive(Debug, Clone)]
enum UserMessage {
    LoadUsers,
    UsersLoaded(Vec<String>),
    AddUser,
    RemoveUser(usize),
}

impl Page for UserPage {
    type Message = UserMessage;

    fn update(&mut self, message: UserMessage) -> Task<UserMessage> {
        match message {
            UserMessage::LoadUsers => {
                self.loading = true;
                Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_secs(2));
                        vec![
                            "Alice".to_string(),
                            "Bob".to_string(),
                            "Charlie".to_string(),
                        ]
                    },
                    UserMessage::UsersLoaded,
                )
            }
            UserMessage::UsersLoaded(users) => {
                self.loading = false;
                self.users = users;
                Task::none()
            }
            UserMessage::AddUser => {
                self.users.push(format!("User-{}", self.next_id));
                self.next_id += 1;
                Task::none()
            }
            UserMessage::RemoveUser(index) => {
                if index < self.users.len() {
                    self.users.remove(index);
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, UserMessage> {
        let content: Vec<Element<'_, UserMessage>> = vec![
            text("User 页面").size(24).into(),
            if self.loading {
                text("加载中...").into()
            } else {
                text(format!("共 {} 个用户", self.users.len())).into()
            },
            button("加载用户列表")
                .on_press(UserMessage::LoadUsers)
                .into(),
            button("添加用户").on_press(UserMessage::AddUser).into(),
        ];

        let mut list = column![].spacing(5);
        for (i, user) in self.users.iter().enumerate() {
            list = list.push(
                row![
                    text(user.clone()),
                    button("删除").on_press(UserMessage::RemoveUser(i)),
                ]
                .spacing(10),
            );
        }

        container(
            column![
                column(content).spacing(10),
                scrollable(list).height(Length::Fixed(200.0)),
            ]
            .spacing(20)
            .padding(20),
        )
        .into()
    }
}

// ─── Setting 页面（主题切换） ─────────────────────────────────────────────────

#[derive(Default)]
struct SettingPage {
    dark_mode: bool,
}

#[derive(Debug, Clone)]
enum SettingMessage {
    ToggleTheme,
}

impl Page for SettingPage {
    type Message = SettingMessage;

    fn update(&mut self, message: SettingMessage) -> Task<SettingMessage> {
        match message {
            SettingMessage::ToggleTheme => {
                self.dark_mode = !self.dark_mode;
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, SettingMessage> {
        let theme_label = if self.dark_mode { "深色" } else { "浅色" };
        container(
            column![
                text("Setting 页面").size(24),
                text(format!("当前主题: {}", theme_label)).size(16),
                button("切换主题").on_press(SettingMessage::ToggleTheme),
            ]
            .spacing(20)
            .padding(20),
        )
        .into()
    }
}

// ─── Dashboard 页面（嵌套导航演示） ───────────────────────────────────────────

#[derive(Default)]
struct DashboardPage {
    selected_tab: DashboardTab,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum DashboardTab {
    #[default]
    Overview,
    Reports,
}

#[derive(Debug, Clone)]
enum DashboardMessage {
    SelectTab(DashboardTab),
}

impl Page for DashboardPage {
    type Message = DashboardMessage;

    fn update(&mut self, message: DashboardMessage) -> Task<DashboardMessage> {
        match message {
            DashboardMessage::SelectTab(tab) => {
                self.selected_tab = tab;
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, DashboardMessage> {
        let tab_content = match self.selected_tab {
            DashboardTab::Overview => text("概览: 这里是 Dashboard 概览页面"),
            DashboardTab::Reports => text("报告: 这里是 Dashboard 报告页面"),
        };

        container(
            column![
                text("Dashboard 页面（嵌套导航演示）").size(24),
                row![
                    button("概览").on_press(DashboardMessage::SelectTab(DashboardTab::Overview)),
                    button("报告").on_press(DashboardMessage::SelectTab(DashboardTab::Reports)),
                ]
                .spacing(10),
                tab_content.size(16),
            ]
            .spacing(20)
            .padding(20),
        )
        .into()
    }
}

// ─── 统一 Page 枚举（泛型分发，无类型擦除） ───────────────────────────────────

/// 应用级 Page 枚举 — 统一所有页面类型。
///
/// 这是放弃类型擦除后的核心设计：Navigator 直接持有 `AppPage`，
/// view()/update()/subscription() 通过 match 静态分发到子页面，
/// 无 Box<dyn Any> 堆分配，编译期类型安全。
enum AppPage {
    Home(HomePage),
    User(UserPage),
    Setting(SettingPage),
    Dashboard(DashboardPage),
}

impl Page for AppPage {
    type Message = AppMessage;

    fn created(&mut self, ctx: &PageContext) -> Task<AppMessage> {
        match self {
            AppPage::Home(p) => p.created(ctx).map(AppMessage::Home),
            AppPage::User(p) => p.created(ctx).map(AppMessage::User),
            AppPage::Setting(p) => p.created(ctx).map(AppMessage::Setting),
            AppPage::Dashboard(p) => p.created(ctx).map(AppMessage::Dashboard),
        }
    }

    fn activated(&mut self, ctx: &PageContext) -> Task<AppMessage> {
        match self {
            AppPage::Home(p) => p.activated(ctx).map(AppMessage::Home),
            AppPage::User(p) => p.activated(ctx).map(AppMessage::User),
            AppPage::Setting(p) => p.activated(ctx).map(AppMessage::Setting),
            AppPage::Dashboard(p) => p.activated(ctx).map(AppMessage::Dashboard),
        }
    }

    fn deactivated(&mut self) {
        match self {
            AppPage::Home(p) => p.deactivated(),
            AppPage::User(p) => p.deactivated(),
            AppPage::Setting(p) => p.deactivated(),
            AppPage::Dashboard(p) => p.deactivated(),
        }
    }

    fn destroyed(&mut self) {
        match self {
            AppPage::Home(p) => p.destroyed(),
            AppPage::User(p) => p.destroyed(),
            AppPage::Setting(p) => p.destroyed(),
            AppPage::Dashboard(p) => p.destroyed(),
        }
    }

    fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match (self, message) {
            (AppPage::Home(p), AppMessage::Home(m)) => p.update(m).map(AppMessage::Home),
            (AppPage::User(p), AppMessage::User(m)) => p.update(m).map(AppMessage::User),
            (AppPage::Setting(p), AppMessage::Setting(m)) => p.update(m).map(AppMessage::Setting),
            (AppPage::Dashboard(p), AppMessage::Dashboard(m)) => {
                p.update(m).map(AppMessage::Dashboard)
            }
            // 页面与消息不匹配时忽略（如 UserPage 收到 HomeMessage）
            _ => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        match self {
            AppPage::Home(p) => p.view().map(AppMessage::Home),
            AppPage::User(p) => p.view().map(AppMessage::User),
            AppPage::Setting(p) => p.view().map(AppMessage::Setting),
            AppPage::Dashboard(p) => p.view().map(AppMessage::Dashboard),
        }
    }

    fn subscription(&self) -> Subscription<AppMessage> {
        match self {
            AppPage::Home(p) => p.subscription().map(AppMessage::Home),
            AppPage::User(p) => p.subscription().map(AppMessage::User),
            AppPage::Setting(p) => p.subscription().map(AppMessage::Setting),
            AppPage::Dashboard(p) => p.subscription().map(AppMessage::Dashboard),
        }
    }
}

// ─── 应用主结构 ───────────────────────────────────────────────────────────────

struct DemoApp {
    navigator: Navigator<AppRoute, AppPage>,
}

impl DemoApp {
    fn new() -> (Self, Task<AppMessage>) {
        let navigator = NavigatorBuilder::new()
            .route(AppRoute::Home, || AppPage::Home(HomePage::default()))
            .route(AppRoute::User, || AppPage::User(UserPage::default()))
            .route(AppRoute::Setting, || {
                AppPage::Setting(SettingPage::default())
            })
            .route(AppRoute::Dashboard, || {
                AppPage::Dashboard(DashboardPage::default())
            })
            .root(AppRoute::Home)
            .try_build()
            .unwrap();

        (Self { navigator }, Task::none())
    }

    fn theme(&self) -> Theme {
        // 通过 current_instance 获取当前页面，检查 dark_mode
        if let Some(inst) = self.navigator.current_instance()
            && let AppPage::Setting(setting) = inst.page()
            && setting.dark_mode
        {
            return Theme::Dark;
        }
        Theme::Light
    }

    fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::Navigate(route) => {
                if let Err(e) = self.navigator.push(route, CachePolicy::Destroy) {
                    eprintln!("导航失败: {e}");
                    return Task::none();
                }
                Task::batch(self.navigator.drain_page_tasks())
            }
            AppMessage::GoBack => {
                self.navigator.back();
                Task::batch(self.navigator.drain_page_tasks())
            }
            // 页面业务消息：转发给当前页面
            _ => {
                if let Some(inst) = self.navigator.current_instance_mut() {
                    inst.page_mut().update(message)
                } else {
                    Task::none()
                }
            }
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        let nav_bar = row![
            button("Home").on_press(AppMessage::Navigate(AppRoute::Home)),
            button("User").on_press(AppMessage::Navigate(AppRoute::User)),
            button("Setting").on_press(AppMessage::Navigate(AppRoute::Setting)),
            button("Dashboard").on_press(AppMessage::Navigate(AppRoute::Dashboard)),
        ]
        .spacing(10)
        .padding(10);

        let back_button = if self.navigator.can_go_back() {
            Some(button("← 返回").on_press(AppMessage::GoBack))
        } else {
            None
        };

        // 通过 Navigator 获取当前页面实例，调用 page.view()（静态分发，完整 UI）
        let page_content: Element<'_, AppMessage> =
            if let Some(inst) = self.navigator.current_instance() {
                inst.page().view()
            } else {
                text("无页面").into()
            };

        let mut main = column![nav_bar];

        if let Some(btn) = back_button {
            main = main.push(btn);
        }

        main = main.push(page_content);

        container(main)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

// ─── Subscription 聚合 ───────────────────────────────────────────────────────

/// 应用级 subscription 聚合。
///
/// 模式：全局 subscription + 当前页面 subscription，通过 `Subscription::batch` 聚合。
/// 当前页面的 subscription 通过 Navigator 获取（静态分发，无类型擦除开销）。
fn subscription(app: &DemoApp) -> Subscription<AppMessage> {
    // 当前页面的 subscription（静态分发）
    let page_subscription = if let Some(inst) = app.navigator.current_instance() {
        inst.page().subscription()
    } else {
        Subscription::none()
    };

    // 全局 subscription（应用级快捷键等，当前为 none）
    let global_subscription = Subscription::none();

    Subscription::batch([global_subscription, page_subscription])
}

// ─── 入口 ─────────────────────────────────────────────────────────────────────

fn update(app: &mut DemoApp, message: AppMessage) -> Task<AppMessage> {
    app.update(message)
}

fn view(app: &DemoApp) -> Element<'_, AppMessage> {
    app.view()
}

fn main() -> iced::Result {
    iced::application(DemoApp::new, update, view)
        .title("iced_navigator Demo")
        .theme(|app: &DemoApp| app.theme())
        .subscription(subscription)
        .run()
}
