//! Calendrier julien (proleptique).

use crate::calendars::month_index;
use crate::julian_day::{julian_day_to_julian, julian_is_leap_year, julian_to_julian_day};

/// Noms des mois julien, indexés de 0 (janvier) à 11 (décembre).
pub const MONTH_NAMES: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// Convertit une date julienne en jour julien (sans validation).
#[inline]
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    julian_to_julian_day(year, u32::from(month), u32::from(day))
}

/// Convertit un jour julien en date julienne.
#[inline]
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let (y, m, d) = julian_day_to_julian(jdn);
    (y, m as u8, d as u8)
}

/// Vrai si l'année julienne est bissextile (toujours divisible par 4).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    julian_is_leap_year(year)
}

/// Nombre de mois d'une année julienne (toujours 12).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    12
}

/// Nombre de jours du mois julien, ou `None` si `month` n'est pas dans `1..=12`.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// Nom du mois julien.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    month_index(month).and_then(|i| MONTH_NAMES.get(i).copied())
}

/// Nombre de jours de l'année julienne.
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}
