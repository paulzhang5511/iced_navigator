# iced_navigator

MVU 原生页面导航与状态管理框架，为 [iced](https://github.com/iced-rs/iced) 桌面应用而生。

## 设计哲学

```
Application
    |
Navigator
    |
Page
    |
State + Message + Update + View
```

`iced_navigator` 不负责"控制页面"，而负责"组织 MVU 状态空间"。它等于 **Elm Module System + iced Navigation Layer + Page State Isolation + Task Management**。

## 特性

- **路由导航** — 基于枚举的 Route 系统，纯 Rust 类型安全
- **页面隔离** — 每个 Page 是独立的 MVU 单元（State + Message + Update + View）
- **页面栈** — push / pop / replace / reset 导航操作
- **页面生命周期** — created → activated → deactivated → destroyed（由 Navigator 在导航时机集中调用）
- **页面缓存** — Destroy / KeepAlive / LRU 三种策略
- **泛型分发** — 通过 `Page` 枚举静态分发到子页面，无 `Box<dyn Any>` 类型擦除开销
- **异步任务管理** — Task 绑定 Page 生命周期，Page 离开时自动取消
- **嵌套导航** — Navigator Tree，支持多级子导航
- **事件总线** — 跨页面事件发布/订阅（EventBus），panic 隔离
- **全局状态** — GlobalStore 类型安全的全局状态共享
- **DI 容器** — ServiceContainer 依赖注入
- **过程宏** — `#[derive(Route)]` 和 `#[derive(Page)]` 自动生成 trait 实现
- **NavigatorBuilder** — 链式构建 API

## 快速开始

### 安装

```toml
[dependencies]
iced_navigator = "0.3"
iced_navigator_macros = "0.3"
iced = "0.14"
```

### 示例

```rust
use iced::{Element, Task};
use iced::widget::{button, column, container, text};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;

// 1. 定义路由
#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum AppRoute {
    Home,
    User,
}

// 2. 定义页面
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
        container(column![
            text("Home").size(24),
            text(format!("计数: {}", self.count)),
            button("+1").on_press(HomeMessage::Increment),
        ])
        .into()
    }
}

// 3. 定义应用页枚举（泛型分发）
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
}

// 4. 构建导航器（Navigator 独占页面实例）
struct App {
    navigator: Navigator<AppRoute, AppPage>,
}

impl App {
    fn new() -> (Self, Task<AppMessage>) {
        let navigator = NavigatorBuilder::new()
            .route(AppRoute::Home, || AppPage::Home(HomePage::default()))
            .route(AppRoute::User, || AppPage::User(UserPage::default()))
            .root(AppRoute::Home)
            .try_build()
            .unwrap();

        (Self { navigator }, Task::none())
    }
}
```

### 运行 Demo

```bash
cargo run -p demo_app
```

Demo 包含四个页面：
- **Home** — 计数器演示
- **User** — 用户列表 + 异步加载
- **Setting** — 主题切换（深色/浅色）
- **Dashboard** — 嵌套导航演示

## API 概览

### 核心 Trait

| Trait | 描述 |
|-------|------|
| `Route` | 路由标识，通过 `#[derive(Route)]` 为枚举自动实现 |
| `Page` | MVU 页面抽象，包含 State + Message + Update + View + 生命周期 |
| `AppEvent` | EventBus 事件类型约束 |

### 核心类型

| 类型 | 描述 |
|------|------|
| `Navigator<R, P>` | 导航引擎，集成 Stack + Cache + Registry + Task |
| `NavigatorBuilder<R, P>` | 链式构建器：`.route().root().try_build()` |
| `PageStack<R, P>` | 页面历史栈，管理 push/pop/replace/reset |
| `PageCache<R, P>` | 页面缓存，支持 Destroy/KeepAlive/LRU |
| `PageRegistry<R, P>` | 页面工厂注册中心 |
| `PageHost<R, P>` | Route → PageInstance 创建层 |
| `PageInstance<R, P>` | 页面实例（route + page + cache） |
| `PageContext` | 页面运行上下文（EventBus + ServiceContainer） |
| `ServiceContainer` | DI 容器 |
| `EventBus` | 跨页面事件发布/订阅 |
| `GlobalStore` | 全局状态存储 |
| `TaskSupervisor<K>` | 异步任务管理，绑定 Page 生命周期 |
| `NestedNavigator<R, P>` | 嵌套导航器 |

### 枚举

| 枚举 | 描述 |
|------|------|
| `NavigatorError` | 导航错误：PageNotFound、TaskFailed、InvalidRoute、BuildNotReady |
| `CachePolicy` | 缓存策略：Destroy、KeepAlive、Lru(usize) |
| `LifecycleState` | 页面生命周期：Created、Active、Suspended、Destroyed |

### 过程宏

| 宏 | 用法 |
|----|------|
| `#[derive(Route)]` | 为枚举自动实现 Route trait |
| `#[derive(Page)]` + `#[page(message = ...)]` | 为结构体自动实现 Page trait（默认 update/view 为空实现） |

## 技术栈

| 组件 | 版本 | 用途 |
|------|------|------|
| Rust | 1.95+ (edition 2024) | 语言 |
| iced | 0.14 | GUI 框架 |
| syn | 2 | 过程宏解析 |
| quote | 1 | 过程宏代码生成 |
| thiserror | 2 | 错误定义 |
| uuid | 1 | Task 唯一标识 |
| parking_lot | 0.12 | 高效同步原语 |

## 开发命令

```bash
# 构建
cargo build

# 发布构建
cargo build --release

# 测试
cargo test

# 代码检查
cargo clippy -- -D warnings

# 格式化
cargo fmt -- --check

# 运行示例
cargo run -p demo_app
```

## 性能评测

核心库（Navigator / EventBus / PageCache）使用 [Criterion](https://github.com/bheisler/criterion.rs) 建立性能基线，便于后续优化前后对比。

```bash
# 运行全部基准
cargo bench --package iced_navigator

# 只运行某个模块（navigator / eventbus / cache）
cargo bench --package iced_navigator -- navigator
cargo bench --package iced_navigator -- eventbus
cargo bench --package iced_navigator -- cache

# 保存当前结果作为基线（如 v0.3.1）
cargo bench --package iced_navigator -- --save-baseline v0.3.1

# 与已保存基线对比
cargo bench --package iced_navigator -- --load-baseline v0.3.1
```

基准数据保存在 `target/criterion/`（已被 `.gitignore` 忽略，不纳入版本控制）。

## 许可证

MIT