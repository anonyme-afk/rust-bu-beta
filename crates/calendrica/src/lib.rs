//! # calendrica
//!
//! Arithmétique et conversion entre calendriers, sans dépendance obligatoire.
//!
//! `calendrica` implémente les calendriers **arithmétiques** (déterministes) :
//!
//! | Calendrier | Variante | Plage d'années |
//! |---|---|---|
//! | [`Calendar::Gregorian`] | grégorien proleptique | −9999 à 9999 |
//! | [`Calendar::Julian`] | julien proleptique | −9999 à 9999 |
//! | [`Calendar::IsoWeek`] | semaine ISO 8601 | 1 à 9999 |
//! | [`Calendar::Hebrew`] | hébreu standard (luni-solaire) | 1 à 9999 |
//! | [`Calendar::Islamic`] | hégirien tabulaire (civil) | 1 à 9999 |
//! | [`Calendar::Persian`] | persan arithmétique (cycle de 33 ans) | 1 à 9999 |
//! | [`Calendar::Coptic`] | copte | 1 à 9999 |
//! | [`Calendar::Ethiopic`] | éthiopien | 1 à 9999 |
//! | [`Calendar::IndianNational`] | national indien (Saka) | 1 à 9999 |
//! | [`Calendar::FrenchRepublican`] | républicain français (règle de Romme) | 1 à 9999 |
//!
//! Toutes les conversions passent par le **jour julien** (`JDN`), entier
//! continu depuis le 1ᵉʳ janvier 4713 av. J.-C. (julien proleptique).
//!
//! ## Exemple
//!
//! ```
//! use calendrica::{Calendar, CalendarDate};
//!
//! // Conversion grégorien → hégirien tabulaire.
//! let gregorian = CalendarDate::new(Calendar::Gregorian, 2024, 7, 7).unwrap();
//! let islamic = gregorian.to_calendar(Calendar::Islamic).unwrap();
//! assert_eq!((islamic.date.year, islamic.date.month, islamic.date.day), (1446, 1, 1));
//!
//! // Arithmétique : ajouter 30 jours et compter les jours entre deux dates.
//! let later = gregorian.add_days(30).unwrap();
//! assert_eq!(later.date, calendrica::Date::new(2024, 8, 6));
//! assert_eq!(later.days_since(&gregorian).unwrap(), 30);
//!
//! // Jour de la semaine (lundi = 1 … dimanche = 7).
//! assert_eq!(gregorian.weekday().unwrap().name(), "dimanche");
//! ```
//!
//! ## Conventions et limites
//!
//! - Les calendriers sont **arithmétiques** : l'hégirien tabulaire peut
//!   différer de 1 à 2 jours des observations officielles, et le persan
//!   arithmétique coïncide avec le calendrier officiel pour la période
//!   moderne.
//! - Pour [`Calendar::IsoWeek`], le champ `month` d'un [`Date`] encode le
//!   numéro de semaine (`1..=53`) et le champ `day` le jour de la semaine
//!   (`1` = lundi … `7` = dimanche).
//! - Les années hors de la plage supportée sont rejetées avec
//!   [`CalendarError::YearOutOfRange`].
//!
//! ## Fonctionnalités Cargo
//!
//! - `std` (par défaut) : implémente [`std::error::Error`] (via
//!   `core::error::Error`, disponible aussi en `no_std`).
//! - `serde` : dérive `Serialize`/`Deserialize` pour les types publics.
//! - Sans `std`, le crate est `no_std` et n'utilise pas `alloc`.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod calendars;
pub mod error;
pub mod julian_day;

pub use error::CalendarError;

use core::fmt;

/// Calendriers supportés par le crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Calendar {
    /// Calendrier grégorien proleptique.
    Gregorian,
    /// Calendrier julien proleptique.
    Julian,
    /// Semaine ISO 8601 (`month` = semaine, `day` = jour 1..=7).
    IsoWeek,
    /// Calendrier hébreu (luni-solaire).
    Hebrew,
    /// Calendrier hégirien tabulaire (civil).
    Islamic,
    /// Calendrier persan arithmétique (cycle de 33 ans).
    Persian,
    /// Calendrier copte.
    Coptic,
    /// Calendrier éthiopien.
    Ethiopic,
    /// Calendrier national indien (Saka).
    IndianNational,
    /// Calendrier républicain français (règle de Romme).
    FrenchRepublican,
}

