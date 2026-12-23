//! Tests d'intégration des calculs de jours ouvrés.

use feria::{Country, Date, HolidayCalendar, HolidayRule, ObservedRule};

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::new(y, m, day)
}

#[test]
fn france_2024_business_days_count() {
    let fr = Country::France.holiday_calendar();
    // 2024 est bissextile et commence un lundi : 262 jours de semaine.
    // 10 fériés tombent en semaine (le 14 juillet est un dimanche), soit
    // 252 jours ouvrés dans l'année. L'intervalle (1er janv., 31 déc.]
    // exclut le 1er janvier, qui n'était de toute façon pas ouvré.
    assert_eq!(
        fr.business_days_between(d(2024, 1, 1), d(2024, 12, 31)),
        252
    );
    // Vérification directe : 1er janvier 2024 est férié (lundi).
    assert!(!fr.is_business_day(d(2024, 1, 1)));
    // 2 janvier 2024 (mardi) est ouvré.
    assert!(fr.is_business_day(d(2024, 1, 2)));
}

#[test]
fn france_bridges_and_holidays() {
    let fr = Country::France.holiday_calendar();

    // Pont de l'Ascension 2024 : 8 mai (mercredi) férié, 9 mai (jeudi) férié,
    // 10 mai (vendredi) ouvré.
    assert!(!fr.is_business_day(d(2024, 5, 8)));
    assert!(!fr.is_business_day(d(2024, 5, 9)));
    assert!(fr.is_business_day(d(2024, 5, 10)));
    assert_eq!(fr.next_business_day(d(2024, 5, 7)), d(2024, 5, 10));
    assert_eq!(fr.previous_business_day(d(2024, 5, 10)), d(2024, 5, 7));
    assert_eq!(fr.add_business_days(d(2024, 5, 7), 1), d(2024, 5, 10));
    assert_eq!(fr.add_business_days(d(2024, 5, 7), 2), d(2024, 5, 13));
    assert_eq!(fr.add_business_days(d(2024, 5, 10), -1), d(2024, 5, 7));

    // Pentecôte 2024 : lundi 20 mai férié → suivant ouvré mardi 21.
    assert_eq!(fr.next_business_day(d(2024, 5, 17)), d(2024, 5, 21));

    // 14 juillet 2024 (dimanche) : aucun report, lundi 15 est ouvré.
    assert!(fr.is_business_day(d(2024, 7, 15)));
    assert_eq!(fr.next_business_day(d(2024, 7, 12)), d(2024, 7, 15));
}

#[test]
fn cross_year_business_days() {
    let fr = Country::France.holiday_calendar();
    // (24 déc. 2024, 2 janv. 2025] : 26, 27, 30, 31 déc. et 2 janv. = 5 jours.
    assert_eq!(fr.business_days_between(d(2024, 12, 24), d(2025, 1, 2)), 5);
    assert_eq!(fr.business_days_between(d(2025, 1, 2), d(2024, 12, 24)), -5);
    assert_eq!(fr.add_business_days(d(2024, 12, 24), 5), d(2025, 1, 2));
    assert_eq!(fr.add_business_days(d(2025, 1, 2), -5), d(2024, 12, 24));
    assert_eq!(fr.add_business_days(d(2024, 12, 24), 0), d(2024, 12, 24));
}

#[test]
fn weekend_handling() {
    let cal = HolidayCalendar::empty();
    // Samedi 6 janvier 2024 → prochain jour ouvré lundi 8.
    assert_eq!(cal.next_business_day(d(2024, 1, 6)), d(2024, 1, 8));
    assert_eq!(cal.next_business_day(d(2024, 1, 5)), d(2024, 1, 8));
    assert_eq!(cal.previous_business_day(d(2024, 1, 8)), d(2024, 1, 5));
    assert_eq!(cal.previous_business_day(d(2024, 1, 7)), d(2024, 1, 5));
    assert_eq!(cal.add_business_days(d(2024, 1, 5), 1), d(2024, 1, 8));
    assert_eq!(cal.add_business_days(d(2024, 1, 8), -1), d(2024, 1, 5));
    assert_eq!(cal.add_business_days(d(2024, 1, 5), 21), d(2024, 2, 5));
    // (1er janv., 7 janv.] = 2, 3, 4, 5 janv. (mardi à vendredi) = 4 jours.
    assert_eq!(cal.business_days_between(d(2024, 1, 1), d(2024, 1, 7)), 4);
    assert_eq!(cal.business_days_between(d(2024, 1, 1), d(2024, 1, 1)), 0);
}

