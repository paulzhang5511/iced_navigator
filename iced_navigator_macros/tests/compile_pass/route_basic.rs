use iced_navigator_macros::Route as RouteMacro;

#[derive(RouteMacro, Debug, Clone, PartialEq, Eq, Hash)]
enum SimpleRoute {
    Home,
}

fn main() {
    let _route = SimpleRoute::Home;
}
