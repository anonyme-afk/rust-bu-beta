//! Tests de durcissement de `feria` : propriétés sur toute la plage
//! d'années, cohérence des jours ouvrés, dates extrêmes.

use feria::{easter_sunday, Country, Date, HolidayCalendar, MAX_YEAR, MIN_YEAR};

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::new(y, m, day)
}

#[test]
fn holidays_properties_over_whole_range() {
    for country in Country::ALL {
        let cal = HolidayCalendar::for_country(country);
        for year in MIN_YEAR..=MAX_YEAR {
            let holidays = cal.holidays(year);
            assert!(
                (7..=15).contains(&holidays.len()),
                "{country} {year} : {} fériés",
                holidays.len()
            );
            let mut prev_date = None;
            for h in &holidays {
                assert_eq!(
                    h.date.year, year,
                    "{country} {year} : {} hors année",
                    h.date
                );
                assert!(!h.name.is_empty(), "{country} {year} : nom vide");
                assert!(
                    h.date >= d(year, 1, 1) && h.date <= d(year, 12, 31),
                    "{country} {year} : {}",
                    h.date
                );
                if let Some(prev) = prev_date {
                    // Deux fériés peuvent légitimement tomber le même jour
                    // (ex. Ascension et Victoire 1945 le 8 mai 1603).
                    assert!(prev <= h.date, "{country} {year} : dates non triées");
                }
                prev_date = Some(h.date);
            }
        }
    }
}

#[test]
fn is_holiday_agrees_with_holidays_list() {
    for country in Country::ALL {
        let cal = HolidayCalendar::for_country(country);
        for year in 2018..=2030 {
            let holidays = cal.holidays(year);
            for h in &holidays {
                assert!(cal.is_holiday(h.date), "{country} {}", h.date);
                let found = cal.holiday_on(h.date).expect("holiday_on");
                assert_eq!(found.date, h.date);
                assert_eq!(found.name, h.name);
            }
            // Échantillon de dates non fériées.
            for (m, day) in [(1, 15), (3, 15), (6, 15), (9, 15), (11, 15)] {
                let date = d(year, m, day);
                if !holidays.iter().any(|h| h.date == date) {
                    assert!(!cal.is_holiday(date), "{country} {date}");
                }
            }
        }
    }
}

#[test]
fn business_day_invariants_2024() {
    for country in Country::ALL {
        let cal = HolidayCalendar::for_country(country);
        let mut date = d(2024, 1, 1);
        let end = d(2024, 12, 31);
        let mut count = 0;
        while date <= end {
            let expected = !date.weekday().is_weekend() && !cal.is_holiday(date);
            assert_eq!(cal.is_business_day(date), expected, "{country} {date}");
            if cal.is_business_day(date) {
                count += 1;
                let next = cal.next_business_day(date);
                assert!(next > date, "{country} {date} -> {next}");
                assert!(cal.is_business_day(next));
                let prev = cal.previous_business_day(date);
                assert!(prev < date, "{country} {date} -> {prev}");
                assert!(cal.is_business_day(prev));
                assert_eq!(cal.next_business_day(prev), date);
                assert_eq!(cal.previous_business_day(next), date);
            }
            date = date.next_day();
        }
        // Entre 248 et 256 jours ouvrés par an selon le pays.
        assert!(
            (245..=258).contains(&count),
            "{country} : {count} jours ouvrés"
        );
    }
}

#[test]
fn add_business_days_roundtrip() {
    for country in Country::ALL {
        let cal = HolidayCalendar::for_country(country);
        for start in [
            d(2024, 1, 1),
            d(2024, 3, 29),
            d(2024, 7, 4),
            d(2024, 12, 24),
            d(2025, 5, 1),
        ] {
            if !cal.is_business_day(start) {
                // L'aller-retour n'a de sens que depuis un jour ouvré.
                continue;
            }
            for n in [1_i64, 2, 5, 10, 23, 60] {
                let end = cal.add_business_days(start, n);
                assert!(end > start, "{country} {start} +{n}");
                assert!(cal.is_business_day(end), "{country} {start} +{n} = {end}");
                assert_eq!(
                    cal.business_days_between(start, end),
                    n,
                    "{country} {start} +{n} = {end}"
                );
                let back = cal.add_business_days(end, -n);
                assert_eq!(back, start, "{country} aller-retour {start} {n}");
            }
            assert_eq!(cal.add_business_days(start, 0), start);
        }
    }
}

#[test]
fn intervals_are_clamped_to_supported_range() {
    let fr = Country::France.holiday_calendar();
    let total = fr.business_days_between(d(MIN_YEAR, 1, 1), d(MAX_YEAR, 12, 31));
    assert!(total > 600_000 && total < 700_000, "total {total}");
    // Des bornes hors plage sont ramenées aux bornes supportées.
    assert_eq!(
        fr.business_days_between(d(1, 1, 1), d(999_999, 1, 1)),
        total
    );
    assert_eq!(
        fr.business_days_between(d(-500_000, 1, 1), d(MAX_YEAR, 12, 31)),
        total
    );
    assert_eq!(
        fr.business_days_between(d(999_999, 1, 1), d(1, 1, 1)),
        -total
    );
    assert_eq!(fr.business_days_between(d(1, 1, 1), d(1, 1, 2)), 0);

    let all = fr.holidays_between(d(1, 1, 1), d(999_999, 1, 1));
    let expected: usize = (MIN_YEAR..=MAX_YEAR).map(|y| fr.holidays(y).len()).sum();
    assert_eq!(all.len(), expected);
    assert!(all.windows(2).all(|w| w[0].date <= w[1].date));
}

