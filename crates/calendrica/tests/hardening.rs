//! Tests de durcissement : cas limites, débordements, bornes de calendriers,
//! tests de propriétés et vecteurs différentiels générés par Python.

use calendrica::calendars::{
    coptic, ethiopic, french_republican, gregorian, hebrew, indian, islamic, iso_week, julian,
    persian,
};
use calendrica::julian_day::{gregorian_to_julian_day, julian_day_to_gregorian};
use calendrica::{Calendar, CalendarDate, CalendarError, Date};

/// 40 dates tirées aléatoirement (graine 20261223) : date grégorienne,
/// JDN et (année ISO, semaine, jour) calculés par Python `datetime`.
type Vector = ((i32, u8, u8), i64, (i32, u8, u8));
const PYTHON_VECTORS: [Vector; 40] = [
    ((2041, 9, 17), 2466780, (2041, 38, 2)),
    ((2040, 2, 18), 2466203, (2040, 7, 6)),
    ((2074, 2, 4), 2478608, (2074, 5, 7)),
    ((1760, 3, 18), 2363964, (1760, 12, 2)),
    ((2033, 5, 17), 2463735, (2033, 20, 2)),
    ((1714, 12, 11), 2347430, (1714, 50, 2)),
    ((1723, 11, 10), 2350686, (1723, 45, 3)),
    ((1960, 1, 3), 2436937, (1959, 53, 7)),
    ((2132, 8, 31), 2500000, (2132, 35, 7)),
    ((2175, 9, 28), 2515733, (2175, 39, 4)),
    ((1963, 9, 2), 2438275, (1963, 36, 1)),
    ((2024, 5, 11), 2460442, (2024, 19, 6)),
    ((2084, 2, 23), 2482279, (2084, 8, 3)),
    ((2075, 3, 9), 2479006, (2075, 10, 6)),
    ((2049, 7, 10), 2469633, (2049, 27, 6)),
    ((2191, 9, 1), 2521550, (2191, 35, 4)),
    ((1749, 11, 24), 2360197, (1749, 48, 1)),
    ((2146, 8, 3), 2505085, (2146, 31, 3)),
    ((2020, 8, 1), 2459063, (2020, 31, 6)),
    ((1715, 8, 7), 2347669, (1715, 32, 3)),
    ((1994, 6, 21), 2449525, (1994, 25, 2)),
    ((1915, 5, 24), 2420642, (1915, 21, 1)),
    ((2020, 5, 4), 2458974, (2020, 19, 1)),
    ((2077, 1, 1), 2479670, (2076, 53, 5)),
    ((2153, 10, 31), 2507731, (2153, 44, 3)),
    ((2075, 5, 3), 2479061, (2075, 18, 5)),
    ((2146, 9, 25), 2505138, (2146, 38, 7)),
    ((1993, 2, 19), 2449038, (1993, 7, 5)),
    ((2010, 3, 22), 2455278, (2010, 12, 1)),
    ((1925, 7, 16), 2424348, (1925, 29, 4)),
    ((2107, 9, 8), 2490876, (2107, 36, 4)),
    ((1898, 7, 13), 2414484, (1898, 28, 3)),
    ((1787, 5, 9), 2373877, (1787, 19, 3)),
    ((2013, 8, 21), 2456526, (2013, 34, 3)),
    ((1784, 7, 11), 2372845, (1784, 28, 7)),
    ((1983, 1, 22), 2445357, (1983, 3, 6)),
    ((1829, 7, 28), 2389297, (1829, 31, 2)),
    ((1819, 1, 15), 2385450, (1819, 2, 5)),
    ((1778, 12, 3), 2370798, (1778, 49, 4)),
    ((2054, 1, 24), 2471292, (2054, 4, 6)),
];

#[test]
fn differential_vectors_from_python() {
    for ((y, m, d), jdn, iso) in PYTHON_VECTORS {
        assert_eq!(
            gregorian_to_julian_day(y, u32::from(m), u32::from(d)),
            jdn,
            "{y}-{m}-{d}"
        );
        assert_eq!(
            julian_day_to_gregorian(jdn),
            (y, u32::from(m), u32::from(d))
        );
        let g = CalendarDate::new(Calendar::Gregorian, y, m, d).unwrap();
        let w = g.to_calendar(Calendar::IsoWeek).unwrap();
        assert_eq!(
            (w.date.year, w.date.month, w.date.day),
            iso,
            "ISO {y}-{m}-{d}"
        );
        assert_eq!(
            w.to_calendar(Calendar::Gregorian).unwrap().date,
            Date::new(y, m, d)
        );
    }
}

