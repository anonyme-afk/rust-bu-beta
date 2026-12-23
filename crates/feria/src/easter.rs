//! Calcul de la date de Pâques (calendrier grégorien).
//!
//! Algorithme anonyme grégorien (Meeus / Jones / Butcher), valable pour
//! toutes les années de 1583 à 4099.

use crate::date::{Date, MAX_YEAR, MIN_YEAR};

/// Calcule la date de Pâques grégorienne pour une année de `1583..=4099`.
///
/// Retourne `None` hors de cette plage.
///
/// ```
/// use feria::easter_sunday;
/// use feria::Date;
///
/// assert_eq!(easter_sunday(2024), Some(Date::new(2024, 3, 31)));
/// assert_eq!(easter_sunday(2025), Some(Date::new(2025, 4, 20)));
/// assert_eq!(easter_sunday(2026), Some(Date::new(2026, 4, 5)));
/// ```
#[must_use]
pub fn easter_sunday(year: i32) -> Option<Date> {
    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return None;
    }
    let y = i64::from(year);
    let a = y % 19;
    let b = y / 100;
    let c = y % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    Some(Date::new(year, month as u8, day as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_easter_dates() {
        // Dates de Pâques publiées (comput grégorien).
        let cases = [
            (1583, 4, 10),
            (1700, 4, 11),
            (1818, 3, 22),
            (1943, 4, 25),
            (2000, 4, 23),
            (2008, 3, 23),
            (2011, 4, 24),
            (2016, 3, 27),
            (2019, 4, 21),
            (2020, 4, 12),
            (2021, 4, 4),
            (2022, 4, 17),
            (2023, 4, 9),
            (2024, 3, 31),
            (2025, 4, 20),
            (2026, 4, 5),
            (2027, 3, 28),
            (2028, 4, 16),
            (2029, 4, 1),
            (2030, 4, 21),
            (2038, 4, 25),
            (4099, 4, 19),
        ];
        for (y, m, d) in cases {
            assert_eq!(easter_sunday(y), Some(Date::new(y, m, d)), "Pâques {y}");
        }
    }

    #[test]
    fn easter_is_always_sunday_between_bounds() {
        for year in MIN_YEAR..=MAX_YEAR {
            let date = easter_sunday(year).unwrap();
            assert_eq!(
                date.weekday(),
                crate::date::Weekday::Sunday,
                "Pâques {year}"
            );
            assert!((3..=4).contains(&date.month), "Pâques {year} : {date}");
            // Pâques tombe entre le 22 mars et le 25 avril inclus.
            let earliest = Date::new(year, 3, 22);
            let latest = Date::new(year, 4, 25);
            assert!(date >= earliest && date <= latest, "Pâques {year} : {date}");
        }
    }

    #[test]
    fn out_of_range() {
        assert_eq!(easter_sunday(1582), None);
        assert_eq!(easter_sunday(4100), None);
    }
}
