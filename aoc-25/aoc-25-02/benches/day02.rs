use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_02::find_invalid;

fn benchmark_day02(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-02", |b| {
        b.iter(|| find_invalid(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day02);
criterion_main!(benches);
