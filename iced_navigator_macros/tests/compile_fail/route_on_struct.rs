// 这是一个编译失败测试：#[derive(Route)] 只能用于枚举
use iced_navigator_macros::Route;

#[derive(Route)]
struct NotAnEnum;

fn main() {}
