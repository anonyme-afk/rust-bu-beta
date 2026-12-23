//! Jour julien (JDN) et conversions de référence.
//!
//! Le **jour julien** (`JDN`, *Julian Day Number*) est un entier qui numérote
//! les jours de façon continue depuis le 1ᵉʳ janvier 4713 av. J.-C. (calendrier
//! julien proleptique). Le JDN `n` correspond au midi terrestre du jour `n`.
//! C'est l'échelle commune utilisée en interne par tous les calendriers.
//!
//! # Exemples
//!
//! ```
//! use calendrica::julian_day::{gregorian_to_julian_day, julian_day_to_gregorian};
//!
//! assert_eq!(gregorian_to_julian_day(2000, 1, 1), 2_451_545);
//! assert_eq!(julian_day_to_gregorian(2_451_545), (2000, 1, 1));
//! ```

/// Jour julien du 1ᵉʳ janvier 1970 (jour 0 de l'époque Unix).
pub const JULIAN_DAY_UNIX_EPOCH: i64 = 2_440_588;

/// Jour julien du 1ᵉʳ janvier 1 dans le calendrier grégorien proleptique.
pub const JULIAN_DAY_GREGORIAN_EPOCH: i64 = 1_721_426;

/// Jour julien du 1ᵉʳ janvier 1 dans le calendrier julien proleptique.
pub const JULIAN_DAY_JULIAN_EPOCH: i64 = 1_721_424;

/// Convertit un nombre de jours écoulés depuis le 1ᵉʳ janvier 1970 (époque
/// Unix, jour 0) en jour julien.
///
/// ```
/// use calendrica::julian_day::julian_day_from_unix_days;
///
/// assert_eq!(julian_day_from_unix_days(0), 2_440_588);
/// ```
#[inline]
#[must_use]
pub const fn julian_day_from_unix_days(days: i64) -> i64 {
    days + JULIAN_DAY_UNIX_EPOCH
}

/// Convertit un jour julien en nombre de jours écoulés depuis l'époque Unix
/// (1ᵉʳ janvier 1970 = jour 0).
///
/// ```
/// use calendrica::julian_day::unix_days_from_julian_day;
///
/// assert_eq!(unix_days_from_julian_day(2_440_588), 0);
/// ```
#[inline]
#[must_use]
pub const fn unix_days_from_julian_day(jdn: i64) -> i64 {
    jdn - JULIAN_DAY_UNIX_EPOCH
}

/// Calcule le jour julien d'une date du calendrier **grégorien** (proleptique).
///
/// La fonction ne valide pas la date : utiliser
/// [`crate::Calendar::to_julian_day`] pour une conversion validée.
///
/// # Exemples
///
/// ```
/// use calendrica::julian_day::gregorian_to_julian_day;
///
/// assert_eq!(gregorian_to_julian_day(1970, 1, 1), 2_440_588);
/// assert_eq!(gregorian_to_julian_day(2024, 3, 20), 2_460_390);
/// assert_eq!(gregorian_to_julian_day(1582, 10, 15), 2_299_161);
/// ```
#[must_use]
pub fn gregorian_to_julian_day(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let mp = (i64::from(month) + 9) % 12; // [0, 11], mars = 0
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468 + JULIAN_DAY_UNIX_EPOCH
}

/// Convertit un jour julien en date du calendrier **grégorien** (proleptique).
///
/// # Exemples
///
/// ```
/// use calendrica::julian_day::julian_day_to_gregorian;
///
/// assert_eq!(julian_day_to_gregorian(2_451_545), (2000, 1, 1));
/// assert_eq!(julian_day_to_gregorian(2_440_588), (1970, 1, 1));
/// ```
#[must_use]
pub fn julian_day_to_gregorian(jdn: i64) -> (i32, u32, u32) {
    // Arithmetique en i128 : aucune entree `i64` ne peut deborder.
    let z = i128::from(jdn) - i128::from(JULIAN_DAY_UNIX_EPOCH) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = y + i128::from(m <= 2);
    (clamp_i32(year), m as u32, d as u32)
}

/// Borne une valeur `i128` dans la plage `i32` (saturation).
#[inline]
fn clamp_i32(v: i128) -> i32 {
    v.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

/// Calcule le jour julien d'une date du calendrier **julien** (proleptique).
///
/// La fonction ne valide pas la date : utiliser
/// [`crate::Calendar::to_julian_day`] pour une conversion validée.
///
/// # Exemples
///
/// ```
/// use calendrica::julian_day::julian_to_julian_day;
///
/// // Le 5 octobre 1582 (julien) est le lendemain du 4 octobre et précède
/// // immédiatement le 15 octobre 1582 (grégorien).
/// assert_eq!(julian_to_julian_day(1582, 10, 5), 2_299_161);
/// assert_eq!(julian_to_julian_day(2000, 1, 1), 2_451_558);
/// ```
#[must_use]
pub fn julian_to_julian_day(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 3 } / 4;
    let yoe = y - era * 4; // [0, 3]
    let mp = (i64::from(month) + 9) % 12; // [0, 11], mars = 0
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1; // [0, 365]
    let doe = yoe * 365 + doy; // [0, 1460]
    era * 1461 + doe + 1_721_118
}

