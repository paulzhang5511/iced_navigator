//! iced_navigator
//!
//! 一个基于 iced MVU 架构的页面导航框架。
//!
//! ## 快速开始
//!
//! ```ignore
//! use iced_navigator::prelude::*;
//! use iced_navigator_macros::Route;
//!
//! #[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
//! enum AppRoute {
//!     Home,
//!     User,
//!     Setting,
//! }
//! ```

// 使 crate 可以以 `::iced_navigator` 路径引用自身，用于过程宏展开。
extern crate self as iced_navigator;

// 公开导出核心 trait，供过程宏生成代码引用。
pub use crate::page::Page;
pub use crate::route::Route;

// 公开导出所有模块
pub use crate::builder::NavigatorBuilder;
pub use crate::cache::CachePolicy;
pub use crate::cache::PageCache;
pub use crate::context::GlobalStore;
pub use crate::context::MAX_GLOBAL_STATES;
pub use crate::context::MAX_SERVICES;
pub use crate::context::PageContext;
pub use crate::context::ServiceContainer;
pub use crate::error::NavigatorError;
pub use crate::event::AppEvent;
pub use crate::event::EventBus;
pub use crate::host::PageHost;
pub use crate::navigator::Navigator;
pub use crate::navigator::NestedNavigator;
pub use crate::registry::PageRegistry;
pub use crate::stack::LifecycleState;
pub use crate::stack::PageEntry;
pub use crate::stack::PageInstance;
pub use crate::stack::PageStack;
pub use crate::task::TaskHandle;
pub use crate::task::TaskSupervisor;

mod builder;
mod cache;
mod context;
mod error;
mod event;
mod host;
mod navigator;
mod page;
mod registry;
mod route;
mod stack;
mod task;

pub mod prelude {
    pub use crate::AppEvent;
    pub use crate::CachePolicy;
    pub use crate::EventBus;
    pub use crate::GlobalStore;
    pub use crate::LifecycleState;
    pub use crate::Navigator;
    pub use crate::NavigatorBuilder;
    pub use crate::NavigatorError;
    pub use crate::NestedNavigator;
    pub use crate::Page;
    pub use crate::PageCache;
    pub use crate::PageContext;
    pub use crate::PageEntry;
    pub use crate::PageHost;
    pub use crate::PageInstance;
    pub use crate::PageRegistry;
    pub use crate::PageStack;
    pub use crate::Route;
    pub use crate::ServiceContainer;
    pub use crate::TaskHandle;
    pub use crate::TaskSupervisor;
}
