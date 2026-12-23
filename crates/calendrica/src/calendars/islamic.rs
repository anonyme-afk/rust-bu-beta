//! Calendrier hégirien **tabulaire** (civil, arithmétique).
//!
//! Ce calendrier applique la règle arithmétique classique (cycle de 30 ans,
//! 11 années bissextiles) et non l'observation lunaire : selon les pays et
//! les années, il peut différer de un à deux jours des calendriers
//! officiels (Umm al-Qura, sightings locaux). Il est en revanche
//! parfaitement déterministe et reproductible.
//!
//! Époque retenue : 1ᵉʳ Muharram de l'an 1 = 15 juillet 622 (calendrier
//! julien), soit JDN 1 948 439.

use crate::calendars::clamp_i32;

/// Jour julien du 1ᵉʳ Muharram de l'an 1.
pub const EPOCH_JDN: i64 = 1_948_439;

/// Noms des mois hégiriens, indexés de 0 (Muharram) à 11 (Dhu al-Hijjah).
pub const MONTH_NAMES: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabi al-Awwal",
    "Rabi al-Thani",
    "Jumada al-Ula",
    "Jumada al-Akhirah",
    "Rajab",
    "Sha'ban",
    "Ramadan",
    "Shawwal",
    "Dhu al-Qi'dah",
    "Dhu al-Hijjah",
];

/// Jour julien du 1ᵉʳ Muharram de l'année hégirienne `year`.
#[inline]
#[must_use]
pub fn new_year(year: i32) -> i64 {
    let y = i64::from(year);
    EPOCH_JDN + 354 * (y - 1) + (3 + 11 * y).div_euclid(30)
}

/// Vrai si l'année hégirienne est bissextile (mois 12 de 30 jours).
#[inline]
#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    (14 + 11 * i64::from(year)).rem_euclid(30) < 11
}

/// Nombre de mois d'une année hégirienne (toujours 12).
#[inline]
#[must_use]
pub fn months_in_year(_year: i32) -> u8 {
    12
}

/// Nombre de jours du mois hégirien.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1..=11 => Some(if month % 2 == 1 { 30 } else { 29 }),
        12 => Some(if is_leap_year(year) { 30 } else { 29 }),
        _ => None,
    }
}

/// Nom du mois hégirien.
#[inline]
#[must_use]
pub fn month_name(month: u8) -> Option<&'static str> {
    if month == 0 {
        None
    } else {
        MONTH_NAMES.get(usize::from(month - 1)).copied()
    }
}

/// Nombre de jours de l'année hégirienne (354 ou 355).
#[inline]
#[must_use]
pub fn days_in_year(year: i32) -> u16 {
    (new_year(year.saturating_add(1)) - new_year(year)) as u16
}

/// Nombre de jours écoulés depuis le 1ᵉʳ Muharram jusqu'au 1ᵉʳ jour du mois.
#[must_use]
pub fn days_before_month(month: u8) -> Option<i64> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let m = i64::from(month) - 1;
    // Chaque paire de mois (30 + 29) totalise 59 jours.
    Some((m / 2) * 59 + if m % 2 == 1 { 30 } else { 0 })
}

/// Convertit une date hégirienne en jour julien (sans validation).
#[must_use]
pub fn to_julian_day(year: i32, month: u8, day: u8) -> i64 {
    new_year(year) + days_before_month(month).unwrap_or(0) + i64::from(day) - 1
}

/// Convertit un jour julien en date hégirienne.
#[must_use]
pub fn from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let mut year = clamp_i32((i128::from(jdn) - i128::from(EPOCH_JDN)) / 354 + 1);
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
    (year, 12, 30)
}
