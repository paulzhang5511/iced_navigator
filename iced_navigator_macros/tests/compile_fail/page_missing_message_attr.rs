// 编译失败测试：#[derive(Page)] 需要 #[page(message = ...)] 属性
use iced_navigator_macros::Page;

#[derive(Page)]
struct MissingMessage;

fn main() {}
