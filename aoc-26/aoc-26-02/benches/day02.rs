use aoc_26_02::solve;
use criterion::{criterion_group, criterion_main, Criterion};

fn benchmark_day02(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-26-02", |b| {
        b.iter(|| solve(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day02);
criterion_main!(benches);