impl Calendar {
    /// Tous les calendriers supportés, dans l'ordre de l'énumération.
    pub const ALL: [Self; 10] = [
        Self::Gregorian,
        Self::Julian,
        Self::IsoWeek,
        Self::Hebrew,
        Self::Islamic,
        Self::Persian,
        Self::Coptic,
        Self::Ethiopic,
        Self::IndianNational,
        Self::FrenchRepublican,
    ];

    /// Nom stable du calendrier (identifiant en minuscules, sans espace).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gregorian => "gregorian",
            Self::Julian => "julian",
            Self::IsoWeek => "iso_week",
            Self::Hebrew => "hebrew",
            Self::Islamic => "islamic",
            Self::Persian => "persian",
            Self::Coptic => "coptic",
            Self::Ethiopic => "ethiopic",
            Self::IndianNational => "indian_national",
            Self::FrenchRepublican => "french_republican",
        }
    }

    /// Plage d'années supportée `(min, max)`, bornes incluses.
    #[must_use]
    pub const fn year_range(self) -> (i32, i32) {
        match self {
            Self::Gregorian | Self::Julian => (-9_999, 9_999),
            _ => (1, 9_999),
        }
    }

    /// Vrai si l'année est dans la plage supportée par ce calendrier.
    #[inline]
    #[must_use]
    pub const fn is_supported_year(self, year: i32) -> bool {
        let (min, max) = self.year_range();
        year >= min && year <= max
    }

    /// Vrai si l'année est bissextile (ou compte 53 semaines pour
    /// [`Calendar::IsoWeek`]).
    #[must_use]
    pub fn is_leap_year(self, year: i32) -> bool {
        match self {
            Self::Gregorian => calendars::gregorian::is_leap_year(year),
            Self::Julian => calendars::julian::is_leap_year(year),
            Self::IsoWeek => calendars::iso_week::has_53_weeks(year),
            Self::Hebrew => calendars::hebrew::is_leap_year(year),
            Self::Islamic => calendars::islamic::is_leap_year(year),
            Self::Persian => calendars::persian::is_leap_year(year),
            Self::Coptic => calendars::coptic::is_leap_year(year),
            Self::Ethiopic => calendars::ethiopic::is_leap_year(year),
            Self::IndianNational => calendars::indian::is_leap_year(year),
            Self::FrenchRepublican => calendars::french_republican::is_leap_year(year),
        }
    }

    /// Nombre de mois de l'année (ou de semaines pour [`Calendar::IsoWeek`]).
    #[must_use]
    pub fn months_in_year(self, year: i32) -> u8 {
        match self {
            Self::Gregorian => calendars::gregorian::months_in_year(year),
            Self::Julian => calendars::julian::months_in_year(year),
            Self::IsoWeek => calendars::iso_week::months_in_year(year),
            Self::Hebrew => calendars::hebrew::months_in_year(year),
            Self::Islamic => calendars::islamic::months_in_year(year),
            Self::Persian => calendars::persian::months_in_year(year),
            Self::Coptic => calendars::coptic::months_in_year(year),
            Self::Ethiopic => calendars::ethiopic::months_in_year(year),
            Self::IndianNational => calendars::indian::months_in_year(year),
            Self::FrenchRepublican => calendars::french_republican::months_in_year(year),
        }
    }

    /// Nombre de jours du mois, ou `None` si le mois n'existe pas.
    #[must_use]
    pub fn days_in_month(self, year: i32, month: u8) -> Option<u8> {
        match self {
            Self::Gregorian => calendars::gregorian::days_in_month(year, month),
            Self::Julian => calendars::julian::days_in_month(year, month),
            Self::IsoWeek => calendars::iso_week::days_in_month(year, month),
            Self::Hebrew => calendars::hebrew::days_in_month(year, month),
            Self::Islamic => calendars::islamic::days_in_month(year, month),
            Self::Persian => calendars::persian::days_in_month(year, month),
            Self::Coptic => calendars::coptic::days_in_month(year, month),
            Self::Ethiopic => calendars::ethiopic::days_in_month(year, month),
            Self::IndianNational => calendars::indian::days_in_month(year, month),
            Self::FrenchRepublican => calendars::french_republican::days_in_month(year, month),
        }
    }

    /// Nombre de jours de l'année, ou `None` si l'année est hors plage.
    #[must_use]
    pub fn days_in_year(self, year: i32) -> Option<u16> {
        if !self.is_supported_year(year) {
            return None;
        }
        Some(match self {
            Self::Gregorian => calendars::gregorian::days_in_year(year),
            Self::Julian => calendars::julian::days_in_year(year),
            Self::IsoWeek => u16::from(calendars::iso_week::weeks_in_year(year)) * 7,
            Self::Hebrew => calendars::hebrew::days_in_year(year),
            Self::Islamic => calendars::islamic::days_in_year(year),
            Self::Persian => calendars::persian::days_in_year(year),
            Self::Coptic => calendars::coptic::days_in_year(year),
            Self::Ethiopic => calendars::ethiopic::days_in_year(year),
            Self::IndianNational => calendars::indian::days_in_year(year),
            Self::FrenchRepublican => calendars::french_republican::days_in_year(year),
        })
    }

    /// Nom du mois, sans tenir compte de l'année (pour l'hébreu, `Adar I`
    /// n'est résolu que via [`Calendar::month_name_for`]).
    #[must_use]
    pub fn month_name(self, month: u8) -> Option<&'static str> {
        match self {
            Self::Gregorian => calendars::gregorian::month_name(month),
            Self::Julian => calendars::julian::month_name(month),
            Self::IsoWeek => calendars::iso_week::month_name(month),
            Self::Hebrew => calendars::hebrew::month_name(1, month),
            Self::Islamic => calendars::islamic::month_name(month),
            Self::Persian => calendars::persian::month_name(month),
            Self::Coptic => calendars::coptic::month_name(month),
            Self::Ethiopic => calendars::ethiopic::month_name(month),
            Self::IndianNational => calendars::indian::month_name(month),
            Self::FrenchRepublican => calendars::french_republican::month_name(month),
        }
    }

    /// Nom du mois pour une année donnée (résout `Adar` / `Adar I`).
    #[must_use]
    pub fn month_name_for(self, year: i32, month: u8) -> Option<&'static str> {
        match self {
            Self::Hebrew => calendars::hebrew::month_name(year, month),
            _ => self.month_name(month),
        }
    }

    /// Convertit une date de ce calendrier en jour julien, avec validation.
    ///
    /// # Erreurs
    ///
    /// - [`CalendarError::YearOutOfRange`] si l'année sort de la plage ;
    /// - [`CalendarError::InvalidMonth`] si le mois n'existe pas ;
    /// - [`CalendarError::InvalidDate`] si le jour n'existe pas.
    pub fn to_julian_day(self, date: Date) -> Result<i64, CalendarError> {
        let (min, max) = self.year_range();
        if date.year < min || date.year > max {
            return Err(CalendarError::YearOutOfRange {
                calendar: self,
                year: date.year,
                min,
                max,
            });
        }
        let months = self.months_in_year(date.year);
        if date.month == 0 || date.month > months {
            return Err(CalendarError::InvalidMonth {
                calendar: self,
                year: date.year,
                month: date.month,
            });
        }
        let max_day =
            self.days_in_month(date.year, date.month)
                .ok_or(CalendarError::InvalidMonth {
                    calendar: self,
                    year: date.year,
                    month: date.month,
                })?;
        if date.day == 0 || date.day > max_day {
            return Err(CalendarError::InvalidDate {
                calendar: self,
                year: date.year,
                month: date.month,
                day: date.day,
            });
        }
        Ok(match self {
            Self::Gregorian => calendars::gregorian::to_julian_day(date.year, date.month, date.day),
            Self::Julian => calendars::julian::to_julian_day(date.year, date.month, date.day),
            Self::IsoWeek => calendars::iso_week::to_julian_day(date.year, date.month, date.day),
            Self::Hebrew => calendars::hebrew::to_julian_day(date.year, date.month, date.day),
            Self::Islamic => calendars::islamic::to_julian_day(date.year, date.month, date.day),
            Self::Persian => calendars::persian::to_julian_day(date.year, date.month, date.day),
            Self::Coptic => calendars::coptic::to_julian_day(date.year, date.month, date.day),
            Self::Ethiopic => calendars::ethiopic::to_julian_day(date.year, date.month, date.day),
            Self::IndianNational => {
                calendars::indian::to_julian_day(date.year, date.month, date.day)
            }
            Self::FrenchRepublican => {
                calendars::french_republican::to_julian_day(date.year, date.month, date.day)
            }
        })
    }

    /// Convertit un jour julien en date de ce calendrier, avec validation de
    /// la plage supportée.
    ///
    /// # Erreurs
    ///
    /// Retourne [`CalendarError::JulianDayOutOfRange`] si la date obtenue
    /// sort de la plage d'années supportée.
    pub fn from_julian_day(self, jdn: i64) -> Result<Date, CalendarError> {
        // Garde globale : la plage commune a tous les calendriers supportes
        // est [-1 931 076, 6 027 899]. Tout JDN hors de cette marge est
        // rejete avant les conversions internes.
        const SAFE_MIN_JDN: i64 = -2_000_000;
        const SAFE_MAX_JDN: i64 = 6_100_000;
        if !(SAFE_MIN_JDN..=SAFE_MAX_JDN).contains(&jdn) {
            return Err(CalendarError::JulianDayOutOfRange {
                calendar: self,
                julian_day: jdn,
            });
        }
        let (year, month, day) = match self {
            Self::Gregorian => calendars::gregorian::from_julian_day(jdn),
            Self::Julian => calendars::julian::from_julian_day(jdn),
            Self::IsoWeek => calendars::iso_week::from_julian_day(jdn),
            Self::Hebrew => calendars::hebrew::from_julian_day(jdn),
            Self::Islamic => calendars::islamic::from_julian_day(jdn),
            Self::Persian => calendars::persian::from_julian_day(jdn),
            Self::Coptic => calendars::coptic::from_julian_day(jdn),
            Self::Ethiopic => calendars::ethiopic::from_julian_day(jdn),
            Self::IndianNational => calendars::indian::from_julian_day(jdn),
            Self::FrenchRepublican => calendars::french_republican::from_julian_day(jdn),
        };
        if !self.is_supported_year(year) {
            return Err(CalendarError::JulianDayOutOfRange {
                calendar: self,
                julian_day: jdn,
            });
        }
        Ok(Date::new(year, month, day))
    }
}

