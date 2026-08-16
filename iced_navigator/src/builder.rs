//! NavigatorBuilder — 链式构建 API。
//!
//! 提供流畅的页面注册与导航器构建体验。

use crate::{
    cache::CachePolicy, context::PageContext, error::NavigatorError, host::PageHost,
    navigator::Navigator, page::Page, registry::PageRegistry, route::Route,
};

/// 导航器构建器。
///
/// 链式注册页面工厂，并构建 Navigator。
///
/// 泛型 P 是具体的 Page 类型（通常是用户定义的枚举 Page）。
pub struct NavigatorBuilder<R: Route, P: Page> {
    registry: PageRegistry<R, P>,
    cache: CachePolicy,
    root: Option<R>,
}

impl<R: Route, P: Page> NavigatorBuilder<R, P> {
    pub fn new() -> Self {
        Self {
            registry: PageRegistry::new(),
            cache: CachePolicy::Destroy,
            root: None,
        }
    }

    /// 注册页面工厂。
    ///
    /// 工厂闭包返回具体的 Page 类型 P（通常是用户定义的枚举 Page 变体）。
    pub fn route(mut self, route: R, factory: impl Fn() -> P + 'static) -> Self {
        self.registry.register_factory(route, factory);
        self
    }

    /// 设置根路由。
    pub fn root(mut self, route: R) -> Self {
        self.root = Some(route);
        self
    }

    /// 设置默认缓存策略（push 时未显式指定时使用）。
    pub fn cache(mut self, policy: CachePolicy) -> Self {
        self.cache = policy;
        self
    }

    /// 构建 Navigator。
    ///
    /// 返回 `Err(NavigatorError::BuildNotReady)` 如果未设置 root 路由。
    /// root 路由必须已通过 `.route()` 注册。
    pub fn try_build(self) -> Result<Navigator<R, P>, NavigatorError> {
        let root = self.root.ok_or(NavigatorError::BuildNotReady)?;
        let host = PageHost::new(self.registry);
        Navigator::try_new(root, host, PageContext::new(), self.cache)
    }
}

impl<R: Route, P: Page> Default for NavigatorBuilder<R, P> {
    fn default() -> Self {
        Self::new()
    }
}
