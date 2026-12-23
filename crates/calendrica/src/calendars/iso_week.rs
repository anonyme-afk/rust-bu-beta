//! Semaine ISO 8601 (année-semaine, semaine, jour).
//!
//! Une date ISO 8601 s'écrit `AAAA-Www-J` où `AAAA` est l'**année ISO**
//! (qui peut différer de l'année civile autour du 1ᵉʳ janvier), `ww` la
//! semaine (`01..=53`) et `J` le jour (`1` = lundi … `7` = dimanche).
//!
//! Dans l'API générique [`crate::Calendar::IsoWeek`], le champ `month`
//! contient le numéro de semaine et le champ `day` le jour de la semaine.

use crate::julian_day::{
    gregorian_to_julian_day, iso_weekday_from_julian_day, julian_day_to_gregorian,
};

/// Convertit une date ISO 8601 (année, semaine, jour) en jour julien.
///
/// La fonction ne valide pas la date : utiliser
/// [`crate::Calendar::to_julian_day`] pour une conversion validée.
#[must_use]
pub fn to_julian_day(year: i32, week: u8, weekday: u8) -> i64 {
    let jan4 = gregorian_to_julian_day(year, 1, 4);
    let wd_jan4 = i64::from(iso_weekday_from_julian_day(jan4));
    let week1_monday = jan4 - (wd_jan4 - 1);
    week1_monday + (i64::from(week) - 1) * 7 + (i64::from(weekday) - 1)
}

/// Convertit un jour julien en date ISO 8601 `(année ISO, semaine, jour)`.
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let weekday = i64::from(iso_weekday_from_julian_day(jdn));
    // Le jeudi de la semaine détermine l'année ISO.
    let thursday = jdn.saturating_add(4 - weekday);
    let (iso_year, _, _) = julian_day_to_gregorian(thursday);
    let jan1 = gregorian_to_julian_day(iso_year, 1, 1);
    let day_of_year = thursday - jan1; // 0-based
    let week = (day_of_year / 7 + 1) as u8;
    (iso_year, week, weekday as u8)
}

/// Nombre de semaines ISO de l'année (52 ou 53).
#[must_use]
pub fn weeks_in_year(year: i32) -> u8 {
    // Le 28 décembre appartient toujours à la dernière semaine ISO de l'année.
    let (_, week, _) = from_julian_day(gregorian_to_julian_day(year, 12, 28));
    week
}

/// Vrai si l'année ISO comporte 53 semaines.
#[inline]
#[must_use]
pub fn has_53_weeks(year: i32) -> bool {
    weeks_in_year(year) == 53
}

/// Nombre de jours d'une semaine ISO (toujours 7), ou `None` si la semaine
/// n'existe pas dans l'annee ISO (`week > 52` pour une annee a 52 semaines).
#[must_use]
pub fn days_in_month(year: i32, week: u8) -> Option<u8> {
    if week >= 1 && week <= weeks_in_year(year) {
        Some(7)
    } else {
        None
    }
}

/// Nombre de « mois » (semaines) d'une année ISO.
#[inline]
#[must_use]
pub fn months_in_year(year: i32) -> u8 {
    weeks_in_year(year)
}

/// Vrai si l'année ISO est considérée comme bissextile (53 semaines).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    has_53_weeks(year)
}

/// Nom d'un jour ISO.
#[must_use]
pub fn month_name(week: u8) -> Option<&'static str> {
    if (1..=53).contains(&week) {
        Some("semaine")
    } else {
        None
    }
}
