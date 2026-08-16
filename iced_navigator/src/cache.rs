//! PageCache — 页面缓存策略与页面唯一标识。

use std::collections::HashMap;
use std::collections::VecDeque;

/// 页面缓存策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CachePolicy {
    /// 离开时销毁页面实例
    Destroy,
    /// 保留页面实例，再次进入时复用
    KeepAlive,
    /// LRU 缓存，超出容量时淘汰最久未使用的页面
    Lru(usize),
}

/// 页面缓存容器。
///
/// 按**条目自身携带的 [`CachePolicy`]** 管理页面实例的保留与淘汰：
///
/// - `Destroy` / `Lru(0)`：不缓存，`insert` 原样返回；
/// - `KeepAlive`：永久缓存，**不参与 LRU 淘汰、不占 LRU 容量**；
/// - `Lru(n)`：按 LRU 顺序缓存，Lru 条目总数超过 `n` 时淘汰最久未使用者。
///
/// LRU 顺序用 `VecDeque` 维护，`pop_front()` 淘汰为 O(1)；
/// `retain()` 更新顺序为 O(n)，适合页面数 < 50 场景。
pub struct PageCache<R, P>
where
    R: Eq + std::hash::Hash,
{
    /// 条目：页面实例 + 该条目的缓存策略
    entries: HashMap<R, (P, CachePolicy)>,
    /// LRU 访问顺序（最近使用的在末尾）— 仅跟踪 Lru 条目
    lru_order: VecDeque<R>,
}

impl<R, P> PageCache<R, P>
where
    R: Eq + std::hash::Hash + Clone,
{
    /// 创建空缓存。
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            lru_order: VecDeque::new(),
        }
    }

    /// 插入页面实例（按条目策略管理）。
    ///
    /// 返回需要调用方销毁的条目（`Some((route, page, policy))`）：
    /// - 策略为 `Destroy` / `Lru(0)` 时，条目被拒绝缓存，原样返回；
    /// - 策略为 `Lru(n)` 且触发淘汰时，返回被淘汰的最旧条目。
    ///
    /// 返回 `None` 表示条目已成功缓存。调用方应对返回的条目
    /// 调用页面销毁逻辑（如 `Page::destroyed()`）。
    pub fn insert(
        &mut self,
        route: R,
        page: P,
        policy: CachePolicy,
    ) -> Option<(R, P, CachePolicy)> {
        match policy {
            // 不缓存：原样返回
            CachePolicy::Destroy | CachePolicy::Lru(0) => Some((route, page, policy)),
            // KeepAlive：永久缓存，不进 LRU 顺序
            CachePolicy::KeepAlive => {
                self.entries.insert(route, (page, policy));
                None
            }
            // Lru(n)：容量检查 + 淘汰
            CachePolicy::Lru(capacity) => {
                let mut evicted = None;
                // 仅当插入新条目时检查容量（覆盖已有条目不触发淘汰）
                if !self.entries.contains_key(&route)
                    && self.lru_order.len() >= capacity
                    && let Some(oldest) = self.lru_order.pop_front()
                    && let Some((old_page, old_policy)) = self.entries.remove(&oldest)
                {
                    evicted = Some((oldest, old_page, old_policy));
                }
                self.entries.insert(route.clone(), (page, policy));
                // 更新 LRU 顺序
                self.lru_order.retain(|r| r != &route);
                self.lru_order.push_back(route);
                evicted
            }
        }
    }

    /// 获取页面实例的可变引用。
    ///
    /// Lru 条目会更新访问顺序；KeepAlive 条目不受影响。
    pub fn get_mut(&mut self, route: &R) -> Option<&mut P> {
        if let Some((_, policy)) = self.entries.get(route)
            && matches!(policy, CachePolicy::Lru(_))
        {
            self.lru_order.retain(|r| r != route);
            self.lru_order.push_back(route.clone());
        }
        self.entries.get_mut(route).map(|(page, _)| page)
    }

    /// 取出页面实例（从缓存中移除）。
    pub fn take(&mut self, route: &R) -> Option<P> {
        self.lru_order.retain(|r| r != route);
        self.entries.remove(route).map(|(page, _)| page)
    }

    /// 排空缓存，返回所有条目（route, page, policy）。
    ///
    /// 供 `Navigator::reset` 使用：调用方应对每个条目执行销毁逻辑。
    pub fn drain(&mut self) -> Vec<(R, P, CachePolicy)> {
        self.lru_order.clear();
        self.entries
            .drain()
            .map(|(route, (page, policy))| (route, page, policy))
            .collect()
    }

    /// 缓存中包含指定路由？
    pub fn contains(&self, route: &R) -> bool {
        self.entries.contains_key(route)
    }

    /// 缓存大小。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<R, P> Default for PageCache<R, P>
