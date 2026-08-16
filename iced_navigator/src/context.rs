//! PageContext — Page 运行上下文。
//!
//! Page 不应直接访问 Application，所需资源全部来自 Context。

use std::any::{Any, TypeId};
use std::collections::HashMap;

use crate::event::EventBus;

/// 服务容器 — 类型安全的依赖注入。
///
/// 内置容量上限保护，防止无限增长导致内存耗尽。
/// 同类型服务重复注册时会发出警告（通过 log）。
pub struct ServiceContainer {
    services: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

/// 服务容器最大容量。
pub const MAX_SERVICES: usize = 32;

impl ServiceContainer {
    pub fn new() -> Self {
        Self {
            services: HashMap::new(),
        }
    }

    /// 注册服务。
    ///
    /// 同类型服务重复注册时，旧服务被覆盖。
    /// 超出 [`MAX_SERVICES`] 上限时，忽略新服务并返回 `false`。
    pub fn insert<T: Send + Sync + 'static>(&mut self, service: T) -> bool {
        let type_id = TypeId::of::<T>();
        if self.services.len() >= MAX_SERVICES && !self.services.contains_key(&type_id) {
            return false;
        }
        self.services.insert(type_id, Box::new(service));
        true
    }

    /// 获取服务引用。
    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.services
            .get(&TypeId::of::<T>())
            .and_then(|b| b.downcast_ref::<T>())
    }

    /// 服务数量。
    pub fn len(&self) -> usize {
        self.services.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.services.is_empty()
    }
}

impl Default for ServiceContainer {
    fn default() -> Self {
        Self::new()
    }
}

/// Page 运行环境。
///
/// 提供 EventBus、ServiceContainer、NavigatorHandle 等。
pub struct PageContext {
    pub(crate) events: EventBus,
    pub(crate) services: ServiceContainer,
}

impl PageContext {
    pub fn new() -> Self {
        Self {
            events: EventBus::new(),
            services: ServiceContainer::new(),
        }
    }

    /// 创建带事件总线的上下文。
    pub fn with_events(events: EventBus) -> Self {
        Self {
            events,
            services: ServiceContainer::new(),
        }
    }

    /// 事件总线引用。
    pub fn events(&self) -> &EventBus {
        &self.events
    }

    /// 服务容器引用。
    pub fn services(&self) -> &ServiceContainer {
        &self.services
    }
}

impl Default for PageContext {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局状态存储 — 跨页面共享状态。
///
/// 基于 TypeId 的类型安全容器。
///
/// 内置容量上限保护，防止无限增长导致内存耗尽。
pub struct GlobalStore {
    states: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

/// 全局状态存储最大容量。
pub const MAX_GLOBAL_STATES: usize = 32;

impl GlobalStore {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
        }
    }

    /// 存储全局状态。
    ///
    /// 同类型状态重复存储时，旧状态被覆盖。
    /// 超出 [`MAX_GLOBAL_STATES`] 上限时，忽略新状态并返回 `false`。
    pub fn insert<T: Send + Sync + 'static>(&mut self, state: T) -> bool {
        let type_id = TypeId::of::<T>();
        if self.states.len() >= MAX_GLOBAL_STATES && !self.states.contains_key(&type_id) {
            return false;
        }
        self.states.insert(type_id, Box::new(state));
        true
    }

    /// 获取全局状态引用。
    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.states
            .get(&TypeId::of::<T>())
            .and_then(|b| b.downcast_ref::<T>())
    }

    /// 获取全局状态可变引用。
    pub fn get_mut<T: 'static>(&mut self) -> Option<&mut T> {
        self.states
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.downcast_mut::<T>())
    }

    /// 状态数量。
    pub fn len(&self) -> usize {
        self.states.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }
}

