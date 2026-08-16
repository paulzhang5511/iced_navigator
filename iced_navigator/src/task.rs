//! TaskSupervisor — 异步任务管理器。
//!
//! 将 Task 绑定到 Page 生命周期，Page 销毁时自动取消关联任务。
//!
//! 使用 iced 0.14 原生的 `Task::abortable()` 和 `task::Handle` 实现真实取消，
//! 无需引入 tokio 或自建 CancellationToken。

use std::collections::HashMap;

use iced::task::Handle;
use uuid::Uuid;

/// Task 句柄 — 包含唯一标识、所属页面 ID 和 iced 取消句柄。
///
/// 当 `handle` 为 `None` 时，表示该任务是通过 `spawn_id` 注册的占位任务
/// （未关联实际 iced Task），取消时仅标记 `cancelled` 标志位。
pub struct TaskHandle<K> {
    pub id: Uuid,
    pub page_id: K,
    /// iced 原生取消句柄（若任务通过 spawn 注册则存在）
    pub handle: Option<Handle>,
    /// 占位任务的取消标志（handle 为 None 时使用）
    pub cancelled: bool,
}

/// 任务管理器。
///
/// 管理所有 Page 相关的异步任务，支持按页面批量取消。
/// 泛型 `K` 通常为 Route 类型，用作 page_id。
pub struct TaskSupervisor<K: Eq + std::hash::Hash + Clone> {
    tasks: HashMap<Uuid, TaskHandle<K>>,
    /// page_id → task id 反向索引，O(1) 查找某页面的所有任务
    page_index: HashMap<K, Vec<Uuid>>,
}

impl<K: Eq + std::hash::Hash + Clone> TaskSupervisor<K> {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            page_index: HashMap::new(),
        }
    }

    /// 注册一个真实的 iced Task，返回包装后的 Task 和任务 ID。
    ///
    /// 内部调用 `task.abortable()` 获得 `(Task<M>, Handle)`，
    /// 存储 Handle，返回包装后的 Task 供调用方执行。
    /// 当 `cancel` 或 `cancel_page` 被调用时，Handle::abort() 会被触发，
    /// 真正中止异步操作。
    pub fn spawn<M: Send + 'static>(
        &mut self,
        page_id: K,
        task: iced::Task<M>,
    ) -> (Uuid, iced::Task<M>) {
        let id = Uuid::new_v4();
        let (abortable_task, handle) = task.abortable();
        self.tasks.insert(
            id,
            TaskHandle {
                id,
                page_id: page_id.clone(),
                handle: Some(handle),
                cancelled: false,
            },
        );
        self.page_index.entry(page_id).or_default().push(id);
        (id, abortable_task)
    }

    /// 仅注册一个任务 ID（不关联实际 iced Task），返回任务 ID。
    ///
    /// 用于测试或占位场景。取消时仅标记 `cancelled` 标志位，
    /// 无法真正中止异步操作。生产代码应优先使用 `spawn`。
    pub fn spawn_id(&mut self, page_id: K) -> Uuid {
        let id = Uuid::new_v4();
        self.tasks.insert(
            id,
            TaskHandle {
                id,
                page_id: page_id.clone(),
                handle: None,
                cancelled: false,
            },
        );
        self.page_index.entry(page_id).or_default().push(id);
        id
    }

    /// 取消指定任务。
    ///
    /// 若任务有 iced Handle，调用 `Handle::abort()` 真正中止异步操作。
    /// 同时标记 `cancelled` 标志位。
    pub fn cancel(&mut self, id: Uuid) {
        if let Some(handle) = self.tasks.get_mut(&id) {
            if let Some(ref h) = handle.handle {
                h.abort();
            }
            handle.cancelled = true;
        }
    }

    /// 取消指定页面的所有任务（O(1) 查找 + O(k) 取消）。
    ///
    /// `k` 为该页面的任务数。遍历引用而非克隆任务 ID 列表。
    pub fn cancel_page(&mut self, page_id: &K) {
        if let Some(task_ids) = self.page_index.get(page_id) {
            for &id in task_ids {
                if let Some(handle) = self.tasks.get_mut(&id) {
                    if let Some(ref h) = handle.handle {
                        h.abort();
                    }
                    handle.cancelled = true;
                }
            }
        }
    }

    /// 取消所有任务。
    pub fn cancel_all(&mut self) {
        for handle in self.tasks.values_mut() {
            if let Some(ref h) = handle.handle {
                h.abort();
            }
            handle.cancelled = true;
        }
    }

    /// 检查任务是否已取消。
    ///
    /// 优先检查 iced Handle 的 `is_aborted()` 状态，
    /// 占位任务（无 Handle）检查 `cancelled` 标志位。
    /// 未知任务 ID 视为已取消。
    pub fn is_cancelled(&self, id: &Uuid) -> bool {
        match self.tasks.get(id) {
            None => true,
            Some(h) => h.cancelled || h.handle.as_ref().is_some_and(|handle| handle.is_aborted()),
        }
    }

    /// 移除已完成/已取消的任务（同步清理反向索引）。
    pub fn cleanup(&mut self) {
        let cancelled_ids: Vec<Uuid> = self
            .tasks
            .iter()
            .filter(|(_, h)| h.cancelled)
            .map(|(id, _)| *id)
            .collect();
        for id in cancelled_ids {
            if let Some(handle) = self.tasks.remove(&id)
                && let Some(task_ids) = self.page_index.get_mut(&handle.page_id)
            {
                task_ids.retain(|t| *t != id);
                if task_ids.is_empty() {
                    self.page_index.remove(&handle.page_id);
                }
            }
        }
    }

    /// 活跃任务数。
    pub fn active_count(&self) -> usize {
        self.tasks.values().filter(|h| !h.cancelled).count()
    }

    /// 总任务数（含已取消）。
    pub fn total_count(&self) -> usize {
        self.tasks.len()
    }
}

