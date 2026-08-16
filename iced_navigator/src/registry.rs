//! PageRegistry — 页面工厂注册中心。
//!
//! 将 Route 映射到页面工厂函数，Navigator 通过 Registry 创建 PageInstance。

use std::collections::HashMap;

use crate::{error::NavigatorError, page::Page, route::Route, stack::PageInstance};

/// 页面注册中心。
///
/// 泛型 P 是具体的 Page 类型（通常是用户定义的枚举 Page），
/// 而非 Box<dyn ErasedPage>，确保静态分发。
pub struct PageRegistry<R: Route, P: Page> {
    factories: HashMap<R, Box<dyn Fn() -> P>>,
}

impl<R: Route, P: Page> PageRegistry<R, P> {
    pub fn new() -> Self {
        Self {
            factories: HashMap::new(),
        }
    }

    /// 注册页面工厂。
    pub fn register_factory(&mut self, route: R, factory: impl Fn() -> P + 'static) {
        self.factories.insert(route, Box::new(factory));
    }

    /// 创建页面实例。
    pub fn create(
        &self,
        route: &R,
        cache: crate::cache::CachePolicy,
    ) -> Result<PageInstance<R, P>, NavigatorError> {
        self.factories
            .get(route)
            .map(|f| PageInstance::new(route.clone(), f(), cache))
            .ok_or(NavigatorError::PageNotFound)
    }

    pub fn contains(&self, route: &R) -> bool {
        self.factories.contains_key(route)
    }

    pub fn len(&self) -> usize {
        self.factories.len()
    }

    pub fn is_empty(&self) -> bool {
        self.factories.is_empty()
    }
}

impl<R: Route, P: Page> Default for PageRegistry<R, P> {
    fn default() -> Self {
        Self::new()
    }
}
