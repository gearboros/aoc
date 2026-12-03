use aoc_26_03::solve;
use criterion::{criterion_group, criterion_main, Criterion};

fn benchmark_day03(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-26-03", |b| {
        b.iter(|| solve(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day03);
criterion_main!(benches);