impl<K: Eq + std::hash::Hash + Clone> Default for TaskSupervisor<K> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spawn_id_task() {
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        let id = supervisor.spawn_id("page-1");
        assert!(!supervisor.is_cancelled(&id));
        assert_eq!(supervisor.active_count(), 1);
    }

    #[test]
    fn test_cancel_id_task() {
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        let id = supervisor.spawn_id("page-1");
        supervisor.cancel(id);
        assert!(supervisor.is_cancelled(&id));
        assert_eq!(supervisor.active_count(), 0);
    }

    #[test]
    fn test_cancel_page() {
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        supervisor.spawn_id("page-1");
        supervisor.spawn_id("page-1");
        let id3 = supervisor.spawn_id("page-2");
        supervisor.cancel_page(&"page-1");
        assert!(!supervisor.is_cancelled(&id3));
        assert_eq!(supervisor.active_count(), 1);
    }

    #[test]
    fn test_cancel_all() {
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        supervisor.spawn_id("page-1");
        supervisor.spawn_id("page-2");
        supervisor.cancel_all();
        assert_eq!(supervisor.active_count(), 0);
    }

    #[test]
    fn test_cleanup_removes_cancelled() {
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        let id = supervisor.spawn_id("page-1");
        supervisor.spawn_id("page-2");
        supervisor.cancel(id);
        supervisor.cleanup();
        assert_eq!(supervisor.total_count(), 1);
        // 验证反向索引也被清理
        assert!(!supervisor.page_index.contains_key(&"page-1"));
        assert!(supervisor.page_index.contains_key(&"page-2"));
    }

    #[test]
    fn test_unknown_id_is_cancelled() {
        let supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        assert!(supervisor.is_cancelled(&Uuid::new_v4()));
    }

    #[test]
    fn test_spawn_real_task() {
        // 验证 spawn 真实 iced Task 时返回包装后的 Task 和 ID
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        let task: iced::Task<i32> = iced::Task::done(42);
        let (id, _wrapped_task) = supervisor.spawn("page-1", task);
        assert!(!supervisor.is_cancelled(&id));
        assert_eq!(supervisor.active_count(), 1);
        // Handle 存在
        assert!(supervisor.tasks.get(&id).unwrap().handle.is_some());
    }

    #[test]
    fn test_cancel_real_task_aborts() {
        // 验证取消真实 Task 后 is_aborted 返回 true
        let mut supervisor: TaskSupervisor<&str> = TaskSupervisor::new();
        let task: iced::Task<i32> = iced::Task::done(42);
        let (id, _) = supervisor.spawn("page-1", task);
        assert!(!supervisor.is_cancelled(&id));
        supervisor.cancel(id);
        assert!(supervisor.is_cancelled(&id));
    }
}
