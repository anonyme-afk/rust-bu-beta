//! Types d'erreur du crate.

use core::fmt;

use crate::Calendar;

/// Erreur retournée par les opérations de calendrier.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CalendarError {
    /// La date n'existe pas dans le calendrier demandé (mois ou jour hors
    /// bornes, ou année hors de la plage supportée).
    InvalidDate {
        /// Calendrier concerné.
        calendar: Calendar,
        /// Année fournie.
        year: i32,
        /// Mois fourni.
        month: u8,
        /// Jour fourni.
        day: u8,
    },
    /// L'année est en dehors de la plage supportée par le calendrier.
    YearOutOfRange {
        /// Calendrier concerné.
        calendar: Calendar,
        /// Année fournie.
        year: i32,
        /// Borne inférieure incluse.
        min: i32,
        /// Borne supérieure incluse.
        max: i32,
    },
    /// Le numéro de mois n'existe pas dans ce calendrier pour cette année.
    InvalidMonth {
        /// Calendrier concerné.
        calendar: Calendar,
        /// Année fournie.
        year: i32,
        /// Mois fourni.
        month: u8,
    },
    /// Le jour julien fourni ne correspond à aucune date de la plage supportée.
    JulianDayOutOfRange {
        /// Calendrier cible.
        calendar: Calendar,
        /// Jour julien fourni.
        julian_day: i64,
    },
    /// L'addition de jours ferait sortir la date de la plage supportée.
    Overflow {
        /// Calendrier concerné.
        calendar: Calendar,
    },
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDate {
                calendar,
                year,
                month,
                day,
            } => write!(
                f,
                "date invalide pour le calendrier {} : {year:04}-{month:02}-{day:02}",
                calendar.name()
            ),
            Self::YearOutOfRange {
                calendar,
                year,
                min,
                max,
            } => write!(
                f,
                "année {year} hors de la plage [{min}, {max}] du calendrier {}",
                calendar.name()
            ),
            Self::InvalidMonth {
                calendar,
                year,
                month,
            } => write!(
                f,
                "mois {month} invalide pour l'année {year} du calendrier {}",
                calendar.name()
            ),
            Self::JulianDayOutOfRange {
                calendar,
                julian_day,
            } => write!(
                f,
                "jour julien {julian_day} hors de la plage du calendrier {}",
                calendar.name()
            ),
            Self::Overflow { calendar } => write!(
                f,
                "débordement de date dans le calendrier {}",
                calendar.name()
            ),
        }
    }
}

impl core::error::Error for CalendarError {}
