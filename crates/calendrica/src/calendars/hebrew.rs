//! Calendrier hébreu (luni-solaire, arithmétique).
//!
//! Les mois sont numérotés selon l'usage traditionnel : `1 = Nisan`,
//! `2 = Iyar`, …, `6 = Elul`, `7 = Tishri` (début de l'année civile),
//! …, `12 = Adar` (ou `Adar I` les années embolismiques), `13 = Adar II`
//! (années embolismiques uniquement).
//!
//! L'année civile commence le 1ᵉʳ Tishri (mois 7). Les années embolismiques
//! (7 années sur 19) comptent 13 mois.

use crate::calendars::clamp_i32;

/// Jour julien du 1ᵉʳ Tishri de l'an 1.
pub const EPOCH_JDN: i64 = 347_998;

/// Noms des mois hébreux, indexés par `month - 1` (mois 12 et 13 dépendent
/// de l'année).
pub const MONTH_NAMES: [&str; 13] = [
    "Nisan", "Iyar", "Sivan", "Tammuz", "Av", "Elul", "Tishri", "Heshvan", "Kislev", "Tevet",
    "Shevat", "Adar", "Adar II",
];

/// Nombre de mois écoulés depuis l'époque jusqu'au 1ᵉʳ Tishri de `year`
/// (jours « bruts », avant correction des jours de fête).
fn elapsed_days(year: i64) -> i64 {
    let months = (235 * year - 234).div_euclid(19);
    let parts = 12_084 + 13_753 * months;
    let day = 29 * months + parts.div_euclid(25_920);
    if (3 * (day + 1)).rem_euclid(7) < 3 {
        day + 1
    } else {
        day
    }
}

/// Correction (0, 1 ou 2 jours) pour éviter que certains jours de fête ne
/// tombent un jour interdit.
fn year_length_correction(year: i64) -> i64 {
    let ny0 = elapsed_days(year - 1);
    let ny1 = elapsed_days(year);
    let ny2 = elapsed_days(year + 1);
    if ny2 - ny1 == 356 {
        2
    } else if ny1 - ny0 == 382 {
        1
    } else {
        0
    }
}

/// Jour julien du 1ᵉʳ Tishri de l'année hébraïque `year`.
#[must_use]
pub fn new_year(year: i32) -> i64 {
    let y = i64::from(year);
    EPOCH_JDN + elapsed_days(y) + year_length_correction(y)
}

/// Nombre de jours de l'année hébraïque (353 à 385).
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    (new_year(year.saturating_add(1)) - new_year(year)) as u16
}

/// Vrai si l'année hébraïque est embolismique (13 mois).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    (7 * i64::from(year) + 1).rem_euclid(19) < 7
}

/// Nombre de mois de l'année hébraïque (12 ou 13).
#[inline]
#[must_use]
pub fn months_in_year(year: i32) -> u8 {
    if is_leap_year(year) {
        13
    } else {
        12
    }
}

/// Nombre de jours du mois hébreu, ou `None` si le mois n'existe pas cette
/// année-là.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    let len = days_in_year(year);
    let leap = is_leap_year(year);
    match month {
        1 => Some(30),                                  // Nisan
        2 => Some(29),                                  // Iyar
        3 => Some(30),                                  // Sivan
        4 => Some(29),                                  // Tammuz
        5 => Some(30),                                  // Av
        6 => Some(29),                                  // Elul
        7 => Some(30),                                  // Tishri
        8 => Some(if len % 10 == 5 { 30 } else { 29 }), // Heshvan
        9 => Some(if len % 10 == 3 { 29 } else { 30 }), // Kislev
        10 => Some(29),                                 // Tevet
        11 => Some(30),                                 // Shevat
        12 => Some(if leap { 30 } else { 29 }),         // Adar / Adar I
        13 if leap => Some(29),                         // Adar II
        _ => None,
    }
}

/// Nom du mois hébreu pour une année donnée (gère `Adar` / `Adar I` / `Adar II`).
#[must_use]
pub fn month_name(year: i32, month: u8) -> Option<&'static str> {
    match month {
        12 if is_leap_year(year) => Some("Adar I"),
        1..=13 => MONTH_NAMES.get(usize::from(month - 1)).copied(),
        _ => None,
    }
}

/// Ordre des mois dans l'année civile (Tishri d'abord).
fn civil_order(year: i32) -> impl Iterator<Item = u8> {
    let leap = is_leap_year(year);
    let count = if leap { 13 } else { 12 };
    (7..=count).chain(1..=6)
}

/// Nombre de jours écoulés depuis le 1ᵉʳ Tishri jusqu'au 1ᵉʳ jour du mois
/// `month`.
#[must_use]
pub fn days_before_month(year: i32, month: u8) -> Option<i64> {
    if month == 0 || month > months_in_year(year) {
        return None;
    }
    let mut total = 0_i64;
    for m in civil_order(year) {
        if m == month {
            return Some(total);
        }
        total += i64::from(days_in_month(year, m)?);
    }
    None
}

/// Convertit une date hébraïque en jour julien (sans validation).
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    new_year(year) + days_before_month(year, month).unwrap_or(0) + i64::from(day) - 1
}

/// Convertit un jour julien en date hébraïque.
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let mut year = clamp_i32((i128::from(jdn) - i128::from(EPOCH_JDN)) / 365 + 1);
    while year < i32::MAX && new_year(year + 1) <= jdn {
        year += 1;
    }
    while year > i32::MIN && new_year(year) > jdn {
        year -= 1;
    }
    let mut remaining = jdn - new_year(year);
    for m in civil_order(year) {
        let len = i64::from(days_in_month(year, m).unwrap_or(0));
        if remaining < len {
            return (year, m, (remaining + 1) as u8);
        }
        remaining -= len;
    }
    // Inatteignable pour un jour julien cohérent.
    (year, 6, 29)
}
