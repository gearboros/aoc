use aoc_26_01::solve;
use criterion::{criterion_group, criterion_main, Criterion};

fn benchmark_day01(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-26-01", |b| {
        b.iter(|| solve(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day01);
criterion_main!(benches);
