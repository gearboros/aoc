use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_08::doing_circuitry;

fn benchmark_day08(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-08", |b| {
        b.iter(|| doing_circuitry(std::hint::black_box(input), 1000))
    });
}

criterion_group!(benches, benchmark_day08);
criterion_main!(benches);
