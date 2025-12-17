use criterion::{criterion_group, criterion_main, Criterion};
use aoc_25_10::press_the_button;

fn benchmark_day10(c: &mut Criterion) {
    let input = include_str!("../src/input");

    c.bench_function("aoc-25-10", |b| {
        b.iter(|| press_the_button(std::hint::black_box(input)))
    });
}

criterion_group!(benches, benchmark_day10);
criterion_main!(benches);
