//! EventBus 发布/订阅性能基准。
//!
//! 覆盖 `publish`（0/10/100 订阅者）与 `subscribe` 的时间开销。
//! publish 测量广播开销（含 catch_unwind 隔离层），subscribe 测量注册开销。

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use iced_navigator::prelude::*;
use std::sync::Arc;

/// 基准用事件类型。
#[derive(Debug, Clone, Copy)]
struct BenchEvent;
impl AppEvent for BenchEvent {}

/// 订阅者数量配置。
const SUBSCRIBER_COUNTS: [usize; 3] = [0, 10, 100];

fn bench_publish(c: &mut Criterion) {
    for &count in &SUBSCRIBER_COUNTS {
        let name = format!("eventbus/publish_{count}_subscribers");
        c.bench_function(&name, |b| {
            let bus = Arc::new(EventBus::new());
            for _ in 0..count {
                bus.subscribe::<BenchEvent, _>(|_| {}).unwrap();
            }
            b.iter(|| {
                bus.publish(black_box(BenchEvent));
            });
        });
    }
}

fn bench_subscribe(c: &mut Criterion) {
    c.bench_function("eventbus/subscribe", |b| {
        b.iter(|| {
            let bus = Arc::new(EventBus::new());
            bus.subscribe::<BenchEvent, _>(|_| {}).unwrap();
        });
    });
}

criterion_group!(benches, bench_publish, bench_subscribe);
criterion_main!(benches);
