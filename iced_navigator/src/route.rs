use std::fmt::Debug;
use std::hash::Hash;

/// Route 表示应用中的页面位置。
///
/// 它不是 URL，而是 MVU 状态中的导航状态。
///
/// 使用 `#[derive(Route)]` 宏为枚举自动实现此 trait，或手动实现。
pub trait Route: Clone + Debug + Eq + Hash + Send + Sync + 'static {}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_navigator_macros::Route as RouteMacro;

    #[derive(RouteMacro, Debug, Clone, PartialEq, Eq, Hash)]
    enum AppRoute {
        Home,
        User(u64),
    }

    // 编译期验证：AppRoute 实现了 Route
    #[test]
    fn enum_implements_route() {
        fn assert_route<R: Route>() {}
        assert_route::<AppRoute>();
    }

    // 验证 Route 要求 'static bound
    #[test]
    fn route_requires_static() {
        fn assert_route_static<R: Route + 'static>() {}
        assert_route_static::<AppRoute>();
    }

    #[test]
    fn route_supports_clone() {
        let home = AppRoute::Home;
        let cloned = home.clone();
        assert_eq!(home, cloned);
    }

    #[test]
    fn route_with_data() {
        let user = AppRoute::User(100);
        let cloned = user.clone();
        assert_eq!(user, cloned);
        assert_eq!(format!("{:?}", user), "User(100)");
    }
}
