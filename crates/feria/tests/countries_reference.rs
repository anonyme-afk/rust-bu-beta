//! Vecteurs de référence : listes officielles des jours fériés 2024 et 2025
//! pour les sept pays, et cas de report (États-Unis, Royaume-Uni).

use feria::{france_alsace_moselle, Country, Date, HolidayCalendar};

fn check(year: i32, calendar: &HolidayCalendar, expected: &[(i32, u8, u8, &str)]) {
    let holidays = calendar.holidays(year);
    let actual: Vec<(i32, u8, u8, String)> = holidays
        .iter()
        .map(|h| (h.date.year, h.date.month, h.date.day, h.name.to_string()))
        .collect();
    let expected: Vec<(i32, u8, u8, String)> = expected
        .iter()
        .map(|&(y, m, d, n)| (y, m, d, n.to_string()))
        .collect();
    assert_eq!(
        actual,
        expected,
        "fériés {year} pour {:?}",
        calendar.country()
    );
}

#[test]
fn france_2024_2025() {
    let fr = Country::France.holiday_calendar();
    check(
        2024,
        &fr,
        &[
            (2024, 1, 1, "Jour de l'an"),
            (2024, 4, 1, "Lundi de Pâques"),
            (2024, 5, 1, "Fête du Travail"),
            (2024, 5, 8, "Victoire 1945"),
            (2024, 5, 9, "Ascension"),
            (2024, 5, 20, "Lundi de Pentecôte"),
            (2024, 7, 14, "Fête nationale"),
            (2024, 8, 15, "Assomption"),
            (2024, 11, 1, "Toussaint"),
            (2024, 11, 11, "Armistice 1918"),
            (2024, 12, 25, "Noël"),
        ],
    );
    check(
        2025,
        &fr,
        &[
            (2025, 1, 1, "Jour de l'an"),
            (2025, 4, 21, "Lundi de Pâques"),
            (2025, 5, 1, "Fête du Travail"),
            (2025, 5, 8, "Victoire 1945"),
            (2025, 5, 29, "Ascension"),
            (2025, 6, 9, "Lundi de Pentecôte"),
            (2025, 7, 14, "Fête nationale"),
            (2025, 8, 15, "Assomption"),
            (2025, 11, 1, "Toussaint"),
            (2025, 11, 11, "Armistice 1918"),
            (2025, 12, 25, "Noël"),
        ],
    );
}

#[test]
fn france_alsace_moselle_2024() {
    let cal = france_alsace_moselle();
    let holidays = cal.holidays(2024);
    assert_eq!(holidays.len(), 13);
    assert!(holidays
        .iter()
        .any(|h| h.date == Date::new(2024, 3, 29) && h.name == "Vendredi saint"));
    assert!(holidays
        .iter()
        .any(|h| h.date == Date::new(2024, 12, 26) && h.name == "Saint-Étienne"));
}

#[test]
fn germany_2024_2025() {
    let de = Country::Germany.holiday_calendar();
    check(
        2024,
        &de,
        &[
            (2024, 1, 1, "Neujahr"),
            (2024, 3, 29, "Karfreitag"),
            (2024, 4, 1, "Ostermontag"),
            (2024, 5, 1, "Tag der Arbeit"),
            (2024, 5, 9, "Christi Himmelfahrt"),
            (2024, 5, 20, "Pfingstmontag"),
            (2024, 10, 3, "Tag der Deutschen Einheit"),
            (2024, 12, 25, "1. Weihnachtstag"),
            (2024, 12, 26, "2. Weihnachtstag"),
        ],
    );
    check(
        2025,
        &de,
        &[
            (2025, 1, 1, "Neujahr"),
            (2025, 4, 18, "Karfreitag"),
            (2025, 4, 21, "Ostermontag"),
            (2025, 5, 1, "Tag der Arbeit"),
            (2025, 5, 29, "Christi Himmelfahrt"),
            (2025, 6, 9, "Pfingstmontag"),
            (2025, 10, 3, "Tag der Deutschen Einheit"),
            (2025, 12, 25, "1. Weihnachtstag"),
            (2025, 12, 26, "2. Weihnachtstag"),
        ],
    );
}

#[test]
fn united_states_2024_2025() {
    let us = Country::UnitedStates.holiday_calendar();
    check(
        2024,
        &us,
        &[
            (2024, 1, 1, "New Year's Day"),
            (2024, 1, 15, "Martin Luther King Jr. Day"),
            (2024, 2, 19, "Washington's Birthday"),
            (2024, 5, 27, "Memorial Day"),
            (2024, 6, 19, "Juneteenth National Independence Day"),
            (2024, 7, 4, "Independence Day"),
            (2024, 9, 2, "Labor Day"),
            (2024, 10, 14, "Columbus Day"),
            (2024, 11, 11, "Veterans Day"),
            (2024, 11, 28, "Thanksgiving Day"),
            (2024, 12, 25, "Christmas Day"),
        ],
    );
    check(
        2025,
        &us,
        &[
            (2025, 1, 1, "New Year's Day"),
            (2025, 1, 20, "Martin Luther King Jr. Day"),
            (2025, 2, 17, "Washington's Birthday"),
            (2025, 5, 26, "Memorial Day"),
            (2025, 6, 19, "Juneteenth National Independence Day"),
            (2025, 7, 4, "Independence Day"),
            (2025, 9, 1, "Labor Day"),
            (2025, 10, 13, "Columbus Day"),
            (2025, 11, 11, "Veterans Day"),
            (2025, 11, 27, "Thanksgiving Day"),
            (2025, 12, 25, "Christmas Day"),
        ],
    );
}