impl fmt::Display for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Date dans un calendrier donné (sans étiquette de calendrier).
///
/// Les champs sont publics pour permettre la construction directe ; les
/// conversions validées passent par [`Calendar::to_julian_day`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Date {
    /// Année (négative pour les années avant l'ère commune).
    pub year: i32,
    /// Mois (`1..=13` selon le calendrier ; semaine pour ISO 8601).
    pub month: u8,
    /// Jour (`1..=31` ; jour de semaine pour ISO 8601).
    pub day: u8,
}

impl Date {
    /// Construit une date sans validation.
    #[inline]
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Analyse une date au format `AAAA-MM-JJ` (année négative acceptée
    /// sous la forme `-AAAA-MM-JJ`).
    ///
    /// La date est validée dans le calendrier grégorien.
    ///
    /// ```
    /// use calendrica::Date;
    ///
    /// assert_eq!(Date::parse_iso("2024-03-20"), Some(Date::new(2024, 3, 20)));
    /// assert_eq!(Date::parse_iso("2024-02-30"), None);
    /// assert_eq!(Date::parse_iso("pas une date"), None);
    /// ```
    #[must_use]
    pub fn parse_iso(input: &str) -> Option<Self> {
        let (year, rest) = if let Some(rest) = input.strip_prefix('-') {
            (-parse_year(rest.get(..4)?)?, rest.get(4..)?)
        } else {
            (parse_year(input.get(..4)?)?, input.get(4..)?)
        };
        let rest = rest.strip_prefix('-')?;
        let month = rest.get(..2)?.parse::<u8>().ok()?;
        let day = rest.get(2..)?.strip_prefix('-')?.parse::<u8>().ok()?;
        let date = Self::new(year, month, day);
        Calendar::Gregorian.to_julian_day(date).ok()?;
        Some(date)
    }
}

fn parse_year(s: &str) -> Option<i32> {
    if s.len() != 4 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.year < 0 {
            write!(
                f,
                "-{:04}-{:02}-{:02}",
                i64::from(self.year).unsigned_abs(),
                self.month,
                self.day
            )
        } else {
            write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
        }
    }
}

