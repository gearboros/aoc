use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_01::find_password;

fn benchmark_day01(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-01", |b| {
        b.iter(|| find_password(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day01);
criterion_main!(benches);

