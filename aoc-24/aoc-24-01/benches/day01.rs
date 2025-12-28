use criterion::{criterion_group, criterion_main, Criterion};
use aoc_24_01::distances;

fn benchmark_day01(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-24-01", |b| {
        b.iter(|| distances(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day01);
criterion_main!(benches);

