//! Calendrier républicain français (variante arithmétique dite « règle de
//! Romme »).
//!
//! Époque : 1ᵉʳ Vendémiaire de l'an I = 22 septembre 1792 (grégorien),
//! JDN 2 375 840. Douze mois de 30 jours, suivis de 5 (ou 6) jours
//! complémentaires appelés *Sansculottides* (mois 13).
//!
//! Années bissextiles : `year + 1` divisible par 4, sauf s'il est divisible
//! par 100 sans l'être par 400 (années III, VII, XI, XV… comme dans le
//! calendrier historique).

use crate::calendars::clamp_i32;

/// Jour julien du 1ᵉʳ Vendémiaire de l'an I.
pub const EPOCH_JDN: i64 = 2_375_840;

/// Noms des mois républicains, indexés de 0 (Vendémiaire) à 12
/// (Sansculottides).
pub const MONTH_NAMES: [&str; 13] = [
    "Vendémiaire",
    "Brumaire",
    "Frimaire",
    "Nivôse",
    "Pluviôse",
    "Ventôse",
    "Germinal",
    "Floréal",
    "Prairial",
    "Messidor",
    "Thermidor",
    "Fructidor",
    "Sansculottides",
];

fn is_leap_year_i(year: i64) -> bool {
    let n = year + 1;
    n.rem_euclid(4) == 0 && (n.rem_euclid(100) != 0 || n.rem_euclid(400) == 0)
}

/// Vrai si l'année républicaine est bissextile (6ᵉ jour complémentaire).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    is_leap_year_i(i64::from(year))
}

/// Nombre d'années bissextiles dans `1..=n` (0 si `n <= 0`).
fn leaps_upto(n: i64) -> i64 {
    if n <= 0 {
        0
    } else {
        let m = n + 1;
        m.div_euclid(4) - m.div_euclid(100) + m.div_euclid(400)
    }
}

/// Jour julien du 1ᵉʳ Vendémiaire de l'année `year`.
#[must_use]
pub fn new_year(year: i32) -> i64 {
    let y = i64::from(year);
    EPOCH_JDN + 365 * (y - 1) + leaps_upto(y - 1)
}

/// Nombre de mois d'une année républicaine (toujours 13).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    13
}

/// Nombre de jours du mois républicain.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1..=12 => Some(30),
        13 => Some(if is_leap_year(year) { 6 } else { 5 }),
        _ => None,
    }
}

/// Nom du mois républicain.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    if month == 0 {
        None
    } else {
        MONTH_NAMES.get(usize::from(month - 1)).copied()
    }
}

/// Nombre de jours de l'année républicaine (365 ou 366).
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// Convertit une date républicaine en jour julien (sans validation).
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    new_year(year) + i64::from(month - 1) * 30 + i64::from(day) - 1
}

/// Convertit un jour julien en date républicaine.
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
