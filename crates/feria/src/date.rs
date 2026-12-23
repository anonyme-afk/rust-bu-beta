//! Dates civiles grégoriennes et jour de semaine.
//!
//! Le crate n'a aucune dépendance obligatoire : ces types autonomes évitent
//! d'imposer `chrono` ou `time` aux utilisateurs.

use core::fmt;

/// Année minimale supportée par les calendriers (algorithmes de Pâques
/// grégorienne garantis de 1583 à 4099).
pub const MIN_YEAR: i32 = 1583;

/// Année maximale supportée par les calendriers.
pub const MAX_YEAR: i32 = 4099;

/// Erreur de construction d'une date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DateError {
    /// L'année sort de la plage `1583..=4099`.
    YearOutOfRange(i32),
    /// Le mois n'est pas dans `1..=12`.
    InvalidMonth(u8),
    /// Le jour n'existe pas dans ce mois pour cette année.
    InvalidDay {
        /// Année.
        year: i32,
        /// Mois.
        month: u8,
        /// Jour.
        day: u8,
    },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::YearOutOfRange(year) => {
                write!(f, "année {year} hors de la plage [{MIN_YEAR}, {MAX_YEAR}]")
            }
            Self::InvalidMonth(month) => write!(f, "mois invalide : {month}"),
            Self::InvalidDay { year, month, day } => {
                write!(f, "jour invalide : {year:04}-{month:02}-{day:02}")
            }
        }
    }
}

impl std::error::Error for DateError {}

/// Jour de la semaine (lundi = 1 … dimanche = 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Weekday {
    /// Lundi.
    Monday,
    /// Mardi.
    Tuesday,
    /// Mercredi.
    Wednesday,
    /// Jeudi.
    Thursday,
    /// Vendredi.
    Friday,
    /// Samedi.
    Saturday,
    /// Dimanche.
    Sunday,
}

impl Weekday {
    /// Construit un jour de semaine depuis un numéro ISO (`1` = lundi … `7`).
    #[must_use]
    pub const fn from_iso_number(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::Monday),
            2 => Some(Self::Tuesday),
            3 => Some(Self::Wednesday),
            4 => Some(Self::Thursday),
            5 => Some(Self::Friday),
            6 => Some(Self::Saturday),
            7 => Some(Self::Sunday),
            _ => None,
        }
    }

    /// Numéro ISO (`1` = lundi … `7` = dimanche).
    #[must_use]
    pub const fn iso_number(self) -> u8 {
        match self {
            Self::Monday => 1,
            Self::Tuesday => 2,
            Self::Wednesday => 3,
            Self::Thursday => 4,
            Self::Friday => 5,
            Self::Saturday => 6,
            Self::Sunday => 7,
        }
    }

    /// Nom français du jour.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Monday => "lundi",
            Self::Tuesday => "mardi",
            Self::Wednesday => "mercredi",
            Self::Thursday => "jeudi",
            Self::Friday => "vendredi",
            Self::Saturday => "samedi",
            Self::Sunday => "dimanche",
        }
    }

    /// Vrai pour samedi et dimanche.
    #[inline]
    #[must_use]
    pub const fn is_weekend(self) -> bool {
        matches!(self, Self::Saturday | Self::Sunday)
    }

    /// Jour suivant.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Monday => Self::Tuesday,
            Self::Tuesday => Self::Wednesday,
            Self::Wednesday => Self::Thursday,
            Self::Thursday => Self::Friday,
            Self::Friday => Self::Saturday,
            Self::Saturday => Self::Sunday,
            Self::Sunday => Self::Monday,
        }
    }

    /// Jour précédent.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Monday => Self::Sunday,
            Self::Tuesday => Self::Monday,
            Self::Wednesday => Self::Tuesday,
            Self::Thursday => Self::Wednesday,
            Self::Friday => Self::Thursday,
            Self::Saturday => Self::Friday,
            Self::Sunday => Self::Saturday,
        }
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Date civile grégorienne.
///
/// Les champs sont publics ; utiliser [`Date::from_ymd`] pour une
/// construction validée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Date {
    /// Année.
    pub year: i32,
    /// Mois (`1..=12`).
    pub month: u8,
    /// Jour (`1..=31`).
    pub day: u8,
}

