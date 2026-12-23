//! Calendrier grégorien (proleptique).

use crate::calendars::month_index;
use crate::julian_day::{
    gregorian_days_in_month, gregorian_is_leap_year, gregorian_to_julian_day,
    julian_day_to_gregorian,
};

/// Noms des mois grégoriens, indexés de 0 (janvier) à 11 (décembre).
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

/// Convertit une date grégorienne en jour julien (sans validation).
#[inline]
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    gregorian_to_julian_day(year, u32::from(month), u32::from(day))
}

/// Convertit un jour julien en date grégorienne.
#[inline]
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let (y, m, d) = julian_day_to_gregorian(jdn);
    (y, m as u8, d as u8)
}

/// Vrai si l'année grégorienne est bissextile.
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    gregorian_is_leap_year(year)
}

/// Nombre de mois d'une année grégorienne (toujours 12).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    12
}

/// Nombre de jours du mois grégorien, ou `None` si `month` n'est pas dans `1..=12`.
#[inline]
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    gregorian_days_in_month(year, u32::from(month)).map(|d| d as u8)
}

/// Nom du mois grégorien.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    month_index(month).and_then(|i| MONTH_NAMES.get(i).copied())
}

/// Nombre de jours de l'année grégorienne.
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// Jour de l'année (1-based) d'une date grégorienne valide.
#[must_use]
pub fn day_of_year(year: i32, month: u8, day: u8) -> Option<u16> {
    let len = days_in_month(year, month)?;
    if day == 0 || day > len {
        return None;
    }
    let mut total = u16::from(day);
    for m in 1..month {
        total += u16::from(days_in_month(year, m)?);
    }
    Some(total)
}
