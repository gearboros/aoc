use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_04::count_paper;

fn benchmark_day04(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-04", |b| {
        b.iter(|| count_paper(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day04);
criterion_main!(benches);
