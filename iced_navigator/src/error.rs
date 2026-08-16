//! NavigatorError — 导航框架错误定义。

use thiserror::Error;

/// 导航器错误类型。
#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavigatorError {
    /// 页面未找到
    #[error("page not found for route")]
    PageNotFound,

    /// 任务执行失败
    #[error("task failed: {0}")]
    TaskFailed(String),

    /// 无效路由
    #[error("invalid route")]
    InvalidRoute,

    /// 构建器未就绪（缺少 root 路由）
    #[error("builder not ready: root route not set")]
    BuildNotReady,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_not_found_display() {
        let err = NavigatorError::PageNotFound;
        assert_eq!(err.to_string(), "page not found for route");
    }

    #[test]
    fn test_task_failed_display() {
        let err = NavigatorError::TaskFailed("network timeout".into());
        assert_eq!(err.to_string(), "task failed: network timeout");
    }

    #[test]
    fn test_invalid_route_display() {
        let err = NavigatorError::InvalidRoute;
        assert_eq!(err.to_string(), "invalid route");
    }

    #[test]
    fn test_clone() {
        let err = NavigatorError::PageNotFound;
        assert_eq!(err.clone(), err);
    }

    #[test]
    fn test_equality() {
        assert_eq!(NavigatorError::PageNotFound, NavigatorError::PageNotFound);
        assert_ne!(NavigatorError::PageNotFound, NavigatorError::InvalidRoute);
        assert_eq!(
            NavigatorError::TaskFailed("a".into()),
            NavigatorError::TaskFailed("a".into()),
        );
        assert_ne!(
            NavigatorError::TaskFailed("a".into()),
            NavigatorError::TaskFailed("b".into()),
        );
    }
}
