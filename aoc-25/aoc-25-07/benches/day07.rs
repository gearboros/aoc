use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_07::cross_the_beams;

fn benchmark_day07(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-07", |b| {
        b.iter(|| cross_the_beams(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day07);
criterion_main!(benches);
