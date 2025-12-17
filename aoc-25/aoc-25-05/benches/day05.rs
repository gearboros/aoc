use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_05::get_fresh_ids;

fn benchmark_day05(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-05", |b| {
        b.iter(|| get_fresh_ids(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day05);
criterion_main!(benches);
