//! Règles déclaratives de jours fériés.
//!
//! Une [`HolidayRule`] décrit **quand** tombe un férié pour une année donnée
//! (date fixe, offset de Pâques, nième jour de semaine…). Une
//! [`ObservedRule`] décrit **comment le reporter** lorsqu'il tombe un jour
//! non travaillé (week-end).

use crate::date::{days_in_month, Date, Weekday};
use crate::easter::easter_sunday;

/// Règle de calcul de la date « théorique » d'un jour férié.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HolidayRule {
    /// Date fixe dans l'année (ex. 1ᵉʳ janvier, 14 juillet).
    Fixed {
        /// Mois (`1..=12`).
        month: u8,
        /// Jour (`1..=31`).
        day: u8,
    },
    /// Date relative à Pâques (`offset = 0` : dimanche de Pâques,
    /// `-2` : Vendredi saint, `+1` : lundi de Pâques, `+39` : Ascension,
    /// `+50` : lundi de Pentecôte, `+60` : Fête-Dieu).
    EasterOffset {
        /// Décalage en jours par rapport au dimanche de Pâques.
        days: i32,
    },
    /// `nth`-ième `weekday` du mois (`nth` de 1 à 5 ; `5` = dernier
    /// occurrence lorsqu'il n'y en a que 4).
    NthWeekday {
        /// Mois (`1..=12`).
        month: u8,
        /// Jour de semaine visé.
        weekday: Weekday,
        /// Rang (1 = premier, 5 = cinquième s'il existe).
        nth: u8,
    },
    /// Dernier `weekday` du mois.
    LastWeekday {
        /// Mois (`1..=12`).
        month: u8,
        /// Jour de semaine visé.
        weekday: Weekday,
    },
    /// `weekday` tombant **au plus tard** à la date `(month, day)` (ex.
    /// Victoria Day au Canada : lundi au plus tard le 24 mai).
    WeekdayOnOrBefore {
        /// Mois (`1..=12`).
        month: u8,
        /// Jour limite.
        day: u8,
        /// Jour de semaine visé.
        weekday: Weekday,
    },
    /// `weekday` tombant **au plus tôt** à la date `(month, day)`.
    WeekdayOnOrAfter {
        /// Mois (`1..=12`).
        month: u8,
        /// Jour limite.
        day: u8,
        /// Jour de semaine visé.
        weekday: Weekday,
    },
}

impl HolidayRule {
    /// Calcule la date de la fête pour `year`, ou `None` si la règle ne
    /// s'applique pas (année hors plage pour Pâques, 5ᵉ occurrence
    /// inexistante, date invalide comme le 29 février d'une année commune).
    #[must_use]
    pub fn date_in(self, year: i32) -> Option<Date> {
        match self {
            Self::Fixed { month, day } => {
                let max = days_in_month(year, month);
                if month == 0 || month > 12 || day == 0 || day > max {
                    None
                } else {
                    Some(Date::new(year, month, day))
                }
            }
            Self::EasterOffset { days } => {
                let easter = easter_sunday(year)?;
                Some(easter.add_days(i64::from(days)))
            }
            Self::NthWeekday {
                month,
                weekday,
                nth,
            } => {
                if !(1..=12).contains(&month) || !(1..=5).contains(&nth) {
                    return None;
                }
                let first = Date::new(year, month, 1);
                let offset =
                    i64::from((weekday.iso_number() + 7 - first.weekday().iso_number()) % 7);
                let day = 1 + offset + i64::from(nth - 1) * 7;
                if day > i64::from(days_in_month(year, month)) {
                    None
                } else {
                    Some(Date::new(year, month, day as u8))
                }
            }
            Self::LastWeekday { month, weekday } => {
                if !(1..=12).contains(&month) {
                    return None;
                }
                let last_day = days_in_month(year, month);
                let last = Date::new(year, month, last_day);
                let back = i64::from((last.weekday().iso_number() + 7 - weekday.iso_number()) % 7);
                Some(last.add_days(-back))
            }
            Self::WeekdayOnOrBefore {
                month,
                day,
                weekday,
            } => {
                if !(1..=12).contains(&month) {
                    return None;
                }
                let clamped = day.min(days_in_month(year, month));
                let d = Date::new(year, month, clamped);
                let back = i64::from((d.weekday().iso_number() + 7 - weekday.iso_number()) % 7);
                Some(d.add_days(-back))
            }
            Self::WeekdayOnOrAfter {
                month,
                day,
                weekday,
            } => {
                if !(1..=12).contains(&month) {
                    return None;
                }
                let clamped = day.min(days_in_month(year, month));
                let d = Date::new(year, month, clamped);
                let forward = i64::from((weekday.iso_number() + 7 - d.weekday().iso_number()) % 7);
                Some(d.add_days(forward))
            }
        }
    }
}

/// Règle de report d'un férié tombant un week-end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ObservedRule {
    /// Aucun report : le férié reste à sa date.
    #[default]
    None,
    /// Samedi ou dimanche → lundi suivant (Royaume-Uni, Nouvelle-Zélande…).
    NextMonday,
    /// Samedi ou dimanche → vendredi précédent.
    PreviousFriday,
    /// Règle fédérale américaine : samedi → vendredi précédent, dimanche →
    /// lundi suivant.
    UsFederal,
    /// Report au premier jour de semaine libre à partir du lundi suivant,
    /// en évitant les collisions avec les autres fériés (substitute days
    /// britanniques : Noël + Boxing Day le même week-end).
    NextFreeWeekday,
}