/// Convertit un jour julien en date du calendrier **julien** (proleptique).
///
/// # Exemples
///
/// ```
/// use calendrica::julian_day::julian_day_to_julian;
///
/// assert_eq!(julian_day_to_julian(2_451_558), (2000, 1, 1));
/// assert_eq!(julian_day_to_julian(1_721_424), (1, 1, 1));
/// ```
#[must_use]
pub fn julian_day_to_julian(jdn: i64) -> (i32, u32, u32) {
    let z = i128::from(jdn) - 1_721_118;
    let era = if z >= 0 { z } else { z - 1460 } / 1461;
    let doe = z - era * 1461; // [0, 1460]
    let yoe = (doe - doe / 1460) / 365; // [0, 3]
    let y = yoe + era * 4;
    let doy = doe - 365 * yoe; // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = y + i128::from(m <= 2);
    (clamp_i32(year), m as u32, d as u32)
}

/// Numéro de jour ISO de la semaine pour un jour julien :
/// lundi = 1, …, dimanche = 7.
///
/// ```
/// use calendrica::julian_day::iso_weekday_from_julian_day;
///
/// assert_eq!(iso_weekday_from_julian_day(2_451_545), 6); // samedi 2000-01-01
/// assert_eq!(iso_weekday_from_julian_day(2_440_588), 4); // jeudi 1970-01-01
/// ```
#[inline]
#[must_use]
pub fn iso_weekday_from_julian_day(jdn: i64) -> u8 {
    // JDN 0 (1er janvier 4713 av. J.-C. julien) est un lundi.
    (jdn.rem_euclid(7) + 1) as u8
}

/// Vrai si l'année grégorienne est bissextile (règle : divisible par 4, sauf
/// les siècles non divisibles par 400).
#[inline]
#[must_use]
pub fn gregorian_is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Vrai si l'année julienne est bissextile (divisible par 4).
#[inline]
#[must_use]
pub fn julian_is_leap_year(year: i32) -> bool {
    year % 4 == 0
}

/// Nombre de jours du mois grégorien, ou `None` si le mois n'est pas dans
/// `1..=12`.
#[must_use]
pub fn gregorian_days_in_month(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if gregorian_is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gregorian_epochs() {
        assert_eq!(gregorian_to_julian_day(1, 1, 1), JULIAN_DAY_GREGORIAN_EPOCH);
        assert_eq!(gregorian_to_julian_day(1970, 1, 1), JULIAN_DAY_UNIX_EPOCH);
        assert_eq!(gregorian_to_julian_day(2000, 1, 1), 2_451_545);
        assert_eq!(gregorian_to_julian_day(1582, 10, 15), 2_299_161);
        assert_eq!(gregorian_to_julian_day(9999, 12, 31), 5_373_484);
    }

    #[test]
    fn julian_epochs() {
        assert_eq!(julian_to_julian_day(1, 1, 1), JULIAN_DAY_JULIAN_EPOCH);
        assert_eq!(julian_to_julian_day(1582, 10, 4), 2_299_160);
        assert_eq!(julian_to_julian_day(1582, 10, 5), 2_299_161);
        assert_eq!(julian_to_julian_day(2000, 1, 1), 2_451_558);
    }

    #[test]
    fn roundtrip_gregorian() {
        for &(y, m, d) in &[
            (1, 1, 1),
            (1, 12, 31),
            (4, 2, 29),
            (100, 3, 1),
            (400, 2, 29),
            (1582, 10, 15),
            (1900, 2, 28),
            (1970, 1, 1),
            (2000, 2, 29),
            (2024, 3, 20),
            (2100, 2, 28),
            (9999, 12, 31),
        ] {
            let jdn = gregorian_to_julian_day(y, m, d);
            assert_eq!(julian_day_to_gregorian(jdn), (y, m, d), "{y}-{m}-{d}");
        }
    }

    #[test]
    fn roundtrip_julian() {
        for &(y, m, d) in &[
            (1, 1, 1),
            (4, 2, 29),
            (100, 2, 29),
            (1582, 10, 4),
            (1900, 2, 29),
            (2000, 1, 1),
            (9999, 12, 31),
        ] {
            let jdn = julian_to_julian_day(y, m, d);
            assert_eq!(julian_day_to_julian(jdn), (y, m, d), "{y}-{m}-{d}");
        }
    }

    #[test]
    fn weekdays() {
        // 2000-01-01 est un samedi (6).
        assert_eq!(iso_weekday_from_julian_day(2_451_545), 6);
        // 1970-01-01 est un jeudi (4).
        assert_eq!(iso_weekday_from_julian_day(2_440_588), 4);
        // 2024-03-20 est un mercredi (3).
        assert_eq!(iso_weekday_from_julian_day(2_460_390), 3);
        // 1er janvier 1 grégorien est un lundi (1).
        assert_eq!(iso_weekday_from_julian_day(JULIAN_DAY_GREGORIAN_EPOCH), 1);
    }

    #[test]
    fn leap_years() {
        assert!(gregorian_is_leap_year(2000));
        assert!(gregorian_is_leap_year(2024));
        assert!(!gregorian_is_leap_year(1900));
        assert!(!gregorian_is_leap_year(2100));
        assert!(!gregorian_is_leap_year(2023));
        assert!(julian_is_leap_year(1900));
        assert!(!julian_is_leap_year(1901));
    }

    #[test]
    fn days_in_month() {
        assert_eq!(gregorian_days_in_month(2024, 2), Some(29));
        assert_eq!(gregorian_days_in_month(2023, 2), Some(28));
        assert_eq!(gregorian_days_in_month(2024, 4), Some(30));
        assert_eq!(gregorian_days_in_month(2024, 12), Some(31));
        assert_eq!(gregorian_days_in_month(2024, 0), None);
        assert_eq!(gregorian_days_in_month(2024, 13), None);
    }
}
