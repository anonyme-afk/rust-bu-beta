//! Calendrier éthiopien (année solaire de 12 mois de 30 jours + 5 ou 6 jours
//! épagomènes).
//!
//! Époque : 1ᵉʳ Meskerem de l'an 1 = 29 août 8 (julien), JDN 1 724 221.
//! Les années bissextiles sont celles dont le reste modulo 4 vaut 3.

use crate::calendars::clamp_i32;

/// Jour julien du 1ᵉʳ Meskerem de l'an 1.
pub const EPOCH_JDN: i64 = 1_724_221;

/// Noms des mois éthiopiens, indexés de 0 (Meskerem) à 12 (Pagume).
pub const MONTH_NAMES: [&str; 13] = [
    "Meskerem", "Tikimt", "Hidar", "Tahsas", "Tir", "Yekatit", "Megabit", "Miazia", "Ginbot",
    "Sene", "Hamle", "Nehase", "Pagume",
];

/// Jour julien du 1ᵉʳ Meskerem de l'année éthiopienne `year`.
#[inline]
#[must_use]
pub fn new_year(year: i32) -> i64 {
    let y = i64::from(year);
    EPOCH_JDN + 365 * (y - 1) + y.div_euclid(4)
}

/// Vrai si l'année éthiopienne est bissextile (mois Pagume de 6 jours).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    year.rem_euclid(4) == 3
}

/// Nombre de mois d'une année éthiopienne (toujours 13).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    13
}

/// Nombre de jours du mois éthiopien.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1..=12 => Some(30),
        13 => Some(if is_leap_year(year) { 6 } else { 5 }),
        _ => None,
    }
}

/// Nom du mois éthiopien.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    if month == 0 {
        None
    } else {
        MONTH_NAMES.get(usize::from(month - 1)).copied()
    }
}

/// Nombre de jours de l'année éthiopienne (365 ou 366).
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// Convertit une date éthiopienne en jour julien (sans validation).
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    new_year(year) + i64::from(month - 1) * 30 + i64::from(day) - 1
}

/// Convertit un jour julien en date éthiopienne.
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let mut year = clamp_i32((i128::from(jdn) - i128::from(EPOCH_JDN)) / 365 + 1);
    while year < i32::MAX && new_year(year + 1) <= jdn {
        year += 1;
    }
    while year > i32::MIN && new_year(year) > jdn {
        year -= 1;
    }
    let day_of_year = jdn - new_year(year); // 0..=365
    if day_of_year < 360 {
        (
            year,
            (day_of_year / 30 + 1) as u8,
            (day_of_year % 30 + 1) as u8,
        )
    } else {
        (year, 13, (day_of_year - 359) as u8)
    }
}
