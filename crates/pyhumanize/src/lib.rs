//! # pyhumanize
//!
//! Portage Rust du paquet Python [`humanize`](https://pypi.org/project/humanize/)
//! : transformer des nombres, tailles de fichiers et durées en textes
//! lisibles par un humain.
//!
//! ## Comportement validé
//!
//! Toutes les fonctions sont validées par **211 vecteurs de référence
//! générés avec `humanize` 4.17.0** (tests `tests/reference_vectors.rs`) :
//! chaque cas a été produit par le paquet Python original.
//!
//! ## Exemples
//!
//! ```
//! use pyhumanize::*;
//!
//! // Nombres
//! assert_eq!(intcomma(1234567), "1,234,567");
//! assert_eq!(intword(1_500_000.0).unwrap(), "1.5 million");
//! assert_eq!(apnumber(7), "seven");
//! assert_eq!(ordinal(113), "113th");
//! assert_eq!(fractional(1.5), "1 1/2");
//! assert_eq!(scientific(6.02e23).unwrap(), "6.02 x 10²³");
//! assert_eq!(metric(0.0001), "100 μ");
//!
//! // Tailles de fichiers
//! assert_eq!(naturalsize(3000.0, SizeStyle::Decimal, "%.1f"), "3.0 kB");
//! assert_eq!(naturalsize(3000.0, SizeStyle::Binary, "%.1f"), "2.9 KiB");
//! assert_eq!(naturalsize(3000.0, SizeStyle::Gnu, "%.1f"), "2.9K");
//!
//! // Temps
//! let now = DateTime::new(2026, 12, 25, 12, 0, 0);
//! let past = now - Duration::from_seconds(45.0);
//! assert_eq!(naturaltime(past, Some(now), false, MinimumUnit::Seconds), "45 seconds ago");
//!
//! // Durées détaillées
//! assert_eq!(
//!     precisedelta(Duration::new(2, 3, 30, 0, 0), MinimumUnit::Seconds, &[], "%0.2f"),
//!     "2 days, 3 hours and 30 minutes"
//! );
//!
//! // Dates relatives
//! let today = CivilDate::new(2026, 12, 25);
//! assert_eq!(naturalday_with(CivilDate::new(2026, 12, 24), today), "yesterday");
//! assert_eq!(naturaldate_with(CivilDate::new(2025, 11, 20), today), "Nov 20 2025");
//! ```
//!
//! ## Couverture (v0.1.0)
//!
//! | Module Python | Fonctions portées |
//! |---|---|
//! | `humanize.number` | `intcomma`, `intword`, `apnumber`, `ordinal`, `fractional`, `scientific`, `clamp`, `metric` |
//! | `humanize.filesize` | `naturalsize` (décimal, binaire, GNU, format personnalisé, négatifs) |
//! | `humanize.time` | `naturaltime` (avec `when` et `minimum_unit`), `naturalday`, `naturaldate`, `precisedelta` (avec `suppress` et `format`) |
//!
//! Différences connues : `naturaltime` prend ici un `DateTime` explicite et
//! un `when` plutôt que la valeur « maintenant » implicite de Python ;
//! `intcomma` accepte les types numériques Rust (pas de chaînes d'entrée).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod filesize;
pub mod number;
pub mod time;

pub use filesize::{naturalsize, SizeStyle};
pub use number::{
    apnumber, clamp, fractional, intcomma, intword, metric, ordinal, scientific, superscript,
    IntcommaInput, NumberError,
};
pub use time::{
    naturaldate, naturaldate_with, naturalday, naturalday_with, naturaltime, precisedelta,
    DateTime, Duration, MinimumUnit, SuppressedUnit,
};

/// Date civile (sans heure), équivalent minimal de `datetime.date`.
///
/// Les champs sont publics ; utiliser [`CivilDate::from_ymd`] pour une
/// construction validée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CivilDate {
    /// Année.
    pub year: i32,
    /// Mois (1..=12).
    pub month: u8,
    /// Jour (1..=31).
    pub day: u8,
}

impl CivilDate {
    /// Construit une date sans validation.
    #[inline]
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Construit et valide une date.
    ///
    /// # Errors
    ///
    /// Retourne [`NumberError`] n'est pas pertinent ici ; retourne `None`
    /// si la date est invalide.
    #[must_use]
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Jour julien (entier) de la date.
    #[must_use]
    pub fn to_julian_day(self) -> i64 {
        let y = i64::from(self.year) - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (i64::from(self.month) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468 + 2_440_588
    }
}

impl core::ops::Sub for CivilDate {
    type Output = i64;
    fn sub(self, rhs: Self) -> i64 {
        self.to_julian_day() - rhs.to_julian_day()
    }
}

impl core::fmt::Display for CivilDate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Nombre de jours du mois grégorien.
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Reconstruit une date civile depuis un jour julien.
#[must_use]
pub fn date_from_julian_day(jdn: i64) -> (i32, u8, u8) {
    let z = jdn - 2_440_588 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year as i32, m as u8, d as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_date_roundtrip() {
        for (y, m, d) in [(2026, 12, 25), (2024, 2, 29), (1970, 1, 1), (2000, 1, 1)] {
            let date = CivilDate::new(y, m, d);
            let jdn = date.to_julian_day();
            assert_eq!(date_from_julian_day(jdn), (y, m, d), "{y}-{m}-{d}");
        }
        assert_eq!(CivilDate::new(2026, 12, 25).to_julian_day(), 2_461_400);
    }

    #[test]
    fn civil_date_validation() {
        assert!(CivilDate::from_ymd(2024, 2, 29).is_some());
        assert!(CivilDate::from_ymd(2023, 2, 29).is_none());
        assert!(CivilDate::from_ymd(2024, 13, 1).is_none());
        assert!(CivilDate::from_ymd(2024, 4, 31).is_none());
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        assert_eq!(days_in_month(2024, 4), 30);
        assert_eq!(days_in_month(2024, 13), 0);
    }
}
