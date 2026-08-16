//! EventBus — 跨页面事件发布/订阅。
//!
//! 页面之间通过 EventBus 通信，而非直接耦合。
//!
//! 安全约束：
//! - 每种事件类型最多 MAX_SUBSCRIBERS_PER_TYPE 个订阅者
//! - 重复 subscribe 同一闭包不会被去重，调用方应自行控制
//! - 支持 `unsubscribe` 令牌，页面 destroy 时应释放

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::RwLock;

/// 每种事件类型的最大订阅者数量。
///
/// 防止恶意或错误代码通过无限订阅导致内存耗尽。
pub const MAX_SUBSCRIBERS_PER_TYPE: usize = 64;

/// 订阅者唯一标识。
type SubscriberId = u64;

/// 取消订阅令牌。
///
/// 持有此令牌可取消对应的订阅。页面应在 `destroyed()` 中
/// 释放所有订阅令牌，避免内存泄漏。
///
/// 令牌在 drop 时从订阅者列表中**真正移除**，所占配额立即释放。
pub struct SubscriptionToken {
    bus: Arc<EventBus>,
    type_id: TypeId,
    /// 订阅者唯一标识（按 ID 移除，不受列表增删影响）
    id: SubscriberId,
}

impl Drop for SubscriptionToken {
    fn drop(&mut self) {
        let mut writers = self.bus.inner.write();
        if let Some(handlers) = writers.get_mut(&self.type_id) {
            handlers.retain(|entry| entry.id != self.id);
            if handlers.is_empty() {
                writers.remove(&self.type_id);
            }
        }
    }
}

/// 应用事件 trait。
///
/// 所有跨页面事件必须实现此 trait。
pub trait AppEvent: Send + Sync + 'static {}

/// 事件回调函数类型。
type Handler = Arc<dyn Fn(&(dyn Any + Send)) + Send + Sync>;

/// 订阅者条目 — 唯一 ID + 回调。
struct SubscriberEntry {
    id: SubscriberId,
    handler: Handler,
}

/// 事件订阅者列表类型。
///
/// 回调以 `Arc<dyn Fn>` 存储，`publish` 时 clone 出 handler Arc 列表，
/// 释放读锁后执行回调，避免死锁（回调内 subscribe 不会死锁）。
type SubscriberList = Vec<SubscriberEntry>;

