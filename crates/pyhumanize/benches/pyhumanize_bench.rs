//! Benchmarks reproductibles (`cargo bench -p pyhumanize`).
#![allow(missing_docs)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use pyhumanize::{
    apnumber, fractional, intcomma, intword, metric, naturalsize, ordinal, precisedelta,
    scientific, Duration, MinimumUnit, SizeStyle, SuppressedUnit,
};

fn bench_numbers(c: &mut Criterion) {
    c.bench_function("intcomma_i64", |b| {
        b.iter(|| black_box(intcomma(black_box(1234567_i64))));
    });
    c.bench_function("intcomma_f64", |b| {
        b.iter(|| black_box(intcomma(black_box(1234567.891_f64))));
    });
    c.bench_function("intword_large", |b| {
        b.iter(|| black_box(intword(black_box(1.5e24_f64)).unwrap()));
    });
    c.bench_function("fractional", |b| {
        b.iter(|| black_box(fractional(black_box(3.75_f64))));
    });
    c.bench_function("scientific", |b| {
        b.iter(|| black_box(scientific(black_box(6.02e23_f64)).unwrap()));
    });
    c.bench_function("ordinal", |b| {
        b.iter(|| black_box(ordinal(black_box(113.0_f64))));
    });
    c.bench_function("apnumber", |b| {
        b.iter(|| black_box(apnumber(black_box(7_i64))));
    });
    c.bench_function("metric", |b| {
        b.iter(|| black_box(metric(black_box(0.0001_f64))));
    });
}

fn bench_filesize(c: &mut Criterion) {
    c.bench_function("naturalsize_decimal", |b| {
        b.iter(|| {
            black_box(naturalsize(
                black_box(3000000.0),
                SizeStyle::Decimal,
                "%.1f",
            ))
        });
    });
    c.bench_function("naturalsize_binary", |b| {
        b.iter(|| black_box(naturalsize(black_box(3e9), SizeStyle::Binary, "%.1f")));
    });
    c.bench_function("naturalsize_gnu", |b| {
        b.iter(|| black_box(naturalsize(black_box(3000.0), SizeStyle::Gnu, "%.1f")));
    });
}

fn bench_time(c: &mut Criterion) {
    c.bench_function("precisedelta_mixed", |b| {
        let d = Duration::new(2, 3, 30, 15, 500);
        b.iter(|| {
            black_box(precisedelta(
                black_box(d),
                MinimumUnit::Seconds,
                &[SuppressedUnit::Weeks],
                "%0.2f",
            ))
        });
    });
    c.bench_function("precisedelta_micro", |b| {
        let d = Duration::new(0, 0, 0, 0, 123_456);
        b.iter(|| {
            black_box(precisedelta(
                black_box(d),
                MinimumUnit::Microseconds,
                &[],
                "%0.2f",
            ))
        });
    });
}

criterion_group!(benches, bench_numbers, bench_filesize, bench_time);
criterion_main!(benches);
