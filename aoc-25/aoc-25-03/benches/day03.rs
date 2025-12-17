use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_03::calculate_voltage;

fn benchmark_day03(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-03", |b| {
        b.iter(|| calculate_voltage(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day03);
criterion_main!(benches);
