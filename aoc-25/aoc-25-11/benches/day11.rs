use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_11::get_out;

fn benchmark_day11(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-11", |b| {
        b.iter(|| get_out(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day11);
criterion_main!(benches);