/// 事件总线。
///
/// 支持类型化的事件发布与订阅，内置订阅者数量上限保护。
///
/// 内部使用 `Arc<RwLock<...>>` 实现廉价 Clone；`next_id` 随 Clone 共享，
/// 保证同一总线的克隆视图分配不重复的订阅者 ID。
#[derive(Clone)]
pub struct EventBus {
    inner: Arc<RwLock<HashMap<TypeId, SubscriberList>>>,
    next_id: Arc<AtomicU64>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(AtomicU64::new(0)),
        }
    }

    /// 发布事件，广播给所有订阅者。
    ///
    /// 在读锁内 clone 出订阅者 handler Arc 列表，释放锁后执行回调，
    /// 避免回调内 subscribe 导致死锁。
    ///
    /// # panic 隔离
    ///
    /// 每个回调用 `catch_unwind` 包裹：单个订阅者 panic 不会
    /// 中断后续订阅者，也不会使 `publish` 本身 panic。
    pub fn publish<E: AppEvent>(&self, event: E) {
        let type_id = TypeId::of::<E>();
        let handlers: Vec<Handler> = {
            let readers = self.inner.read();
            readers
                .get(&type_id)
                .map(|entries| entries.iter().map(|e| Arc::clone(&e.handler)).collect())
                .unwrap_or_default()
        };
        if !handlers.is_empty() {
            let boxed: Box<dyn Any + Send> = Box::new(event);
            for handler in handlers {
                // 隔离单个回调的 panic，保证后续订阅者仍被通知
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    handler(&*boxed);
                }));
            }
        }
    }

    /// 订阅事件类型，返回取消令牌。
    ///
    /// 每种事件类型最多 [`MAX_SUBSCRIBERS_PER_TYPE`] 个订阅者。
    /// 超出上限时返回 `None`。
    ///
    /// 页面应在 `destroyed()` 中释放返回的令牌，或依靠 drop 自动清理。
    /// 令牌 drop 后订阅被真正移除，配额立即释放。
    pub fn subscribe<E: AppEvent, F: Fn(&E) + Send + Sync + 'static>(
        self: &Arc<Self>,
        handler: F,
    ) -> Option<SubscriptionToken> {
        let type_id = TypeId::of::<E>();
        let mut writers = self.inner.write();
        let handlers = writers.entry(type_id).or_default();

        // 订阅者数量上限保护
        if handlers.len() >= MAX_SUBSCRIBERS_PER_TYPE {
            return None;
        }

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        handlers.push(SubscriberEntry {
            id,
            handler: Arc::new(move |event: &(dyn Any + Send)| {
                if let Some(e) = event.downcast_ref::<E>() {
                    handler(e);
                }
            }),
        });

        Some(SubscriptionToken {
            bus: Arc::clone(self),
            type_id,
            id,
        })
    }

    /// 订阅者总数（所有事件类型，不含已 drop 的令牌）。
    pub fn total_subscribers(&self) -> usize {
        let readers = self.inner.read();
        readers.values().map(|v| v.len()).sum()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    struct UserLoginEvent {
        user_id: u64,
    }
    impl AppEvent for UserLoginEvent {}

    struct ThemeChangedEvent;
    impl AppEvent for ThemeChangedEvent {}

    #[test]
    fn test_publish_and_subscribe() {
        let bus = Arc::new(EventBus::new());
        let received = Arc::new(AtomicBool::new(false));
        let received_clone = received.clone();

        let _token = bus.subscribe::<UserLoginEvent, _>(move |event| {
            assert_eq!(event.user_id, 42);
            received_clone.store(true, Ordering::SeqCst);
        });

        bus.publish(UserLoginEvent { user_id: 42 });
        assert!(received.load(Ordering::SeqCst));
    }

    #[test]
    fn test_multiple_subscribers() {
        let bus = Arc::new(EventBus::new());
        let count = Arc::new(AtomicUsize::new(0));
        let c1 = count.clone();
        let c2 = count.clone();

        let _t1 = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            c1.fetch_add(1, Ordering::SeqCst);
        });
        let _t2 = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            c2.fetch_add(1, Ordering::SeqCst);
        });

        bus.publish(ThemeChangedEvent);
        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_no_subscriber_does_not_panic() {
        let bus = EventBus::new();
        bus.publish(ThemeChangedEvent);
    }

    #[test]
    fn test_different_event_types() {
        let bus = Arc::new(EventBus::new());
        let theme_received = Arc::new(AtomicBool::new(false));
        let login_received = Arc::new(AtomicBool::new(false));
        let tr = theme_received.clone();
        let lr = login_received.clone();

        let _tt = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            tr.store(true, Ordering::SeqCst);
        });
        let _lt = bus.subscribe::<UserLoginEvent, _>(move |_| {
            lr.store(true, Ordering::SeqCst);
        });

        bus.publish(UserLoginEvent { user_id: 1 });
        assert!(login_received.load(Ordering::SeqCst));
        assert!(!theme_received.load(Ordering::SeqCst));
    }

    #[test]
    fn test_subscribe_during_publish_does_not_deadlock() {
        let bus = Arc::new(EventBus::new());
        let bus_clone = bus.clone();

        let _t = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            let _ = bus_clone.subscribe::<ThemeChangedEvent, _>(move |_| {});
        });

        bus.publish(ThemeChangedEvent);
    }

    #[test]
    fn test_panic_in_callback_does_not_block_others() {
        // R-3 回归测试：订阅者 A 的回调 panic 不得阻断订阅者 B，
        // 且 publish 本身不 panic。
        let bus = Arc::new(EventBus::new());
        let received = Arc::new(AtomicBool::new(false));
        let r = received.clone();

        let _t_a = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            panic!("订阅者 A 故意 panic");
        });
        let _t_b = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            r.store(true, Ordering::SeqCst);
        });

        bus.publish(ThemeChangedEvent);
        assert!(
            received.load(Ordering::SeqCst),
            "订阅者 B 应不受 A panic 影响"
        );
    }

    #[test]
    fn test_unsubscribe_token_drop_removes_handler() {
        let bus = Arc::new(EventBus::new());
        let count = Arc::new(AtomicUsize::new(0));
        let c = count.clone();

        let token = bus.subscribe::<ThemeChangedEvent, _>(move |_| {
            c.fetch_add(1, Ordering::SeqCst);
        });

        // 第一次 publish — 回调应执行
        bus.publish(ThemeChangedEvent);
        assert_eq!(count.load(Ordering::SeqCst), 1);

        // 取消订阅
        drop(token);

        // 第二次 publish — 回调不应执行
        bus.publish(ThemeChangedEvent);
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_subscriber_limit() {
        let bus = Arc::new(EventBus::new());
        let mut tokens = Vec::new();

        // 添加 MAX_SUBSCRIBERS_PER_TYPE 个订阅者
        for _ in 0..MAX_SUBSCRIBERS_PER_TYPE {
            let token = bus.subscribe::<ThemeChangedEvent, _>(move |_| {});
            assert!(token.is_some());
            tokens.push(token);
        }

        // 超出上限 -> None
        let overflow = bus.subscribe::<ThemeChangedEvent, _>(move |_| {});
        assert!(overflow.is_none());
    }

    #[test]
    fn test_total_subscribers() {
        let bus = Arc::new(EventBus::new());
        assert_eq!(bus.total_subscribers(), 0);

        let _t1 = bus.subscribe::<ThemeChangedEvent, _>(move |_| {});
        assert_eq!(bus.total_subscribers(), 1);

        let _t2 = bus.subscribe::<UserLoginEvent, _>(move |_| {});
        assert_eq!(bus.total_subscribers(), 2);
    }

    #[test]
    fn test_subscription_quota_released_after_drop() {
        // C-2 回归测试：令牌 drop 后配额必须释放。
        // 循环 subscribe→drop 64 次后，第 65 次订阅仍应成功。
        let bus = Arc::new(EventBus::new());
        for i in 0..MAX_SUBSCRIBERS_PER_TYPE {
            let token = bus.subscribe::<ThemeChangedEvent, _>(move |_| {});
            assert!(token.is_some(), "第 {i} 次订阅应成功");
            drop(token);
        }
        let next = bus.subscribe::<ThemeChangedEvent, _>(move |_| {});
        assert!(next.is_some(), "令牌 drop 后配额应被释放");
    }

    #[test]
    fn test_total_subscribers_excludes_dropped() {
        // C-2 回归测试：drop 后 total_subscribers 不应计入已移除订阅。
        let bus = Arc::new(EventBus::new());
        let token = bus.subscribe::<ThemeChangedEvent, _>(move |_| {}).unwrap();
        assert_eq!(bus.total_subscribers(), 1);
        drop(token);
        assert_eq!(bus.total_subscribers(), 0);
    }
}