impl Date {
    /// Construit une date **sans validation**.
    ///
    /// Pour une construction sûre, préférer [`Date::from_ymd`].
    #[inline]
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Construit et valide une date dans la plage `1583..=4099`.
    ///
    /// # Erreurs
    ///
    /// Retourne [`DateError`] si l'année, le mois ou le jour est invalide.
    ///
    /// ```
    /// use feria::Date;
    ///
    /// let d = Date::from_ymd(2024, 2, 29).unwrap();
    /// assert_eq!(d.to_string(), "2024-02-29");
    /// assert!(Date::from_ymd(2023, 2, 29).is_err());
    /// ```
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(DateError::YearOutOfRange(year));
        }
        if !(1..=12).contains(&month) {
            return Err(DateError::InvalidMonth(month));
        }
        let max_day = days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(DateError::InvalidDay { year, month, day });
        }
        Ok(Self { year, month, day })
    }

    /// Vrai si la date est valide et dans la plage supportée.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        Self::from_ymd(self.year, self.month, self.day).is_ok()
    }

    /// Jour julien de la date (algorithme civil de Howard Hinnant).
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

    /// Construit une date depuis un jour julien.
    ///
    /// L'arithmétique est effectuée en `i128` et l'année est saturée dans la
    /// plage `i32` : aucune valeur `i64` ne provoque de débordement.
    #[must_use]
    pub fn from_julian_day(jdn: i64) -> Self {
        let z = i128::from(jdn) - 2_440_588 + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = (y + i128::from(m <= 2)).clamp(i128::from(i32::MIN), i128::from(i32::MAX));
        Self {
            year: year as i32,
            month: m as u8,
            day: d as u8,
        }
    }

    /// Jour de la semaine de la date.
    #[must_use]
    pub fn weekday(self) -> Weekday {
        // JDN 0 est un lundi : (jdn mod 7) = 0 → lundi.
        let n = (self.to_julian_day().rem_euclid(7) + 1) as u8;
        Weekday::from_iso_number(n).unwrap_or(Weekday::Monday)
    }

    /// Lendemain.
    #[must_use]
    pub fn next_day(self) -> Self {
        Self::from_julian_day(self.to_julian_day() + 1)
    }

    /// Veille.
    #[must_use]
    pub fn previous_day(self) -> Self {
        Self::from_julian_day(self.to_julian_day() - 1)
    }

    /// Ajoute `days` jours (négatif pour reculer), avec saturation : aucun
    /// débordement n'est possible, même pour `i64::MIN` ou `i64::MAX`.
    #[must_use]
    pub fn add_days(self, days: i64) -> Self {
        let target = i128::from(self.to_julian_day()) + i128::from(days);
        let clamped = target.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
        Self::from_julian_day(clamped)
    }

    /// Nombre de jours écoulés de `other` à `self` (`self - other`).
    #[inline]
    #[must_use]
    pub fn days_since(self, other: Self) -> i64 {
        self.to_julian_day() - other.to_julian_day()
    }

    /// Jour de l'année (1-based).
    #[must_use]
    pub fn day_of_year(self) -> u16 {
        let start = Self::new(self.year, 1, 1).to_julian_day();
        (self.to_julian_day() - start + 1) as u16
    }

    /// Vrai si l'année est bissextile (grégorien).
    #[inline]
    #[must_use]
    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Analyse une date `AAAA-MM-JJ`.
    ///
    /// ```
    /// use feria::Date;
    ///
    /// assert_eq!(Date::parse("2024-07-14"), Some(Date::new(2024, 7, 14)));
    /// assert_eq!(Date::parse("2024-7-14"), None);
    /// ```
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        if input.len() != 10 {
            return None;
        }
        let bytes = input.as_bytes();
        if bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let year = input[0..4].parse::<i32>().ok()?;
        let month = input[5..7].parse::<u8>().ok()?;
        let day = input[8..10].parse::<u8>().ok()?;
        Self::from_ymd(year, month, day).ok()
    }
}

