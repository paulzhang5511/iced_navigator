//! Navigator 导航操作性能基准。
//!
//! 覆盖 `push` / `back` / `replace` / `reset` 四类核心导航操作的时间开销。
//! 每个基准在迭代内部自建被测 Navigator，保证测量隔离（不含构建开销）。

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use iced::{Element, Task};
use iced_navigator::prelude::*;
use iced_navigator_macros::Route;

/// 基准用路由（4 变体，与真实应用规模相符）。
#[derive(Route, Debug, Clone, PartialEq, Eq, Hash)]
enum BenchRoute {
    Home,
    User,
    Setting,
    Dashboard,
}

/// 最小空页面实现（无状态、无副作用，专注测量导航框架开销）。
#[derive(Default)]
struct BenchPage;

impl Page for BenchPage {
    type Message = ();

    fn update(&mut self, _: ()) -> Task<()> {
        Task::none()
    }

    fn view(&self) -> Element<'_, ()> {
        iced::widget::text("").into()
    }
}

/// 构建一个以 Home 为 root 的导航器。
fn make_navigator() -> Navigator<BenchRoute, BenchPage> {
    NavigatorBuilder::new()
        .route(BenchRoute::Home, || BenchPage)
        .route(BenchRoute::User, || BenchPage)
        .route(BenchRoute::Setting, || BenchPage)
        .route(BenchRoute::Dashboard, || BenchPage)
        .root(BenchRoute::Home)
        .try_build()
        .unwrap()
}

fn bench_push(c: &mut Criterion) {
    c.bench_function("navigator/push", |b| {
        b.iter(|| {
            let mut nav = make_navigator();
            nav.push(black_box(BenchRoute::User), CachePolicy::Destroy)
                .unwrap();
        });
    });
}

fn bench_back(c: &mut Criterion) {
    c.bench_function("navigator/back", |b| {
        b.iter(|| {
            let mut nav = make_navigator();
            nav.push(BenchRoute::User, CachePolicy::Destroy).unwrap();
            nav.back();
        });
    });
}

fn bench_replace(c: &mut Criterion) {
    c.bench_function("navigator/replace", |b| {
        b.iter(|| {
            let mut nav = make_navigator();
            nav.replace(black_box(BenchRoute::User), CachePolicy::Destroy)
                .unwrap();
        });
    });
}

fn bench_reset(c: &mut Criterion) {
    c.bench_function("navigator/reset", |b| {
        b.iter(|| {
            let mut nav = make_navigator();
            nav.reset(black_box(BenchRoute::Home)).unwrap();
        });
    });
}

criterion_group!(benches, bench_push, bench_back, bench_replace, bench_reset);
criterion_main!(benches);
