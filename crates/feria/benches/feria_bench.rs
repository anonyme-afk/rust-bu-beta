//! Benchmarks reproductibles (`cargo bench -p feria`).
#![allow(missing_docs)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use feria::{Country, Date, HolidayCalendar, HolidayRule, ObservedRule};

fn bench_holidays_year(c: &mut Criterion) {
    let mut group = c.benchmark_group("holidays_year");
    for country in Country::ALL {
        let cal = HolidayCalendar::for_country(country);
        group.bench_function(country.name(), |b| {
            b.iter(|| black_box(cal.holidays(black_box(2024))));
        });
    }
    group.finish();
}

fn bench_is_business_day(c: &mut Criterion) {
    let fr = HolidayCalendar::for_country(Country::France);
    let us = HolidayCalendar::for_country(Country::UnitedStates);
    let date = Date::new(2024, 7, 15);
    c.bench_function("is_business_day/france", |b| {
        b.iter(|| black_box(fr.is_business_day(black_box(date))));
    });
    c.bench_function("is_business_day/united_states", |b| {
        b.iter(|| black_box(us.is_business_day(black_box(date))));
    });
}

fn bench_business_arithmetic(c: &mut Criterion) {
    let fr = HolidayCalendar::for_country(Country::France);
    let start = Date::new(2024, 1, 1);
    c.bench_function("add_business_days_20/france", |b| {
        b.iter(|| black_box(fr.add_business_days(black_box(start), 20)));
    });
    c.bench_function("business_days_between_365/france", |b| {
        b.iter(|| {
            black_box(
                fr.business_days_between(black_box(start), black_box(Date::new(2024, 12, 31))),
            )
        });
    });
    let custom = HolidayCalendar::for_country(Country::France).with_rule(
        "Pont",
        HolidayRule::Fixed { month: 8, day: 16 },
        ObservedRule::None,
    );
    c.bench_function("custom_rule_holidays_year", |b| {
        b.iter(|| black_box(custom.holidays(black_box(2024))));
    });
}

criterion_group!(
    benches,
    bench_holidays_year,
    bench_is_business_day,
    bench_business_arithmetic
);
criterion_main!(benches);
