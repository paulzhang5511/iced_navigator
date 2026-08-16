//! PageHost — Route 到 PageInstance 的映射层。
//!
//! PageHost 负责从 Registry 创建 PageInstance 并管理其生命周期。

use crate::{
    cache::CachePolicy, error::NavigatorError, page::Page, registry::PageRegistry, route::Route,
    stack::PageInstance,
};

/// PageHost — 负责从 Route 创建和管理 PageInstance。
///
/// 泛型 P 是具体的 Page 类型（通常是用户定义的枚举 Page）。
pub struct PageHost<R: Route, P: Page> {
    registry: PageRegistry<R, P>,
}

impl<R: Route, P: Page> PageHost<R, P> {
    pub fn new(registry: PageRegistry<R, P>) -> Self {
        Self { registry }
    }

    /// 注册中心（不可变引用）。
    pub fn registry(&self) -> &PageRegistry<R, P> {
        &self.registry
    }

    /// 注册中心（可变引用）— 允许 Navigator 通过 host 注册新页面。
    pub fn registry_mut(&mut self) -> &mut PageRegistry<R, P> {
        &mut self.registry
    }

    /// 创建页面实例（默认 Created 状态）。
    pub fn create(&self, route: &R) -> Result<PageInstance<R, P>, NavigatorError> {
        self.registry.create(route, CachePolicy::Destroy)
    }

    /// 创建带缓存策略的页面实例（默认 Created 状态）。
    pub fn create_with_cache(
        &self,
        route: &R,
        cache: CachePolicy,
    ) -> Result<PageInstance<R, P>, NavigatorError> {
        self.registry.create(route, cache)
    }
}
