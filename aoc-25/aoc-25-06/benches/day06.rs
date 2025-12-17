use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_06::do_the_math;

fn benchmark_day06(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-06", |b| {
        b.iter(|| do_the_math(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day06);
criterion_main!(benches);
