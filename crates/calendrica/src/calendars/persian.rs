//! Calendrier persan (solar hijri) — variante arithmétique à cycle de 33 ans.
//!
//! Le calendrier persan est astronomique dans sa définition officielle
//! (équinoxe de printemps). Ce module implémente la variante **arithmétique**
//! à cycle de 33 ans (8 années bissextiles par cycle), qui coïncide avec le
//! calendrier officiel pour la période moderne (elle a servi de base aux
//! variantes de Birashk / cycle de 2820 ans). Les années bissextiles sont
//! celles dont le reste modulo 33 appartient à `{1, 5, 9, 13, 17, 22, 26, 30}`.
//!
//! Époque : 1ᵉʳ Farvardin de l'an 1 = JDN 1 948 320.

use crate::calendars::clamp_i32;

/// Jour julien du 1ᵉʳ Farvardin de l'an 1.
pub const EPOCH_JDN: i64 = 1_948_320;

/// Résidus modulo 33 des années bissextiles.
const LEAP_RESIDUES: [i64; 8] = [1, 5, 9, 13, 17, 22, 26, 30];

/// Noms des mois persans, indexés de 0 (Farvardin) à 11 (Esfand).
pub const MONTH_NAMES: [&str; 12] = [
    "Farvardin",
    "Ordibehesht",
    "Khordad",
    "Tir",
    "Mordad",
    "Shahrivar",
    "Mehr",
    "Aban",
    "Azar",
    "Dey",
    "Bahman",
    "Esfand",
];

/// Vrai si l'année persane est bissextile (Esfand compte 30 jours).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    let r = i64::from(year).rem_euclid(33);
    LEAP_RESIDUES.contains(&r)
}

/// Nombre d'années bissextiles dans `1..=n`.
fn leaps_upto(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let cycles = n.div_euclid(33);
    let rem = n.rem_euclid(33);
    let partial = LEAP_RESIDUES.iter().filter(|&&r| r <= rem).count() as i64;
    cycles * 8 + partial
}

/// Jour julien du 1ᵉʳ Farvardin de l'année `year`.
#[must_use]
pub fn new_year(year: i32) -> i64 {
    let y = i64::from(year);
    EPOCH_JDN + 365 * (y - 1) + leaps_upto(y - 1)
}

/// Nombre de mois d'une année persane (toujours 12).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    12
}

/// Nombre de jours du mois persan.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1..=6 => Some(31),
        7..=11 => Some(30),
        12 => Some(if is_leap_year(year) { 30 } else { 29 }),
        _ => None,
    }
}

/// Nom du mois persan.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    if month == 0 {
        None
    } else {
        MONTH_NAMES.get(usize::from(month - 1)).copied()
    }
}

/// Nombre de jours de l'année persane (365 ou 366).
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// Nombre de jours écoulés depuis le 1ᵉʳ Farvardin jusqu'au 1ᵉʳ jour du mois.
#[must_use]
pub fn days_before_month(month: u8) -> Option<i64> {
    match month {
        1..=7 => Some(i64::from(month - 1) * 31),
        8..=12 => Some(186 + i64::from(month - 7) * 30),
        _ => None,
    }
}

/// Convertit une date persane en jour julien (sans validation).
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    new_year(year) + days_before_month(month).unwrap_or(0) + i64::from(day) - 1
}

/// Convertit un jour julien en date persane.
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
    for m in 1..=12 {
        let len = i64::from(days_in_month(year, m).unwrap_or(0));
        if remaining < len {
            return (year, m, (remaining + 1) as u8);
        }
        remaining -= len;
    }
    (year, 12, 29)
}