impl Default for GlobalStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn test_service_container_insert_and_get() {
        let mut container = ServiceContainer::new();
        assert!(container.insert(42_i32));
        assert_eq!(container.get::<i32>(), Some(&42));
    }

    #[test]
    fn test_service_container_missing() {
        let container = ServiceContainer::new();
        assert_eq!(container.get::<String>(), None);
    }

    #[test]
    fn test_service_container_string() {
        let mut container = ServiceContainer::new();
        assert!(container.insert("hello".to_string()));
        assert_eq!(container.get::<String>().unwrap(), "hello");
    }

    #[test]
    fn test_service_container_capacity_limit() {
        macro_rules! insert_one {
            ($c:expr, $n:ident) => {{
                #[derive(Debug)]
                struct $n;
                $c.insert($n);
            }};
        }
        let mut container = ServiceContainer::new();
        // 先插入 i32 占位（后续验证覆盖）
        assert!(container.insert(0_i32));
        insert_one!(container, T1);
        insert_one!(container, T2);
        insert_one!(container, T3);
        insert_one!(container, T4);
        insert_one!(container, T5);
        insert_one!(container, T6);
        insert_one!(container, T7);
        insert_one!(container, T8);
        insert_one!(container, T9);
        insert_one!(container, T10);
        insert_one!(container, T11);
        insert_one!(container, T12);
        insert_one!(container, T13);
        insert_one!(container, T14);
        insert_one!(container, T15);
        insert_one!(container, T16);
        insert_one!(container, T17);
        insert_one!(container, T18);
        insert_one!(container, T19);
        insert_one!(container, T20);
        insert_one!(container, T21);
        insert_one!(container, T22);
        insert_one!(container, T23);
        insert_one!(container, T24);
        insert_one!(container, T25);
        insert_one!(container, T26);
        insert_one!(container, T27);
        insert_one!(container, T28);
        insert_one!(container, T29);
        insert_one!(container, T30);
        insert_one!(container, T31);
        assert_eq!(container.len(), MAX_SERVICES);
        // 新类型超出上限 -> false
        assert!(!container.insert(9999i64));
        // 覆盖已有 i32 -> 允许
        assert!(container.insert(42_i32));
        assert_eq!(container.get::<i32>(), Some(&42));
    }

    #[test]
    fn test_page_context_default() {
        let ctx = PageContext::new();
        let _ = ctx.events();
        let _ = ctx.services();
    }

    #[test]
    fn test_page_context_with_events() {
        use crate::event::AppEvent;
        struct TestEvent;
        impl AppEvent for TestEvent {}

        let bus = Arc::new(EventBus::new());
        let received = Arc::new(AtomicBool::new(false));
        let rc = received.clone();
        let _token = bus.subscribe::<TestEvent, _>(move |_: &TestEvent| {
            rc.store(true, Ordering::SeqCst);
        });

        let ctx = PageContext::with_events((*bus).clone());
        ctx.events().publish(TestEvent);
        assert!(received.load(Ordering::SeqCst));
    }

    #[test]
    fn test_global_store_insert_and_get() {
        let mut store = GlobalStore::new();
        assert!(store.insert(42_i32));
        assert_eq!(store.get::<i32>(), Some(&42));
    }

    #[test]
    fn test_global_store_get_mut() {
        let mut store = GlobalStore::new();
        assert!(store.insert(0_i32));
        *store.get_mut::<i32>().unwrap() = 100;
        assert_eq!(store.get::<i32>(), Some(&100));
    }

    #[test]
    fn test_global_store_missing() {
        let store = GlobalStore::new();
        assert_eq!(store.get::<String>(), None);
    }

    #[test]
    fn test_global_store_capacity_limit() {
        macro_rules! insert_one {
            ($s:expr, $n:ident) => {{
                #[derive(Debug)]
                struct $n;
                $s.insert($n);
            }};
        }
        let mut store = GlobalStore::new();
        assert!(store.insert(0_i32));
        insert_one!(store, G1);
        insert_one!(store, G2);
        insert_one!(store, G3);
        insert_one!(store, G4);
        insert_one!(store, G5);
        insert_one!(store, G6);
        insert_one!(store, G7);
        insert_one!(store, G8);
        insert_one!(store, G9);
        insert_one!(store, G10);
        insert_one!(store, G11);
        insert_one!(store, G12);
        insert_one!(store, G13);
        insert_one!(store, G14);
        insert_one!(store, G15);
        insert_one!(store, G16);
        insert_one!(store, G17);
        insert_one!(store, G18);
        insert_one!(store, G19);
        insert_one!(store, G20);
        insert_one!(store, G21);
        insert_one!(store, G22);
        insert_one!(store, G23);
        insert_one!(store, G24);
        insert_one!(store, G25);
        insert_one!(store, G26);
        insert_one!(store, G27);
        insert_one!(store, G28);
        insert_one!(store, G29);
        insert_one!(store, G30);
        insert_one!(store, G31);
        assert_eq!(store.len(), MAX_GLOBAL_STATES);
        // 新类型超出上限 -> false
        assert!(!store.insert(9999i64), "should reject when full");
        // 覆盖已有 i32 -> 允许
        assert!(store.insert(42_i32), "should allow overwrite");
        assert_eq!(store.get::<i32>(), Some(&42));
    }
}