#[test]
fn united_states_observed_rules() {
    let us = Country::UnitedStates.holiday_calendar();

    // 2021 : 4 juillet (dimanche) → lundi 5 ; 25 décembre (samedi) → vendredi 24 ;
    // 19 juin (samedi) → vendredi 18 ; 1er janvier 2022 (samedi) → vendredi 31 décembre 2021.
    let h2021 = us.holidays(2021);
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 6, 18) && h.name.starts_with("Juneteenth")));
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 7, 5) && h.name == "Independence Day"));
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 12, 24) && h.name == "Christmas Day"));
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 12, 31) && h.name == "New Year's Day"));
    assert_eq!(h2021.len(), 12);
    assert!(!h2021.iter().any(|h| h.date == Date::new(2021, 7, 4)));
    assert!(!h2021.iter().any(|h| h.date == Date::new(2021, 12, 25)));

    // 2022 : le 1er janvier (samedi) est reporté au 31 décembre 2021 → absent de 2022.
    let h2022 = us.holidays(2022);
    assert_eq!(h2022.len(), 10);
    assert!(!h2022.iter().any(|h| h.date == Date::new(2022, 1, 1)));
    // 25 décembre 2022 (dimanche) → lundi 26.
    assert!(h2022
        .iter()
        .any(|h| h.date == Date::new(2022, 12, 26) && h.name == "Christmas Day"));
    // 19 juin 2022 (dimanche) → lundi 20.
    assert!(h2022
        .iter()
        .any(|h| h.date == Date::new(2022, 6, 20) && h.name.starts_with("Juneteenth")));

    // 2023 : 1er janvier (dimanche) → lundi 2 janvier.
    let h2023 = us.holidays(2023);
    assert!(h2023
        .iter()
        .any(|h| h.date == Date::new(2023, 1, 2) && h.name == "New Year's Day"));
    // 11 novembre 2023 (samedi) → vendredi 10.
    assert!(h2023
        .iter()
        .any(|h| h.date == Date::new(2023, 11, 10) && h.name == "Veterans Day"));
    assert_eq!(h2023.len(), 11);
}

#[test]
fn united_kingdom_2024_2025() {
    let uk = Country::UnitedKingdom.holiday_calendar();
    check(
        2024,
        &uk,
        &[
            (2024, 1, 1, "New Year's Day"),
            (2024, 3, 29, "Good Friday"),
            (2024, 4, 1, "Easter Monday"),
            (2024, 5, 6, "Early May Bank Holiday"),
            (2024, 5, 27, "Spring Bank Holiday"),
            (2024, 8, 26, "Summer Bank Holiday"),
            (2024, 12, 25, "Christmas Day"),
            (2024, 12, 26, "Boxing Day"),
        ],
    );
    check(
        2025,
        &uk,
        &[
            (2025, 1, 1, "New Year's Day"),
            (2025, 4, 18, "Good Friday"),
            (2025, 4, 21, "Easter Monday"),
            (2025, 5, 5, "Early May Bank Holiday"),
            (2025, 5, 26, "Spring Bank Holiday"),
            (2025, 8, 25, "Summer Bank Holiday"),
            (2025, 12, 25, "Christmas Day"),
            (2025, 12, 26, "Boxing Day"),
        ],
    );
}

#[test]
fn united_kingdom_substitute_days() {
    let uk = Country::UnitedKingdom.holiday_calendar();

    // 2021 : Noël samedi → lundi 27 décembre ; Boxing Day dimanche → mardi 28.
    let h2021 = uk.holidays(2021);
    assert_eq!(h2021.len(), 8);
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 12, 27) && h.name == "Christmas Day"));
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 12, 28) && h.name == "Boxing Day"));
    assert!(h2021
        .iter()
        .any(|h| h.date == Date::new(2021, 1, 1) && h.name == "New Year's Day"));

    // 2022 : 1er janvier samedi → lundi 3 ; Noël dimanche → mardi 27 ;
    // Boxing Day lundi 26 reste le 26.
    let h2022 = uk.holidays(2022);
    assert_eq!(h2022.len(), 8);
    assert!(h2022
        .iter()
        .any(|h| h.date == Date::new(2022, 1, 3) && h.name == "New Year's Day"));
    assert!(h2022
        .iter()
        .any(|h| h.date == Date::new(2022, 12, 26) && h.name == "Boxing Day"));
    assert!(h2022
        .iter()
        .any(|h| h.date == Date::new(2022, 12, 27) && h.name == "Christmas Day"));

    // 2023 : 1er janvier dimanche → lundi 2 ; Noël lundi 25, Boxing Day mardi 26.
    let h2023 = uk.holidays(2023);
    assert!(h2023
        .iter()
        .any(|h| h.date == Date::new(2023, 1, 2) && h.name == "New Year's Day"));
    assert!(h2023
        .iter()
        .any(|h| h.date == Date::new(2023, 12, 25) && h.name == "Christmas Day"));
    assert!(h2023
        .iter()
        .any(|h| h.date == Date::new(2023, 12, 26) && h.name == "Boxing Day"));
}

