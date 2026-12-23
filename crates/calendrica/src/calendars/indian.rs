//! Calendrier national indien (Saka).
//!
//! Époque : 1ᵉʳ Chaitra de l'an 1 (Saka) = 22 mars 79 (grégorien),
//! JDN 1 749 995. L'année Saka `y` correspond à l'année grégorienne
//! `y + 78` ; Chaitra commence le 21 mars si cette année grégorienne est
//! bissextile, le 22 mars sinon.

use crate::julian_day::{gregorian_is_leap_year, gregorian_to_julian_day, julian_day_to_gregorian};

/// Jour julien du 1ᵉʳ Chaitra de l'an 1.
pub const EPOCH_JDN: i64 = 1_749_995;

/// Noms des mois indiens, indexés de 0 (Chaitra) à 11 (Phalguna).
pub const MONTH_NAMES: [&str; 12] = [
    "Chaitra",
    "Vaisakha",
    "Jyaistha",
    "Asadha",
    "Sravana",
    "Bhadra",
    "Asvina",
    "Kartika",
    "Agrahayana",
    "Pausa",
    "Magha",
    "Phalguna",
];

/// Vrai si l'année Saka est bissextile (Chaitra compte 31 jours).
///
/// Cela correspond à la bissextilité de l'année grégorienne `year + 78`.
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    gregorian_is_leap_year(year.saturating_add(78))
}

/// Jour julien du 1ᵉʳ Chaitra de l'année Saka `year`.
#[must_use]
pub fn new_year(year: i32) -> i64 {
    let gregorian_year = year.saturating_add(78);
    if gregorian_is_leap_year(gregorian_year) {
        gregorian_to_julian_day(gregorian_year, 3, 21)
    } else {
        gregorian_to_julian_day(gregorian_year, 3, 22)
    }
}

/// Nombre de mois d'une année Saka (toujours 12).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    12
}

/// Nombre de jours du mois Saka.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1 => Some(if is_leap_year(year) { 31 } else { 30 }),
        2..=6 => Some(31),
        7..=12 => Some(30),
        _ => None,
    }
}

/// Nom du mois Saka.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    if month == 0 {
        None
    } else {
        MONTH_NAMES.get(usize::from(month - 1)).copied()
    }
}

/// Nombre de jours de l'année Saka (365 ou 366).
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// Nombre de jours écoulés depuis le 1ᵉʳ Chaitra jusqu'au 1ᵉʳ jour du mois.
#[must_use]
pub fn days_before_month(year: i32, month: u8) -> Option<i64> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let mut total = 0_i64;
    for m in 1..month {
        total += i64::from(days_in_month(year, m)?);
    }
    Some(total)
}

/// Convertit une date Saka en jour julien (sans validation).
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    new_year(year) + days_before_month(year, month).unwrap_or(0) + i64::from(day) - 1
}

/// Convertit un jour julien en date Saka.
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let (gregorian_year, _, _) = julian_day_to_gregorian(jdn);
    let mut year = gregorian_year.saturating_sub(78);
    if year > i32::MIN && jdn < new_year(year) {
        year -= 1;
    }
    let mut remaining = jdn - new_year(year);
    for m in 1..=12 {
        let len = i64::from(days_in_month(year, m).unwrap_or(0));
        if remaining < len {
            return (year, m, (remaining + 1) as u8);
        }
        remaining -= len;
    }
    (year, 12, 30)
}