impl ObservedRule {
    /// Applique la règle de report à une date (sans résolution de collision).
    #[must_use]
    pub fn apply(self, date: Date) -> Date {
        let weekday = date.weekday();
        match self {
            Self::None => date,
            Self::NextMonday | Self::NextFreeWeekday => match weekday {
                Weekday::Saturday => date.add_days(2),
                Weekday::Sunday => date.add_days(1),
                _ => date,
            },
            Self::PreviousFriday => match weekday {
                Weekday::Saturday => date.add_days(-1),
                Weekday::Sunday => date.add_days(-2),
                _ => date,
            },
            Self::UsFederal => match weekday {
                Weekday::Saturday => date.add_days(-1),
                Weekday::Sunday => date.add_days(1),
                _ => date,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_rules() {
        let rule = HolidayRule::Fixed { month: 7, day: 14 };
        assert_eq!(rule.date_in(2024), Some(Date::new(2024, 7, 14)));
        let feb29 = HolidayRule::Fixed { month: 2, day: 29 };
        assert_eq!(feb29.date_in(2024), Some(Date::new(2024, 2, 29)));
        assert_eq!(feb29.date_in(2023), None);
        let invalid = HolidayRule::Fixed { month: 13, day: 1 };
        assert_eq!(invalid.date_in(2024), None);
    }

    #[test]
    fn easter_offsets() {
        // Pâques 2024 = 31 mars.
        let cases = [
            (-2, 3, 29),
            (0, 3, 31),
            (1, 4, 1),
            (39, 5, 9),
            (50, 5, 20),
            (60, 5, 30),
        ];
        for (offset, m, d) in cases {
            let rule = HolidayRule::EasterOffset { days: offset };
            assert_eq!(
                rule.date_in(2024),
                Some(Date::new(2024, m, d)),
                "offset {offset}"
            );
        }
    }

    #[test]
    fn nth_and_last_weekdays() {
        // 4e jeudi de novembre 2024 = 28 novembre (Thanksgiving).
        let thanksgiving = HolidayRule::NthWeekday {
            month: 11,
            weekday: Weekday::Thursday,
            nth: 4,
        };
        assert_eq!(thanksgiving.date_in(2024), Some(Date::new(2024, 11, 28)));
        assert_eq!(thanksgiving.date_in(2025), Some(Date::new(2025, 11, 27)));

        // Dernier lundi de mai 2024 = 27 mai (Memorial Day / Spring bank holiday).
        let last_monday = HolidayRule::LastWeekday {
            month: 5,
            weekday: Weekday::Monday,
        };
        assert_eq!(last_monday.date_in(2024), Some(Date::new(2024, 5, 27)));
        assert_eq!(last_monday.date_in(2025), Some(Date::new(2025, 5, 26)));

        // 5e lundi de février 2025 n'existe pas.
        let fifth = HolidayRule::NthWeekday {
            month: 2,
            weekday: Weekday::Monday,
            nth: 5,
        };
        assert_eq!(fifth.date_in(2025), None);
        // 5e lundi de mars 2024 = 29 mars ? Non : mars 2024 a 5 vendredis,
        // 4 lundis (4, 11, 18, 25).
        assert_eq!(fifth.date_in(2024), None);
        // 5e jeudi de janvier 2025 = 30 janvier.
        let fifth_thursday = HolidayRule::NthWeekday {
            month: 1,
            weekday: Weekday::Thursday,
            nth: 5,
        };
        assert_eq!(fifth_thursday.date_in(2025), Some(Date::new(2025, 1, 30)));
    }

    #[test]
    fn on_or_before_after() {
        // Victoria Day 2024 : lundi au plus tard le 24 mai → 20 mai.
        let victoria = HolidayRule::WeekdayOnOrBefore {
            month: 5,
            day: 24,
            weekday: Weekday::Monday,
        };
        assert_eq!(victoria.date_in(2024), Some(Date::new(2024, 5, 20)));
        assert_eq!(victoria.date_in(2025), Some(Date::new(2025, 5, 19)));

        let after = HolidayRule::WeekdayOnOrAfter {
            month: 5,
            day: 1,
            weekday: Weekday::Monday,
        };
        assert_eq!(after.date_in(2024), Some(Date::new(2024, 5, 6)));
        assert_eq!(after.date_in(2025), Some(Date::new(2025, 5, 5)));
    }

    #[test]
    fn observed_rules() {
        let sat = Date::new(2024, 6, 1); // samedi
        let sun = Date::new(2024, 6, 2); // dimanche
        let wed = Date::new(2024, 6, 5); // mercredi
        assert_eq!(ObservedRule::None.apply(sat), sat);
        assert_eq!(ObservedRule::NextMonday.apply(sat), Date::new(2024, 6, 3));
        assert_eq!(ObservedRule::NextMonday.apply(sun), Date::new(2024, 6, 3));
        assert_eq!(
            ObservedRule::PreviousFriday.apply(sat),
            Date::new(2024, 5, 31)
        );
        assert_eq!(
            ObservedRule::PreviousFriday.apply(sun),
            Date::new(2024, 5, 31)
        );
        assert_eq!(ObservedRule::UsFederal.apply(sat), Date::new(2024, 5, 31));
        assert_eq!(ObservedRule::UsFederal.apply(sun), Date::new(2024, 6, 3));
        assert_eq!(ObservedRule::UsFederal.apply(wed), wed);
        assert_eq!(
            ObservedRule::NextFreeWeekday.apply(sun),
            Date::new(2024, 6, 3)
        );
    }
}