#[test]
fn spain_2024_2025() {
    let es = Country::Spain.holiday_calendar();
    check(
        2024,
        &es,
        &[
            (2024, 1, 1, "Año Nuevo"),
            (2024, 1, 6, "Epifanía del Señor"),
            (2024, 3, 29, "Viernes Santo"),
            (2024, 5, 1, "Fiesta del Trabajo"),
            (2024, 8, 15, "Asunción de la Virgen"),
            (2024, 10, 12, "Fiesta Nacional de España"),
            (2024, 11, 1, "Todos los Santos"),
            (2024, 12, 6, "Día de la Constitución"),
            (2024, 12, 8, "Inmaculada Concepción"),
            (2024, 12, 25, "Navidad"),
        ],
    );
    check(
        2025,
        &es,
        &[
            (2025, 1, 1, "Año Nuevo"),
            (2025, 1, 6, "Epifanía del Señor"),
            (2025, 4, 18, "Viernes Santo"),
            (2025, 5, 1, "Fiesta del Trabajo"),
            (2025, 8, 15, "Asunción de la Virgen"),
            (2025, 10, 12, "Fiesta Nacional de España"),
            (2025, 11, 1, "Todos los Santos"),
            (2025, 12, 6, "Día de la Constitución"),
            (2025, 12, 8, "Inmaculada Concepción"),
            (2025, 12, 25, "Navidad"),
        ],
    );
}

#[test]
fn italy_2024_2025() {
    let it = Country::Italy.holiday_calendar();
    check(
        2024,
        &it,
        &[
            (2024, 1, 1, "Capodanno"),
            (2024, 1, 6, "Epifania"),
            (2024, 4, 1, "Lunedì dell'Angelo"),
            (2024, 4, 25, "Festa della Liberazione"),
            (2024, 5, 1, "Festa dei Lavoratori"),
            (2024, 6, 2, "Festa della Repubblica"),
            (2024, 8, 15, "Assunzione"),
            (2024, 11, 1, "Tutti i Santi"),
            (2024, 12, 8, "Immacolata Concezione"),
            (2024, 12, 25, "Natale"),
            (2024, 12, 26, "Santo Stefano"),
        ],
    );
    check(
        2025,
        &it,
        &[
            (2025, 1, 1, "Capodanno"),
            (2025, 1, 6, "Epifania"),
            (2025, 4, 21, "Lunedì dell'Angelo"),
            (2025, 4, 25, "Festa della Liberazione"),
            (2025, 5, 1, "Festa dei Lavoratori"),
            (2025, 6, 2, "Festa della Repubblica"),
            (2025, 8, 15, "Assunzione"),
            (2025, 11, 1, "Tutti i Santi"),
            (2025, 12, 8, "Immacolata Concezione"),
            (2025, 12, 25, "Natale"),
            (2025, 12, 26, "Santo Stefano"),
        ],
    );
}

#[test]
fn belgium_2024_2025() {
    let be = Country::Belgium.holiday_calendar();
    check(
        2024,
        &be,
        &[
            (2024, 1, 1, "Nouvel An / Nieuwjaar"),
            (2024, 4, 1, "Lundi de Pâques / Paasmaandag"),
            (2024, 5, 1, "Fête du Travail / Dag van de Arbeid"),
            (2024, 5, 9, "Ascension / Hemelvaart"),
            (2024, 5, 20, "Lundi de Pentecôte / Pinkstermaandag"),
            (2024, 7, 21, "Fête nationale / Nationale feestdag"),
            (2024, 8, 15, "Assomption / O.-L.-V.-Hemelvaart"),
            (2024, 11, 1, "Toussaint / Allerheiligen"),
            (2024, 11, 11, "Armistice / Wapenstilstand"),
            (2024, 12, 25, "Noël / Kerstmis"),
        ],
    );
    check(
        2025,
        &be,
        &[
            (2025, 1, 1, "Nouvel An / Nieuwjaar"),
            (2025, 4, 21, "Lundi de Pâques / Paasmaandag"),
            (2025, 5, 1, "Fête du Travail / Dag van de Arbeid"),
            (2025, 5, 29, "Ascension / Hemelvaart"),
            (2025, 6, 9, "Lundi de Pentecôte / Pinkstermaandag"),
            (2025, 7, 21, "Fête nationale / Nationale feestdag"),
            (2025, 8, 15, "Assomption / O.-L.-V.-Hemelvaart"),
            (2025, 11, 1, "Toussaint / Allerheiligen"),
            (2025, 11, 11, "Armistice / Wapenstilstand"),
            (2025, 12, 25, "Noël / Kerstmis"),
        ],
    );
}