/// Nombre de jours d'un mois grégorien (1 à 31).
#[must_use]
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if Date::is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        assert_eq!(Date::new(1970, 1, 1).to_julian_day(), 2_440_588);
        assert_eq!(Date::new(2000, 1, 1).to_julian_day(), 2_451_545);
        assert_eq!(Date::new(2024, 3, 20).to_julian_day(), 2_460_390);
        assert_eq!(Date::from_julian_day(2_451_545), Date::new(2000, 1, 1));
    }

    #[test]
    fn weekdays() {
        assert_eq!(Date::new(2000, 1, 1).weekday(), Weekday::Saturday);
        assert_eq!(Date::new(1970, 1, 1).weekday(), Weekday::Thursday);
        assert_eq!(Date::new(2024, 3, 20).weekday(), Weekday::Wednesday);
        assert_eq!(Date::new(2024, 7, 14).weekday(), Weekday::Sunday);
        assert_eq!(Date::new(2024, 7, 15).weekday(), Weekday::Monday);
    }

    #[test]
    fn arithmetic() {
        let d = Date::new(2024, 12, 31);
        assert_eq!(d.next_day(), Date::new(2025, 1, 1));
        assert_eq!(Date::new(2024, 3, 1).previous_day(), Date::new(2024, 2, 29));
        assert_eq!(Date::new(2024, 1, 1).add_days(365), Date::new(2024, 12, 31));
        assert_eq!(
            Date::new(2024, 12, 31).days_since(Date::new(2024, 1, 1)),
            365
        );
        assert_eq!(Date::new(2024, 3, 1).day_of_year(), 61);
        assert_eq!(Date::new(2023, 3, 1).day_of_year(), 60);
    }

    #[test]
    fn validation() {
        assert!(Date::from_ymd(2024, 2, 29).is_ok());
        assert!(Date::from_ymd(2023, 2, 29).is_err());
        assert!(Date::from_ymd(2024, 0, 1).is_err());
        assert!(Date::from_ymd(2024, 13, 1).is_err());
        assert!(Date::from_ymd(2024, 4, 31).is_err());
        assert!(Date::from_ymd(1582, 12, 31).is_err());
        assert!(Date::from_ymd(4100, 1, 1).is_err());
        assert_eq!(
            Date::from_ymd(2024, 13, 1),
            Err(DateError::InvalidMonth(13))
        );
        assert_eq!(
            Date::from_ymd(2023, 2, 29),
            Err(DateError::InvalidDay {
                year: 2023,
                month: 2,
                day: 29
            })
        );
        assert!(DateError::YearOutOfRange(1).to_string().contains("1583"));
    }

    #[test]
    fn parsing_and_display() {
        assert_eq!(Date::parse("2024-07-14"), Some(Date::new(2024, 7, 14)));
        assert_eq!(Date::parse("2024-7-14"), None);
        assert_eq!(Date::parse("2024-02-30"), None);
        assert_eq!(Date::parse("abcd-01-01"), None);
        assert_eq!(Date::new(2024, 7, 14).to_string(), "2024-07-14");
        assert_eq!(Weekday::Sunday.next(), Weekday::Monday);
        assert_eq!(Weekday::Monday.previous(), Weekday::Sunday);
        assert_eq!(Weekday::Saturday.iso_number(), 6);
        assert!(Weekday::Sunday.is_weekend());
        assert_eq!(Weekday::Friday.to_string(), "vendredi");
    }
}
