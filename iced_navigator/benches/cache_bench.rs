//! PageCache 页面缓存性能基准。
//!
//! 覆盖 `insert`（KeepAlive / Lru 含淘汰）、`get_mut`、`drain` 的时间开销。
//! 每个基准在迭代内部自建被测缓存，保证测量隔离。

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use iced_navigator::prelude::*;

/// 基准用路由（作为缓存键）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum BenchRoute {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

/// 最小空页面（缓存条目负载）。
#[derive(Default)]
struct BenchPage;

fn bench_insert_keepalive(c: &mut Criterion) {
    c.bench_function("cache/insert_keepalive", |b| {
        b.iter(|| {
            let mut cache = PageCache::<BenchRoute, BenchPage>::new();
            for route in [BenchRoute::A, BenchRoute::B, BenchRoute::C] {
                cache.insert(black_box(route), BenchPage, CachePolicy::KeepAlive);
            }
        });
    });
}

fn bench_insert_lru(c: &mut Criterion) {
    c.bench_function("cache/insert_lru", |b| {
        b.iter(|| {
            let mut cache = PageCache::<BenchRoute, BenchPage>::new();
            // 容量 4，插入 8 个条目触发 4 次淘汰
            for route in [
                BenchRoute::A,
                BenchRoute::B,
                BenchRoute::C,
                BenchRoute::D,
                BenchRoute::E,
                BenchRoute::F,
                BenchRoute::G,
                BenchRoute::H,
            ] {
                cache.insert(black_box(route), BenchPage, CachePolicy::Lru(4));
            }
        });
    });
}

fn bench_get_mut(c: &mut Criterion) {
    c.bench_function("cache/get_mut", |b| {
        let mut cache = PageCache::<BenchRoute, BenchPage>::new();
        for route in [BenchRoute::A, BenchRoute::B, BenchRoute::C, BenchRoute::D] {
            cache.insert(route, BenchPage, CachePolicy::Lru(4));
        }
        b.iter(|| {
            cache.get_mut(black_box(&BenchRoute::A));
        });
    });
}

fn bench_drain(c: &mut Criterion) {
    c.bench_function("cache/drain", |b| {
        b.iter(|| {
            let mut cache = PageCache::<BenchRoute, BenchPage>::new();
            for route in [BenchRoute::A, BenchRoute::B, BenchRoute::C, BenchRoute::D] {
                cache.insert(route, BenchPage, CachePolicy::KeepAlive);
            }
            cache.drain();
        });
    });
}

criterion_group!(
    benches,
    bench_insert_keepalive,
    bench_insert_lru,
    bench_get_mut,
    bench_drain
);
criterion_main!(benches);