#[test]
fn extreme_julian_days_never_panic() {
    for cal in Calendar::ALL {
        for jdn in [i64::MIN, -6_000_000, -2_000_001, 6_100_001, i64::MAX] {
            let err = cal.from_julian_day(jdn).unwrap_err();
            assert!(
                matches!(err, CalendarError::JulianDayOutOfRange { .. }),
                "{cal} {jdn}"
            );
        }
        // JDN 0 (24 novembre 4713 av. J.-C. julien) est dans la plage des
        // calendriers proleptiques gregorien et julien uniquement.
        let zero = cal.from_julian_day(0);
        match cal {
            Calendar::Gregorian | Calendar::Julian => assert!(zero.is_ok(), "{cal}"),
            _ => assert!(
                matches!(zero, Err(CalendarError::JulianDayOutOfRange { .. })),
                "{cal}"
            ),
        }
    }
    // Les fonctions bas niveau ne paniquent pas non plus.
    for jdn in [i64::MIN, i64::MAX] {
        let _ = julian_day_to_gregorian(jdn);
        let _ = julian::from_julian_day(jdn);
        let _ = hebrew::from_julian_day(jdn);
        let _ = islamic::from_julian_day(jdn);
        let _ = persian::from_julian_day(jdn);
        let _ = coptic::from_julian_day(jdn);
        let _ = ethiopic::from_julian_day(jdn);
        let _ = indian::from_julian_day(jdn);
        let _ = french_republican::from_julian_day(jdn);
        let _ = iso_week::from_julian_day(jdn);
    }
}

#[test]
fn calendar_year_boundaries() {
    for cal in Calendar::ALL {
        let (min, max) = cal.year_range();
        let first = Date::new(min, 1, 1);
        let jdn = cal.to_julian_day(first).unwrap();
        assert_eq!(cal.from_julian_day(jdn).unwrap(), first, "{cal} min");
        // Derniere date de l'annee `max` (les mois hebreux ne sont pas
        // numerotes dans l'ordre chronologique).
        let months = cal.months_in_year(max);
        let mut last = first;
        let mut jdn_last = jdn;
        for month in 1..=months {
            let day = cal.days_in_month(max, month).unwrap();
            let candidate = Date::new(max, month, day);
            let candidate_jdn = cal.to_julian_day(candidate).unwrap();
            if candidate_jdn > jdn_last {
                jdn_last = candidate_jdn;
                last = candidate;
            }
        }
        assert_eq!(cal.from_julian_day(jdn_last).unwrap(), last, "{cal} max");
        assert!(matches!(
            cal.to_julian_day(Date::new(max + 1, 1, 1)),
            Err(CalendarError::YearOutOfRange { .. })
        ));
        if min > i32::MIN + 1 {
            assert!(matches!(
                cal.to_julian_day(Date::new(min - 1, 1, 1)),
                Err(CalendarError::YearOutOfRange { .. })
            ));
        }
        if let Some(after) = jdn_last.checked_add(1) {
            assert!(
                matches!(
                    cal.from_julian_day(after),
                    Err(CalendarError::JulianDayOutOfRange { .. })
                ),
                "{cal} apres max"
            );
        }
    }
}

#[test]
fn add_days_at_boundaries() {
    let max_date = CalendarDate::new(Calendar::Gregorian, 9999, 12, 31).unwrap();
    assert!(matches!(
        max_date.add_days(1),
        Err(CalendarError::JulianDayOutOfRange { .. })
    ));
    assert!(matches!(
        max_date.add_days(i64::MAX),
        Err(CalendarError::Overflow { .. })
    ));
    assert!(matches!(
        max_date.add_days(i64::MIN),
        Err(CalendarError::JulianDayOutOfRange { .. })
    ));
    let min_date = CalendarDate::new(Calendar::Gregorian, -9999, 1, 1).unwrap();
    assert!(matches!(
        min_date.add_days(-1),
        Err(CalendarError::JulianDayOutOfRange { .. })
    ));
    let back = max_date.add_days(-365).unwrap();
    assert_eq!(back.add_days(365).unwrap().date, max_date.date);
}