where
    R: Eq + std::hash::Hash + Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_navigator_macros::Route;

    #[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
    enum TestRoute {
        Home,
        User(u64),
        Setting,
        Dashboard,
    }

    #[test]
    fn test_cache_policy_enum() {
        assert_eq!(CachePolicy::Destroy, CachePolicy::Destroy);
        assert_eq!(CachePolicy::KeepAlive, CachePolicy::KeepAlive);
        assert_eq!(CachePolicy::Lru(3), CachePolicy::Lru(3));
    }

    #[test]
    fn test_cache_insert_and_get() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        assert!(
            cache
                .insert(TestRoute::Home, "home_page".into(), CachePolicy::KeepAlive)
                .is_none()
        );
        assert!(cache.contains(&TestRoute::Home));
        assert_eq!(cache.get_mut(&TestRoute::Home).unwrap(), "home_page");
    }

    #[test]
    fn test_cache_take_removes() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home_page".into(), CachePolicy::KeepAlive);
        let taken = cache.take(&TestRoute::Home);
        assert_eq!(taken, Some("home_page".into()));
        assert!(!cache.contains(&TestRoute::Home));
    }

    #[test]
    fn test_cache_miss() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        assert!(cache.get_mut(&TestRoute::Home).is_none());
        assert!(cache.take(&TestRoute::Home).is_none());
    }

    #[test]
    fn test_destroy_policy_rejected() {
        // Destroy 策略不缓存：insert 原样返回条目
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        let rejected = cache.insert(TestRoute::Home, "home".into(), CachePolicy::Destroy);
        assert!(rejected.is_some());
        let (route, page, policy) = rejected.unwrap();
        assert_eq!(route, TestRoute::Home);
        assert_eq!(page, "home");
        assert_eq!(policy, CachePolicy::Destroy);
        assert!(cache.is_empty());
    }

    #[test]
    fn test_lru_eviction() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(2));
        cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::Lru(2));
        let evicted = cache.insert(TestRoute::Setting, "setting".into(), CachePolicy::Lru(2));
        // Home 应该被淘汰（最早插入）
        assert!(evicted.is_some());
        assert_eq!(evicted.unwrap().0, TestRoute::Home);
        assert!(!cache.contains(&TestRoute::Home));
        assert!(cache.contains(&TestRoute::User(1)));
        assert!(cache.contains(&TestRoute::Setting));
    }

    #[test]
    fn test_lru_access_bumps() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(2));
        cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::Lru(2));
        // 访问 Home 使其变为最近使用
        cache.get_mut(&TestRoute::Home);
        cache.insert(TestRoute::Setting, "setting".into(), CachePolicy::Lru(2));
        // User(1) 应该被淘汰
        assert!(cache.contains(&TestRoute::Home));
        assert!(!cache.contains(&TestRoute::User(1)));
        assert!(cache.contains(&TestRoute::Setting));
    }

    #[test]
    fn test_cache_len() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        assert!(cache.is_empty());
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::KeepAlive);
        assert_eq!(cache.len(), 1);
        cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::KeepAlive);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn test_lru_zero_capacity_never_caches() {
        // Lru(0) 语义：容量为 0，insert 原样返回，永不缓存
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        let rejected = cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(0));
        assert!(rejected.is_some());
        assert!(!cache.contains(&TestRoute::Home));
        assert!(cache.is_empty());
    }

    #[test]
    fn test_lru_zero_capacity_take_returns_none() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(0));
        assert!(cache.take(&TestRoute::Home).is_none());
    }

    #[test]
    fn test_lru_multiple_access_order() {
        // N-1 严格断言：容量 3，插入 Home/User(1)/Setting，
        // 访问 Home 和 User(1) 后插入 Dashboard → Setting 被淘汰
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(3));
        cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::Lru(3));
        cache.insert(TestRoute::Setting, "setting".into(), CachePolicy::Lru(3));

        let _ = cache.get_mut(&TestRoute::Home);
        let _ = cache.get_mut(&TestRoute::User(1));

        let evicted = cache.insert(TestRoute::Dashboard, "dash".into(), CachePolicy::Lru(3));
        // Setting 是最久未使用者，必须被淘汰
        assert!(evicted.is_some());
        assert_eq!(evicted.unwrap().0, TestRoute::Setting);
        assert!(!cache.contains(&TestRoute::Setting));
        assert!(cache.contains(&TestRoute::Home));
        assert!(cache.contains(&TestRoute::User(1)));
        assert!(cache.contains(&TestRoute::Dashboard));
    }

    #[test]
    fn test_lru_eviction_order_after_multiple_access() {
        // 容量 2，插入 A, B → 访问 A → 插入 C → B 被淘汰
        // 再访问 C → 插入 D → A 被淘汰
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "a".into(), CachePolicy::Lru(2));
        cache.insert(TestRoute::User(1), "b".into(), CachePolicy::Lru(2));

        let _ = cache.get_mut(&TestRoute::Home);

        let evicted = cache.insert(TestRoute::Setting, "c".into(), CachePolicy::Lru(2));
        assert_eq!(evicted.unwrap().0, TestRoute::User(1));
        assert!(cache.contains(&TestRoute::Home));
        assert!(!cache.contains(&TestRoute::User(1)));
        assert!(cache.contains(&TestRoute::Setting));

        let _ = cache.get_mut(&TestRoute::Setting);

        let evicted = cache.insert(TestRoute::User(2), "d".into(), CachePolicy::Lru(2));
        assert_eq!(evicted.unwrap().0, TestRoute::Home);
        assert!(!cache.contains(&TestRoute::Home));
        assert!(cache.contains(&TestRoute::Setting));
        assert!(cache.contains(&TestRoute::User(2)));
    }

    #[test]
    fn test_evicted_entry_returned() {
        // C-1: 被淘汰条目从 insert 返回，供调用方调用 destroyed()
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(1));
        let evicted = cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::Lru(1));
        let (route, page, policy) = evicted.expect("Lru(1) 容量已满应返回淘汰项");
        assert_eq!(route, TestRoute::Home);
        assert_eq!(page, "home");
        assert_eq!(policy, CachePolicy::Lru(1));
    }

    #[test]
    fn test_keepalive_never_evicted() {
        // SC-2 容器层：KeepAlive 条目不参与 LRU 淘汰、不占容量
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::KeepAlive);
        cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::Lru(1));
        // Lru(1) 已满，插入新 Lru 条目淘汰 User(1)，KeepAlive 的 Home 不受影响
        let evicted = cache.insert(TestRoute::Setting, "setting".into(), CachePolicy::Lru(1));
        assert_eq!(evicted.unwrap().0, TestRoute::User(1));
        assert!(cache.contains(&TestRoute::Home), "KeepAlive 条目不得被淘汰");
        assert!(cache.contains(&TestRoute::Setting));
    }

    #[test]
    fn test_drain_returns_all_entries() {
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::KeepAlive);
        cache.insert(TestRoute::User(1), "user1".into(), CachePolicy::Lru(2));
        let drained = cache.drain();
        assert_eq!(drained.len(), 2);
        assert!(cache.is_empty());
        // 策略随条目返回
        let home = drained
            .iter()
            .find(|(r, _, _)| *r == TestRoute::Home)
            .unwrap();
        assert_eq!(home.2, CachePolicy::KeepAlive);
    }

    #[test]
    fn test_insert_existing_lru_entry_no_eviction() {
        // 覆盖已有 Lru 条目不应触发淘汰
        let mut cache: PageCache<TestRoute, String> = PageCache::new();
        cache.insert(TestRoute::Home, "home".into(), CachePolicy::Lru(1));
        let evicted = cache.insert(TestRoute::Home, "home2".into(), CachePolicy::Lru(1));
        assert!(evicted.is_none(), "覆盖已有条目不应淘汰");
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get_mut(&TestRoute::Home).unwrap(), "home2");
    }
}
