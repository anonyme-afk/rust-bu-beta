//! Tests de propriétés : aller-retour sur tous les calendriers, cohérence
//! des longueurs de mois et des conversions croisées.

use calendrica::{Calendar, CalendarDate};

/// Plage de jours juliens commune à tous les calendriers.
///
/// Le calendrier républicain commence à l'an 1 (JDN 2 375 840, 1792) et le
/// calendrier hébreu atteint l'an 9999 vers JDN 4 000 000 : la plage
/// `2 375 840..=3 999 000` est donc valide pour les dix calendriers.
fn sample_jdns() -> Vec<i64> {
    (2_375_840..=3_999_000).step_by(37).collect()
}

#[test]
fn roundtrip_all_calendars() {
    for cal in Calendar::ALL {
        for &jdn in &sample_jdns() {
            let date = cal.from_julian_day(jdn).expect("jdn dans la plage");
            let back = cal.to_julian_day(date).expect("date valide");
            assert_eq!(back, jdn, "aller-retour {cal} pour JDN {jdn} ({date})");
        }
    }
}

#[test]
fn cross_conversion_consistency() {
    let jdns = sample_jdns();
    for cal in Calendar::ALL {
        for &jdn in jdns.iter().step_by(11) {
            let from_jdn = CalendarDate::from_julian_day(cal, jdn).unwrap();
            let via_gregorian = from_jdn.to_calendar(Calendar::Gregorian).unwrap();
            assert_eq!(via_gregorian.to_julian_day().unwrap(), jdn);
            let back = via_gregorian.to_calendar(cal).unwrap();
            assert_eq!(back.date, from_jdn.date, "cohérence {cal} via grégorien");
        }
    }
}

#[test]
fn days_in_month_matches_year_length() {
    // Grégorien, julien, persan, hégirien, copte, éthiopien, républicain,
    // indien : la somme des jours des mois doit égaler la longueur de l'année.
    let calendars = [
        Calendar::Gregorian,
        Calendar::Julian,
        Calendar::Persian,
        Calendar::Islamic,
        Calendar::Coptic,
        Calendar::Ethiopic,
        Calendar::IndianNational,
        Calendar::FrenchRepublican,
        Calendar::Hebrew,
    ];
    for cal in calendars {
        for year in 1..=2500 {
            let mut sum: u32 = 0;
            let months = cal.months_in_year(year);
            for month in 1..=months {
                let len = cal
                    .days_in_month(year, month)
                    .unwrap_or_else(|| panic!("{cal} {year}-{month} devrait exister"));
                assert!(
                    (1..=31).contains(&len),
                    "{cal} {year}-{month} : {len} jours"
                );
                sum += u32::from(len);
            }
            assert_eq!(
                Some(sum),
                cal.days_in_year(year).map(u32::from),
                "{cal} année {year} : somme des mois ≠ longueur d'année"
            );
            assert_eq!(cal.days_in_month(year, months + 1), None);
        }
    }
}

#[test]
fn leap_years_follow_year_length() {
    let calendars = [
        Calendar::Gregorian,
        Calendar::Julian,
        Calendar::Persian,
        Calendar::Islamic,
        Calendar::Coptic,
        Calendar::Ethiopic,
        Calendar::IndianNational,
        Calendar::FrenchRepublican,
        Calendar::Hebrew,
    ];
    for cal in calendars {
        for year in 1..=2500 {
            let len = cal.days_in_year(year).unwrap();
            let leap = cal.is_leap_year(year);
            // Les années communes comptent 353–355 jours, les bissextiles 366
            // (sauf hégirien 355, hébreu 383–385).
            if leap && !matches!(cal, Calendar::Islamic | Calendar::Hebrew) {
                assert_eq!(len, 366, "{cal} année bissextile {year}");
            }
            if !leap && !matches!(cal, Calendar::Islamic | Calendar::Hebrew) {
                assert_eq!(len, 365, "{cal} année commune {year}");
            }
        }
    }
}

#[test]
fn weekday_consistency_with_arithmetic() {
    let mut date = CalendarDate::new(Calendar::Gregorian, 2024, 1, 1).unwrap();
    let start_weekday = date.weekday().unwrap();
    for offset in 0..400_i64 {
        let shifted = date.add_days(offset).unwrap();
        let expected = (0..offset).fold(start_weekday, |wd, _| wd.next());
        assert_eq!(shifted.weekday().unwrap(), expected, "offset {offset}");
        let back = shifted.add_days(-offset).unwrap();
        assert_eq!(back.date, date.date);
    }
    // Cohérence de la conversion vers un autre calendrier : même jour julien.
    let hebrew = date.to_calendar(Calendar::Hebrew).unwrap();
    assert_eq!(hebrew.weekday().unwrap(), start_weekday);
    date = date.add_days(1).unwrap();
    assert_eq!(date.date.year, 2024);
}