#[test]
fn full_enumeration_small_ranges_roundtrip() {
    for cal in Calendar::ALL {
        for year in [1_i32, 2, 3, 100, 2023, 2024, 2025, 2026] {
            if !cal.is_supported_year(year) {
                continue;
            }
            let months = cal.months_in_year(year);
            for month in 1..=months {
                let days = cal.days_in_month(year, month).unwrap();
                for day in 1..=days {
                    let date = Date::new(year, month, day);
                    let jdn = cal.to_julian_day(date).unwrap();
                    assert_eq!(cal.from_julian_day(jdn).unwrap(), date, "{cal} {date}");
                    if let Ok(next) = cal.from_julian_day(jdn + 1) {
                        assert_eq!(
                            cal.to_julian_day(next).unwrap(),
                            jdn + 1,
                            "{cal} successeur de {date}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn monotonicity_over_three_centuries() {
    for cal in [
        Calendar::Gregorian,
        Calendar::Julian,
        Calendar::Islamic,
        Calendar::Persian,
        Calendar::Coptic,
        Calendar::Ethiopic,
        Calendar::IndianNational,
        Calendar::FrenchRepublican,
    ] {
        let mut prev = i64::MIN;
        for year in 1800..=2100 {
            if !cal.is_supported_year(year) {
                continue;
            }
            let months = cal.months_in_year(year);
            for month in 1..=months {
                let days = cal.days_in_month(year, month).unwrap();
                for day in [1, days] {
                    let jdn = cal.to_julian_day(Date::new(year, month, day)).unwrap();
                    assert!(jdn > prev, "{cal} {year}-{month}-{day} non monotone");
                    prev = jdn;
                }
            }
        }
    }
}

#[test]
fn hebrew_monotonicity_by_julian_day() {
    // Les mois hebreux commencent a Tishri (7) : on verifie la monotonicite
    // par JDN sur une enumeration complete des annees 5780..=5800.
    let mut prev = i64::MIN;
    for year in 5780..=5800 {
        let months = hebrew::months_in_year(year);
        let mut dates = Vec::new();
        for month in 1..=months {
            let days = hebrew::days_in_month(year, month).unwrap();
            for day in 1..=days {
                dates.push((
                    hebrew::to_julian_day(year, month, day),
                    Date::new(year, month, day),
                ));
            }
        }
        dates.sort();
        for (jdn, date) in dates {
            assert!(jdn > prev, "hebreu {date}");
            prev = jdn;
            assert_eq!(
                hebrew::from_julian_day(jdn),
                (date.year, date.month, date.day)
            );
        }
    }
}

#[test]
fn leap_year_cycles() {
    for cycle in 0..50 {
        let count = (1..=19)
            .filter(|k| hebrew::is_leap_year(cycle * 19 + k))
            .count();
        assert_eq!(count, 7, "cycle hebraique {cycle}");
    }
    for cycle in 0..50 {
        let count = (1..=30)
            .filter(|k| islamic::is_leap_year(cycle * 30 + k))
            .count();
        assert_eq!(count, 11, "cycle hegirien {cycle}");
    }
    for year in 1..=400 {
        assert_eq!(coptic::is_leap_year(year), year % 4 == 3);
        assert_eq!(ethiopic::is_leap_year(year), year % 4 == 3);
    }
    assert_eq!(
        (1..=400).filter(|&y| gregorian::is_leap_year(y)).count(),
        97
    );
    assert_eq!((1..=400).filter(|&y| julian::is_leap_year(y)).count(), 100);
    let leap = (1..=100)
        .filter(|&y| french_republican::is_leap_year(y))
        .count();
    assert!(
        (24..=25).contains(&leap),
        "bissextiles republicaines : {leap}"
    );
}

#[test]
fn hebrew_year_lengths_and_month_sequences() {
    for year in 1..=9999 {
        let len = hebrew::days_in_year(year);
        assert!(
            matches!(len, 353 | 354 | 355 | 383 | 384 | 385),
            "annee {year} : longueur {len}"
        );
        let leap = hebrew::is_leap_year(year);
        assert_eq!(hebrew::months_in_year(year), if leap { 13 } else { 12 });
        assert_eq!(
            len > 380,
            leap,
            "annee {year} : longueur {len} vs leap {leap}"
        );
        assert_eq!(hebrew::days_in_month(year, 7), Some(30));
        assert_eq!(hebrew::days_in_month(year, 1), Some(30));
    }
}

#[test]
fn persian_nowruz_stays_in_march() {
    for year in 1..=3000 {
        let jdn = persian::to_julian_day(year, 1, 1);
        let (gy, gm, gd) = julian_day_to_gregorian(jdn);
        assert_eq!(gm, 3, "Nowruz {year} : {gy}-{gm}-{gd}");
        assert!((19..=22).contains(&gd), "Nowruz {year} : {gy}-{gm}-{gd}");
        assert_eq!(persian::from_julian_day(jdn), (year, 1, 1));
    }
}

#[test]
fn iso_week_53_only_in_long_years() {
    for year in 1..=9999 {
        let weeks = iso_week::weeks_in_year(year);
        assert!(weeks == 52 || weeks == 53);
        assert_eq!(
            iso_week::days_in_month(year, 53).is_some(),
            weeks == 53,
            "{year}"
        );
        if weeks == 53 {
            let d = CalendarDate::new(Calendar::IsoWeek, year, 53, 7).unwrap();
            let g = d.to_calendar(Calendar::Gregorian).unwrap();
            assert!(g.date.year == year || g.date.year == year + 1);
        }
    }
    for y in [2004, 2009, 2015, 2020, 2026] {
        assert!(iso_week::has_53_weeks(y), "{y}");
    }
    for y in [2021, 2022, 2023, 2024, 2025] {
        assert!(!iso_week::has_53_weeks(y), "{y}");
    }
    assert!(Calendar::IsoWeek.days_in_month(2021, 53).is_none());
    assert!(Calendar::IsoWeek.days_in_month(2020, 53).is_some());
    assert!(CalendarDate::new(Calendar::IsoWeek, 2021, 53, 1).is_err());
}

#[test]
fn parsing_edge_cases() {
    assert_eq!(Date::parse_iso("0000-01-01"), Some(Date::new(0, 1, 1)));
    assert_eq!(
        Date::parse_iso("-9999-12-31"),
        Some(Date::new(-9999, 12, 31))
    );
    assert_eq!(Date::parse_iso("2024-02-29"), Some(Date::new(2024, 2, 29)));
    assert_eq!(Date::parse_iso("2023-02-29"), None);
    assert_eq!(Date::parse_iso("2024-00-10"), None);
    assert_eq!(Date::parse_iso("2024-01-00"), None);
    assert_eq!(Date::parse_iso("+2024-01-01"), None);
    assert_eq!(Date::parse_iso("2024-01-01 "), None);
    assert_eq!(Date::parse_iso(" 2024-01-01"), None);
    assert_eq!(Date::parse_iso("2024\u{2013}01\u{2013}01"), None); // tirets typographiques
    assert_eq!(Date::parse_iso("\u{e9}024-01-01"), None);
    assert_eq!(Date::parse_iso("-"), None);
    assert_eq!(Date::parse_iso("----"), None);
    assert_eq!(Date::new(-1, 12, 31).to_string(), "-0001-12-31");
}

#[test]
fn invalid_inputs_are_rejected() {
    for cal in Calendar::ALL {
        assert!(matches!(
            cal.to_julian_day(Date::new(2024, 0, 1)),
            Err(CalendarError::InvalidMonth { .. })
        ));
        assert!(matches!(
            cal.to_julian_day(Date::new(2024, 1, 0)),
            Err(CalendarError::InvalidDate { .. })
        ));
        assert!(matches!(
            cal.to_julian_day(Date::new(2024, 255, 255)),
            Err(CalendarError::InvalidMonth { .. })
        ));
        let months = cal.months_in_year(2024);
        assert!(matches!(
            cal.to_julian_day(Date::new(2024, months + 1, 1)),
            Err(CalendarError::InvalidMonth { .. })
        ));
        let last = cal.days_in_month(2024, 1).unwrap();
        if last < 31 {
            assert!(matches!(
                cal.to_julian_day(Date::new(2024, 1, last + 1)),
                Err(CalendarError::InvalidDate { .. })
            ));
        }
    }
    assert!(matches!(
        CalendarDate::new(Calendar::Gregorian, 2024, 2, 30),
        Err(CalendarError::InvalidDate { .. })
    ));
    assert!(matches!(
        CalendarDate::new(Calendar::Hebrew, 5785, 13, 1),
        Err(CalendarError::InvalidMonth { .. })
    ));
}
