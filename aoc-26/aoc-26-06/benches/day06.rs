use aoc_26_06::solve;
use criterion::{criterion_group, criterion_main, Criterion};

fn benchmark_day06(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-26-06", |b| {
        b.iter(|| solve(std::hint::black_box(input), 2026))
    });
}

criterion_group!(benches, benchmark_day06);
criterion_main!(benches);