#[test]
fn extreme_dates_never_panic() {
    for jdn in [i64::MIN, i64::MAX, 0, -1] {
        let date = Date::from_julian_day(jdn);
        let _ = date.weekday();
        let _ = date.to_julian_day();
        let _ = date.next_day();
        let _ = date.previous_day();
        let _ = date.add_days(i64::MAX);
        let _ = date.add_days(i64::MIN);
    }
    let normal = d(2024, 3, 20);
    assert_eq!(Date::from_julian_day(normal.to_julian_day()), normal);
    // La saturation borne l'annee a i32::MAX / i32::MIN sans jamais paniquer.
    assert_eq!(normal.add_days(i64::MAX).year, i32::MAX);
    assert_eq!(normal.add_days(i64::MIN).year, i32::MIN);
    assert_eq!(Date::from_julian_day(i64::MAX).year, i32::MAX);
    assert_eq!(Date::from_julian_day(i64::MIN).year, i32::MIN);
    // Date::is_valid reste correct sur des années hors plage.
    assert!(!d(9999, 1, 1).is_valid());
    assert!(!d(1, 1, 1).is_valid());
    assert!(d(2024, 2, 29).is_valid());
}

#[test]
fn easter_boundaries() {
    assert!(easter_sunday(MIN_YEAR).is_some());
    assert!(easter_sunday(MAX_YEAR).is_some());
    assert!(easter_sunday(MIN_YEAR - 1).is_none());
    assert!(easter_sunday(MAX_YEAR + 1).is_none());
    assert_eq!(easter_sunday(2026), Some(d(2026, 4, 5)));
    assert_eq!(easter_sunday(2027), Some(d(2027, 3, 28)));
}

#[test]
fn united_kingdom_2026_and_2027() {
    let uk = Country::UnitedKingdom.holiday_calendar();
    let h2026 = uk.holidays(2026);
    assert_eq!(h2026.len(), 8);
    // 2026 : Noël vendredi 25, Boxing Day samedi 26 → lundi 28 décembre.
    assert!(h2026
        .iter()
        .any(|h| h.date == d(2026, 12, 25) && h.name == "Christmas Day"));
    assert!(h2026
        .iter()
        .any(|h| h.date == d(2026, 12, 28) && h.name == "Boxing Day"));
    assert!(!h2026.iter().any(|h| h.date == d(2026, 12, 26)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 5, 4))); // Early May
    assert!(h2026.iter().any(|h| h.date == d(2026, 5, 25))); // Spring
    assert!(h2026.iter().any(|h| h.date == d(2026, 8, 31))); // Summer
                                                             // 2027 : 1er janvier vendredi ; Noël samedi 25 → lundi 27 ;
                                                             // Boxing Day dimanche 26 → mardi 28.
    let h2027 = uk.holidays(2027);
    assert!(h2027.iter().any(|h| h.date == d(2027, 1, 1)));
    assert!(h2027
        .iter()
        .any(|h| h.date == d(2027, 12, 27) && h.name == "Christmas Day"));
    assert!(h2027
        .iter()
        .any(|h| h.date == d(2027, 12, 28) && h.name == "Boxing Day"));
}

#[test]
fn united_states_2026() {
    let us = Country::UnitedStates.holiday_calendar();
    let h2026 = us.holidays(2026);
    assert_eq!(h2026.len(), 11);
    assert!(h2026.iter().any(|h| h.date == d(2026, 1, 1)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 1, 19)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 2, 16)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 5, 25)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 6, 19)));
    // 4 juillet 2026 est un samedi → observé le vendredi 3 juillet.
    assert!(h2026
        .iter()
        .any(|h| h.date == d(2026, 7, 3) && h.name == "Independence Day"));
    assert!(!h2026.iter().any(|h| h.date == d(2026, 7, 4)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 9, 7)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 10, 12)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 11, 11)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 11, 26)));
    assert!(h2026.iter().any(|h| h.date == d(2026, 12, 25)));
}

#[test]
fn custom_rules_edge_cases() {
    let cal = HolidayCalendar::empty()
        .with_rule(
            "29 février",
            feria::HolidayRule::Fixed { month: 2, day: 29 },
            feria::ObservedRule::None,
        )
        .with_rule(
            "5e lundi",
            feria::HolidayRule::NthWeekday {
                month: 2,
                weekday: feria::Weekday::Monday,
                nth: 5,
            },
            feria::ObservedRule::None,
        );
    // 2024 bissextile : 29 février existe ; le 5e lundi de février n'existe pas.
    assert_eq!(cal.holidays(2024).len(), 1);
    assert!(cal.is_holiday(d(2024, 2, 29)));
    // 2023 : aucun des deux.
    assert!(cal.holidays(2023).is_empty());
    // Règle invalide (mois 13) : simplement ignorée, jamais de panique.
    let weird =
        HolidayCalendar::empty().with_holiday("X", feria::HolidayRule::Fixed { month: 13, day: 1 });
    assert!(weird.holidays(2024).is_empty());
    // Règle Pâques hors plage : ignorée.
    let out =
        HolidayCalendar::empty().with_holiday("P", feria::HolidayRule::EasterOffset { days: 0 });
    assert!(out.holidays(4100).is_empty());
}