/// Jour de la semaine (convention ISO 8601 : lundi = 1 … dimanche = 7).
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
    /// Construit un jour de semaine depuis son numéro ISO (`1..=7`).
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

    /// Numéro ISO du jour (`1` = lundi … `7` = dimanche).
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

    /// Jour suivant (dimanche → lundi).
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

    /// Jour précédent (lundi → dimanche).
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

    /// Jour de semaine d'un jour julien.
    #[must_use]
    pub fn from_julian_day(jdn: i64) -> Self {
        Self::from_iso_number(julian_day::iso_weekday_from_julian_day(jdn)).unwrap_or(Self::Monday)
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Date étiquetée par son calendrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CalendarDate {
    /// Calendrier de la date.
    pub calendar: Calendar,
    /// Composantes de la date.
    pub date: Date,
}

impl CalendarDate {
    /// Construit et valide une date dans un calendrier.
    ///
    /// # Erreurs
    ///
    /// Voir [`Calendar::to_julian_day`].
    pub fn new(calendar: Calendar, year: i32, month: u8, day: u8) -> Result<Self, CalendarError> {
        Self::from_date(calendar, Date::new(year, month, day))
    }

    /// Construit et valide une date dans un calendrier.
    ///
    /// # Erreurs
    ///
    /// Voir [`Calendar::to_julian_day`].
    pub fn from_date(calendar: Calendar, date: Date) -> Result<Self, CalendarError> {
        calendar.to_julian_day(date)?;
        Ok(Self { calendar, date })
    }

    /// Construit une date à partir d'un jour julien.
    ///
    /// # Erreurs
    ///
    /// Voir [`Calendar::from_julian_day`].
    pub fn from_julian_day(calendar: Calendar, jdn: i64) -> Result<Self, CalendarError> {
        Ok(Self {
            calendar,
            date: calendar.from_julian_day(jdn)?,
        })
    }

    /// Jour julien de la date.
    ///
    /// # Erreurs
    ///
    /// Voir [`Calendar::to_julian_day`].
    pub fn to_julian_day(&self) -> Result<i64, CalendarError> {
        self.calendar.to_julian_day(self.date)
    }

    /// Convertit la date dans un autre calendrier.
    ///
    /// # Erreurs
    ///
    /// Retourne une erreur si la date convertie sort de la plage supportée du
    /// calendrier cible.
    pub fn to_calendar(&self, target: Calendar) -> Result<Self, CalendarError> {
        let jdn = self.to_julian_day()?;
        Self::from_julian_day(target, jdn)
    }

    /// Jour de semaine de la date.
    ///
    /// # Erreurs
    ///
    /// Voir [`Calendar::to_julian_day`].
    pub fn weekday(&self) -> Result<Weekday, CalendarError> {
        Ok(Weekday::from_julian_day(self.to_julian_day()?))
    }

    /// Ajoute (ou retranche, si `days` est négatif) un nombre de jours et
    /// retourne la date dans le **même** calendrier.
    ///
    /// # Erreurs
    ///
    /// - [`CalendarError::Overflow`] en cas de débordement arithmétique ;
    /// - [`CalendarError::JulianDayOutOfRange`] si le résultat sort de la
    ///   plage supportée.
    pub fn add_days(&self, days: i64) -> Result<Self, CalendarError> {
        let jdn = self.to_julian_day()?;
        let target = jdn.checked_add(days).ok_or(CalendarError::Overflow {
            calendar: self.calendar,
        })?;
        Self::from_julian_day(self.calendar, target)
    }

    /// Nombre de jours écoulés depuis `other` jusqu'à `self` (positif si
    /// `self` est postérieur).
    ///
    /// # Erreurs
    ///
    /// Voir [`Calendar::to_julian_day`] pour chacun des deux opérandes.
    pub fn days_since(&self, other: &Self) -> Result<i64, CalendarError> {
        Ok(self.to_julian_day()? - other.to_julian_day()?)
    }

    /// Vrai si l'année de la date est bissextile dans son calendrier.
    #[must_use]
    pub fn is_leap_year(&self) -> bool {
        self.calendar.is_leap_year(self.date.year)
    }

    /// Nombre de jours du mois de la date.
    #[must_use]
    pub fn days_in_month(&self) -> Option<u8> {
        self.calendar.days_in_month(self.date.year, self.date.month)
    }

    /// Nombre de jours de l'année de la date.
    #[must_use]
    pub fn days_in_year(&self) -> Option<u16> {
        self.calendar.days_in_year(self.date.year)
    }

    /// Nom du mois de la date.
    #[must_use]
    pub fn month_name(&self) -> Option<&'static str> {
        self.calendar
            .month_name_for(self.date.year, self.date.month)
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} [{}]", self.date, self.calendar.name())
    }
}
