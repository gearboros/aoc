use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_12::count_fitting_regions;

fn benchmark_day12(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-12", |b| {
        b.iter(|| count_fitting_regions(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day12);
criterion_main!(benches);
