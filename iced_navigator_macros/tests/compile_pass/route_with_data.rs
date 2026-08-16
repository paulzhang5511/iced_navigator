use iced_navigator_macros::Route as RouteMacro;

#[derive(RouteMacro, Debug, Clone, PartialEq, Eq, Hash)]
enum RouteWithData {
    Home,
    User(u64),
    Item { id: u32 },
}

fn main() {
    let _ = RouteWithData::Home;
    let _ = RouteWithData::User(42);
    let _ = RouteWithData::Item { id: 1 };
}
