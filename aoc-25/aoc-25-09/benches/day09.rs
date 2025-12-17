use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_09::dont_be_a_square;

fn benchmark_day09(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-09", |b| {
        b.iter(|| dont_be_a_square(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day09);
criterion_main!(benches);