#[test]
fn united_kingdom_substitutes_are_not_business_days() {
    let uk = Country::UnitedKingdom.holiday_calendar();
    // 2021 : 27 et 28 décembre sont les jours de remplacement.
    assert!(!uk.is_business_day(d(2021, 12, 27)));
    assert!(!uk.is_business_day(d(2021, 12, 28)));
    assert!(uk.is_business_day(d(2021, 12, 24)));
    assert_eq!(uk.next_business_day(d(2021, 12, 24)), d(2021, 12, 29));
    // 2022 : 1er janvier (samedi) → lundi 3 janvier férié.
    assert!(!uk.is_business_day(d(2022, 1, 3)));
    assert_eq!(uk.next_business_day(d(2021, 12, 31)), d(2022, 1, 4));
    // 2022 : Noël (dim.) → mardi 27 ; Boxing Day lundi 26.
    assert!(!uk.is_business_day(d(2022, 12, 26)));
    assert!(!uk.is_business_day(d(2022, 12, 27)));
    assert!(uk.is_business_day(d(2022, 12, 28)));
}

#[test]
fn united_states_observed_new_year() {
    let us = Country::UnitedStates.holiday_calendar();
    // 31 décembre 2021 : observé pour le 1er janvier 2022 (samedi).
    assert!(us.is_holiday(d(2021, 12, 31)));
    assert!(!us.is_business_day(d(2021, 12, 31)));
    // 1er janvier 2022 n'est pas un jour férié observé.
    assert!(!us.is_holiday(d(2022, 1, 1)));
    // 3 janvier 2022 (lundi) est ouvré.
    assert!(us.is_business_day(d(2022, 1, 3)));
}

#[test]
fn custom_company_calendar() {
    let company = Country::France
        .holiday_calendar()
        .with_rule(
            "Fermeture estivale",
            HolidayRule::Fixed { month: 8, day: 16 },
            ObservedRule::None,
        )
        .with_rule(
            "Pont de l'Ascension",
            HolidayRule::Fixed { month: 5, day: 10 },
            ObservedRule::None,
        );
    // Le pont du 10 mai 2024 transforme le vendredi en jour non ouvré.
    assert!(!company.is_business_day(d(2024, 5, 10)));
    assert_eq!(company.next_business_day(d(2024, 5, 7)), d(2024, 5, 13));
    // Fermeture du 16 août 2024 (vendredi) → lundi 19.
    assert_eq!(company.next_business_day(d(2024, 8, 15)), d(2024, 8, 19));
    // Le calendrier d'origine n'est pas modifié (valeur immuable).
    let fr = Country::France.holiday_calendar();
    assert!(fr.is_business_day(d(2024, 5, 10)));
    assert_eq!(fr.holidays(2024).len(), 11);
    assert_eq!(company.holidays(2024).len(), 13);
}

#[test]
fn property_add_and_count_are_consistent() {
    for country in Country::ALL {
        let cal = HolidayCalendar::for_country(country);
        for start in [
            d(2024, 1, 1),
            d(2024, 3, 15),
            d(2024, 7, 4),
            d(2024, 12, 20),
            d(2025, 6, 30),
        ] {
            for n in [1_i64, 2, 5, 10, 23] {
                let end = cal.add_business_days(start, n);
                assert!(end > start, "{country} {start} +{n}");
                assert!(cal.is_business_day(end), "{country} {start} +{n} = {end}");
                assert_eq!(
                    cal.business_days_between(start, end),
                    n,
                    "{country} {start} +{n} = {end}"
                );
            }
        }
    }
}

#[test]
fn holidays_between_ranges() {
    let us = Country::UnitedStates.holiday_calendar();
    let list = us.holidays_between(d(2024, 6, 1), d(2024, 7, 31));
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].date, d(2024, 6, 19));
    assert_eq!(list[1].date, d(2024, 7, 4));
    assert!(us
        .holidays_between(d(2024, 7, 31), d(2024, 6, 1))
        .is_empty());
}
