use iced::{Element, Subscription, Task};

use crate::context::PageContext;

/// Page 是 iced_navigator 的核心 MVU 单元。
///
/// 一个 Page 包含:
/// - State (struct 自身)
/// - Message (关联类型)
/// - Update (update 方法)
/// - View (view 方法)
///
/// 生命周期:
///   created → activated → (update/view 循环) → deactivated → destroyed
pub trait Page {
    /// 页面内部消息类型
    type Message: Clone + Send + 'static;

    /// 页面创建时调用。
    /// 可用于初始化状态、注册事件监听等。
    fn created(&mut self, _ctx: &PageContext) -> Task<Self::Message> {
        Task::none()
    }

    /// 页面激活时调用（进入前台）。
    /// 可用于加载数据、恢复状态等。
    fn activated(&mut self, _ctx: &PageContext) -> Task<Self::Message> {
        Task::none()
    }

    /// 页面失活时调用（进入后台）。
    fn deactivated(&mut self) {}

    /// 页面销毁时调用。
    /// 可用于清理资源、取消订阅等。
    fn destroyed(&mut self) {}

    /// MVU Update — 处理页面消息并返回副作用 Task。
    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;

    /// View — 根据当前状态生成 UI Element。
    fn view(&self) -> Element<'_, Self::Message>;

    /// 页面订阅外部事件（键盘、鼠标、定时器、网络等）。
    ///
    /// 默认返回 `Subscription::none()`（不订阅任何事件）。
    /// 应用层负责根据当前路由聚合各页面的 subscription。
    ///
    /// # 性能
    ///
    /// 返回静态类型的 `Subscription<Self::Message>`，应用层通过 `.map()`
    /// 转换为 `Subscription<AppMessage>`，**无类型擦除开销**。
    ///
    /// # id 稳定性
    ///
    /// iced 的 `Subscription` 内部用 id 区分 stream。若订阅是
    /// `Subscription::run(...)`，**必须使用稳定 id**（如 `with_id("name", ...)`），
    /// 否则每次事件循环会重建 stream，导致状态丢失（WebSocket 重连、定时器重置）。
    ///
    /// # 挂起页面行为
    ///
    /// 页面被 push 离开（挂起）后，其 subscription **不会被聚合**，
    /// iced 会自动取消该 stream。若需后台持续运行（如保持 WebSocket），
    /// 应用层应在全局 subscription 中声明，而非依赖页面 subscription。
    ///
    /// # 全局 subscription 聚合
    ///
    /// 应用层可用 `Subscription::batch` 聚合全局和页面 subscription：
    ///
    /// ```ignore
    /// fn subscription(app: &App) -> Subscription<AppMessage> {
    ///     let page_sub = match app.current_route() {
    ///         Route::Home => app.home_page.subscription().map(AppMessage::Home),
    ///         Route::User => app.user_page.subscription().map(AppMessage::User),
    ///     };
    ///     Subscription::batch([global_shortcuts(), page_sub])
    /// }
    /// ```
    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text;

    struct TestPage {
        created_called: bool,
        activated_called: bool,
        deactivated_called: bool,
        destroyed_called: bool,
        count: i32,
    }

    #[derive(Debug, Clone)]
    enum TestMessage {
        Increment,
    }

    impl Page for TestPage {
        type Message = TestMessage;

        fn created(&mut self, _ctx: &PageContext) -> Task<TestMessage> {
            self.created_called = true;
            Task::none()
        }

        fn activated(&mut self, _ctx: &PageContext) -> Task<TestMessage> {
            self.activated_called = true;
            Task::none()
        }

        fn deactivated(&mut self) {
            self.deactivated_called = true;
        }

        fn destroyed(&mut self) {
            self.destroyed_called = true;
        }

        fn update(&mut self, message: TestMessage) -> Task<TestMessage> {
            match message {
                TestMessage::Increment => self.count += 1,
            }
            Task::none()
        }

        fn view(&self) -> Element<'_, TestMessage> {
            text(self.count.to_string()).into()
        }
    }

    #[test]
    fn test_page_lifecycle_created() {
        let ctx = PageContext::new();
        let mut page = TestPage {
            created_called: false,
            activated_called: false,
            deactivated_called: false,
            destroyed_called: false,
            count: 0,
        };
        let _ = page.created(&ctx);
        assert!(page.created_called);
    }

    #[test]
    fn test_page_lifecycle_activated() {
        let ctx = PageContext::new();
        let mut page = TestPage {
            created_called: false,
            activated_called: false,
            deactivated_called: false,
            destroyed_called: false,
            count: 0,
        };
        let _ = page.activated(&ctx);
        assert!(page.activated_called);
    }

    #[test]
    fn test_page_lifecycle_deactivated() {
        let mut page = TestPage {
            created_called: false,
            activated_called: false,
            deactivated_called: false,
            destroyed_called: false,
            count: 0,
        };
        page.deactivated();
        assert!(page.deactivated_called);
    }

    #[test]
    fn test_page_lifecycle_destroyed() {
        let mut page = TestPage {
            created_called: false,
            activated_called: false,
            deactivated_called: false,
            destroyed_called: false,
            count: 0,
        };
        page.destroyed();
        assert!(page.destroyed_called);
    }

    #[test]
    fn test_page_update() {
        let mut page = TestPage {
            created_called: false,
            activated_called: false,
            deactivated_called: false,
            destroyed_called: false,
            count: 0,
        };
        let _ = page.update(TestMessage::Increment);
        assert_eq!(page.count, 1);
    }

    #[test]
    fn test_page_default_lifecycle_does_nothing() {
        struct MinimalPage;
        #[derive(Clone)]
        enum MinimalMessage {}
        impl Page for MinimalPage {
            type Message = MinimalMessage;
            fn update(&mut self, _message: MinimalMessage) -> Task<MinimalMessage> {
                Task::none()
            }
            fn view(&self) -> Element<'_, MinimalMessage> {
                text("").into()
            }
        }
        let ctx = PageContext::new();
        let mut page = MinimalPage;
        // 默认实现不应 panic
        let _ = page.created(&ctx);
        let _ = page.activated(&ctx);
        page.deactivated();
        page.destroyed();
    }

    #[test]
    fn test_page_default_subscription_returns_none() {
        // SC-1: Page 默认 subscription 返回 none，不 panic
        let page = TestPage {
            created_called: false,
            activated_called: false,
            deactivated_called: false,
            destroyed_called: false,
            count: 0,
        };
        let _sub: iced::Subscription<TestMessage> = page.subscription();
        // 验证不 panic 即可（Subscription::none() 无法直接判等）
    }

    #[test]
    fn test_page_custom_subscription() {
        // 验证覆盖 subscription 后被正确调用
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        struct SubscribedPage {
            subscription_called: Arc<AtomicBool>,
        }
        #[derive(Clone)]
        enum SubscribedMessage {}
        impl Page for SubscribedPage {
            type Message = SubscribedMessage;
            fn update(&mut self, _message: SubscribedMessage) -> Task<SubscribedMessage> {
                Task::none()
            }
            fn view(&self) -> Element<'_, SubscribedMessage> {
                text("").into()
            }
            fn subscription(&self) -> Subscription<SubscribedMessage> {
                self.subscription_called.store(true, Ordering::SeqCst);
                Subscription::none()
            }
        }
        let called = Arc::new(AtomicBool::new(false));
        let page = SubscribedPage {
            subscription_called: called.clone(),
        };
        let _sub = page.subscription();
        assert!(called.load(Ordering::SeqCst));
    }
}
