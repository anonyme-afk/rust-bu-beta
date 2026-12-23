//! Benchmarks reproductibles (`cargo bench -p calendrica`).
#![allow(missing_docs)]

use calendrica::{Calendar, CalendarDate};
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_conversions(c: &mut Criterion) {
    let mut group = c.benchmark_group("to_julian_day");
    for cal in Calendar::ALL {
        let date = cal.from_julian_day(2_460_390).unwrap();
        group.bench_function(cal.name(), |b| {
            b.iter(|| black_box(cal.to_julian_day(black_box(date)).unwrap()));
        });
    }
    group.finish();
}

fn bench_from_julian_day(c: &mut Criterion) {
    let mut group = c.benchmark_group("from_julian_day");
    for cal in Calendar::ALL {
        group.bench_function(cal.name(), |b| {
            b.iter(|| black_box(cal.from_julian_day(black_box(2_460_390)).unwrap()));
        });
    }
    group.finish();
}

fn bench_cross_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("cross_conversion");
    let pairs = [
        (Calendar::Gregorian, Calendar::Islamic),
        (Calendar::Gregorian, Calendar::Hebrew),
        (Calendar::Gregorian, Calendar::Persian),
        (Calendar::Gregorian, Calendar::FrenchRepublican),
    ];
    for (from, to) in pairs {
        let date = CalendarDate::from_julian_day(from, 2_460_390).unwrap();
        group.bench_function(format!("{}_to_{}", from.name(), to.name()), |b| {
            b.iter(|| black_box(black_box(&date).to_calendar(to).unwrap()));
        });
    }
    group.finish();
}

fn bench_arithmetic(c: &mut Criterion) {
    let date = CalendarDate::new(Calendar::Gregorian, 2024, 3, 20).unwrap();
    c.bench_function("add_days_gregorian", |b| {
        b.iter(|| black_box(black_box(&date).add_days(365).unwrap()));
    });
    c.bench_function("weekday_gregorian", |b| {
        b.iter(|| black_box(black_box(&date).weekday().unwrap()));
    });
}

criterion_group!(
    benches,
    bench_conversions,
    bench_from_julian_day,
    bench_cross_conversion,
    bench_arithmetic
);
criterion_main!(benches);
