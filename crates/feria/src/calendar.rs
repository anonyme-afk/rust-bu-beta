//! Calendrier de jours fériés et calculs de jours ouvrés.

use std::borrow::Cow;

use crate::countries::Country;
use crate::date::{Date, MAX_YEAR, MIN_YEAR};
use crate::rule::{HolidayRule, ObservedRule};

/// Un jour férié daté, avec son nom.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Holiday {
    /// Date observée (après report éventuel).
    pub date: Date,
    /// Nom du férié.
    pub name: Cow<'static, str>,
}

impl Holiday {
    /// Construit un jour férié.
    #[must_use]
    pub fn new(date: Date, name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            date,
            name: name.into(),
        }
    }
}

/// Définition déclarative d'un jour férié.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HolidayDef {
    /// Nom du férié.
    pub name: Cow<'static, str>,
    /// Règle de calcul de la date théorique.
    pub rule: HolidayRule,
    /// Règle de report si la date tombe un week-end.
    pub observed: ObservedRule,
}

/// Calendrier de jours fériés : un ensemble de règles déclaratives.
///
/// Un calendrier peut être construit pour un pays
/// ([`HolidayCalendar::for_country`]), complété par des règles
/// personnalisées ([`HolidayCalendar::with_rule`]) ou vide
/// ([`HolidayCalendar::empty`]).
///
/// # Exemple
///
/// ```
/// use feria::{Country, HolidayCalendar};
///
/// let fr = HolidayCalendar::for_country(Country::France);
/// let holidays = fr.holidays(2024);
/// assert_eq!(holidays.len(), 11);
/// assert!(fr.is_holiday(feria::Date::new(2024, 7, 14)));
/// assert!(!fr.is_business_day(feria::Date::new(2024, 5, 1)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HolidayCalendar {
    country: Option<Country>,
    defs: Vec<HolidayDef>,
}

impl HolidayCalendar {
    /// Calendrier vide, sans aucun férié (seuls les week-ends sont non
    /// ouvrés).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            country: None,
            defs: Vec::new(),
        }
    }

    /// Calendrier officiel d'un pays.
    #[must_use]
    pub fn for_country(country: Country) -> Self {
        Self {
            country: Some(country),
            defs: country.definitions(),
        }
    }

    /// Pays associé, si le calendrier provient d'un pays.
    #[inline]
    #[must_use]
    pub fn country(&self) -> Option<Country> {
        self.country
    }

    /// Règles déclarées.
    #[inline]
    #[must_use]
    pub fn rules(&self) -> &[HolidayDef] {
        &self.defs
    }

    /// Ajoute une règle avec sa politique de report (constructeur par
    /// composition).
    ///
    /// ```
    /// use feria::{Date, HolidayCalendar, HolidayRule, ObservedRule};
    ///
    /// let cal = HolidayCalendar::empty()
    ///     .with_rule("Fête de l'entreprise", HolidayRule::Fixed { month: 6, day: 12 }, ObservedRule::None);
    /// assert!(cal.is_holiday(Date::new(2024, 6, 12)));
    /// ```
    #[must_use]
    pub fn with_rule(
        mut self,
        name: impl Into<Cow<'static, str>>,
        rule: HolidayRule,
        observed: ObservedRule,
    ) -> Self {
        self.defs.push(HolidayDef {
            name: name.into(),
            rule,
            observed,
        });
        self
    }

    /// Ajoute une règle sans report.
    #[must_use]
    pub fn with_holiday(self, name: impl Into<Cow<'static, str>>, rule: HolidayRule) -> Self {
        self.with_rule(name, rule, ObservedRule::None)
    }

    /// Liste triée des jours fériés observés pour `year`.
    ///
    /// Le calcul couvre aussi les reports en provenance de `year + 1` (par
    /// exemple le 1ᵉʳ janvier américain tombant un samedi est observé le
    /// 31 décembre précédent). Retourne un vecteur vide si `year` sort de
    /// la plage `1583..=4099`.
    #[must_use]
    pub fn holidays(&self, year: i32) -> Vec<Holiday> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Vec::new();
        }
        // (année de base, index de définition, date de base)
        let mut candidates: Vec<(Date, usize)> = Vec::new();
        for base_year in [year - 1, year, year + 1] {
            for (idx, def) in self.defs.iter().enumerate() {
                if let Some(date) = def.rule.date_in(base_year) {
                    candidates.push((date, idx));
                }
            }
        }
        // Ordre déterministe : date de base, puis ordre de déclaration.
        candidates.sort_by_key(|&(date, idx)| (date, idx));

        // Dates « fixes » (non déplaçables) : tout sauf les fériés
        // NextFreeWeekday qui tombent un week-end.
        let mut occupied: Vec<Date> = Vec::with_capacity(candidates.len());
        let mut movable: Vec<(usize, Date)> = Vec::new();
        for (pos, &(base, idx)) in candidates.iter().enumerate() {
            let def = &self.defs[idx];
            let raw = def.observed.apply(base);
            let is_movable = def.observed == ObservedRule::NextFreeWeekday && raw != base;
            if is_movable {
                movable.push((pos, raw));
            } else {
                occupied.push(raw);
            }
        }
        // Attribution des jours de remplacement dans l'ordre des dates de base.
        let mut resolved: Vec<Option<Date>> = vec![None; candidates.len()];
        for (pos, &(base, idx)) in candidates.iter().enumerate() {
            let def = &self.defs[idx];
            let raw = def.observed.apply(base);
            let is_movable = def.observed == ObservedRule::NextFreeWeekday && raw != base;
            if !is_movable {
                resolved[pos] = Some(raw);
            }
        }
        for (pos, start) in movable {
            let mut date = start;
            loop {
                while date.weekday().is_weekend() {
                    date = date.next_day();
                }
                if !occupied.contains(&date) {
                    break;
                }
                date = date.next_day();
            }
            occupied.push(date);
            resolved[pos] = Some(date);
        }

        let mut out: Vec<Holiday> = Vec::new();
        for (pos, &(_, idx)) in candidates.iter().enumerate() {
            if let Some(date) = resolved[pos] {
                if date.year == year {
                    out.push(Holiday::new(date, self.defs[idx].name.clone()));
                }
            }
        }
        out.sort_by(|a, b| (a.date, &a.name).cmp(&(b.date, &b.name)));
        out
    }

    /// Premier férié tombant à `date`, s'il existe.
    #[must_use]
    pub fn holiday_on(&self, date: Date) -> Option<Holiday> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&date.year) {
            return None;
        }
        self.holidays(date.year)
            .into_iter()
            .find(|h| h.date == date)
    }

    /// Vrai si `date` est un jour férié.
    #[must_use]
    pub fn is_holiday(&self, date: Date) -> bool {
        self.holiday_on(date).is_some()
    }

    /// Vrai si `date` est un jour ouvré (ni week-end, ni férié).
    #[must_use]
    pub fn is_business_day(&self, date: Date) -> bool {
        !date.weekday().is_weekend() && !self.is_holiday(date)
    }

    /// Premier jour ouvré **strictement postérieur** à `date`.
    ///
    /// ```
    /// use feria::{Country, Date, HolidayCalendar};
    ///
    /// let fr = HolidayCalendar::for_country(Country::France);
    /// // Vendredi 10 mai 2024 : le lundi de Pentecôte (20 mai) est férié.
    /// assert_eq!(fr.next_business_day(Date::new(2024, 5, 17)), Date::new(2024, 5, 21));
    /// ```
    #[must_use]
    pub fn next_business_day(&self, date: Date) -> Date {
        let mut d = date.next_day();
        while !self.is_business_day(d) {
            d = d.next_day();
        }
        d
    }

    /// Dernier jour ouvré **strictement antérieur** à `date`.
    #[must_use]
    pub fn previous_business_day(&self, date: Date) -> Date {
        let mut d = date.previous_day();
        while !self.is_business_day(d) {
            d = d.previous_day();
        }
        d
    }

    /// Ajoute `n` jours ouvrés à `date` (`n` négatif pour reculer).
    ///
    /// `n == 0` retourne `date` inchangée, qu'elle soit ouvrée ou non.
    ///
    /// ```
    /// use feria::{Country, Date, HolidayCalendar};
    ///
    /// let fr = HolidayCalendar::for_country(Country::France);
    /// // 5 jours ouvrés après le lundi 22 avril 2024 :
    /// // 23, 24, 25, 26, 29 avril.
    /// assert_eq!(fr.add_business_days(Date::new(2024, 4, 22), 5), Date::new(2024, 4, 29));
    /// assert_eq!(fr.add_business_days(Date::new(2024, 4, 29), -5), Date::new(2024, 4, 22));
    /// ```
    #[must_use]
    pub fn add_business_days(&self, date: Date, n: i64) -> Date {
        if n == 0 {
            return date;
        }
        let mut current = date;
        let mut remaining = n.unsigned_abs();
        while remaining > 0 {
            current = if n > 0 {
                self.next_business_day(current)
            } else {
                self.previous_business_day(current)
            };
            remaining -= 1;
        }
        current
    }

    /// Nombre de jours ouvrés dans l'intervalle `(start, end]` si
    /// `end >= start`, l'opposé si `end < start`.
    ///
    /// ```
    /// use feria::{Country, Date, HolidayCalendar};
    ///
    /// let fr = HolidayCalendar::for_country(Country::France);
    /// // Semaine du 14 au 20 juillet 2024 : 14 juillet (dimanche) et
    /// // aucun autre férié → 5 jours ouvrés.
    /// assert_eq!(fr.business_days_between(Date::new(2024, 7, 14), Date::new(2024, 7, 20)), 5);
    /// assert_eq!(fr.business_days_between(Date::new(2024, 7, 20), Date::new(2024, 7, 14)), -5);
    /// assert_eq!(fr.business_days_between(Date::new(2024, 7, 14), Date::new(2024, 7, 14)), 0);
    /// ```
    #[must_use]
    pub fn business_days_between(&self, start: Date, end: Date) -> i64 {
        // Les dates hors plage supportee sont ramenees aux bornes : le
        // calcul reste total et borne (au plus ~918 000 jours).
        let start = clamp_to_supported(start);
        let end = clamp_to_supported(end);
        if start == end {
            return 0;
        }
        if end < start {
            return -self.business_days_between(end, start);
        }
        // 1) Jours de semaine dans l'intervalle (start, end].
        let days = end.to_julian_day() - start.to_julian_day();
        let full_weeks = days / 7;
        let remainder = days % 7;
        let mut weekdays = full_weeks * 5;
        let mut weekday = start.weekday();
        for _ in 0..remainder {
            weekday = weekday.next();
            if !weekday.is_weekend() {
                weekdays += 1;
            }
        }
        // 2) On retire les jours feries tombes un jour de semaine (une seule
        //    fois par date, meme si deux feries partagent la meme date).
        let mut holiday_dates: Vec<Date> = self
            .holidays_between(start, end)
            .into_iter()
            .map(|h| h.date)
            .filter(|d| *d > start && !d.weekday().is_weekend())
            .collect();
        holiday_dates.sort_unstable();
        holiday_dates.dedup();
        weekdays - holiday_dates.len() as i64
    }

    /// Jours fériés observés dans l'intervalle fermé `[start, end]`.
    #[must_use]
    pub fn holidays_between(&self, start: Date, end: Date) -> Vec<Holiday> {
        let start = clamp_to_supported(start);
        let end = clamp_to_supported(end);
        if end < start {
            return Vec::new();
        }
        let mut out = Vec::new();
        for year in start.year..=end.year {
            for holiday in self.holidays(year) {
                if holiday.date >= start && holiday.date <= end {
                    out.push(holiday);
                }
            }
        }
        out.sort_by(|a, b| (a.date, &a.name).cmp(&(b.date, &b.name)));
        out
    }
}

/// Ramene une date dans la plage supportee `[1583-01-01, 4099-12-31]`.
fn clamp_to_supported(date: Date) -> Date {
    let min = Date::new(MIN_YEAR, 1, 1);
    let max = Date::new(MAX_YEAR, 12, 31);
    if date < min {
        min
    } else if date > max {
        max
    } else {
        date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Weekday;

    #[test]
    fn empty_calendar_weekends_only() {
        let cal = HolidayCalendar::empty();
        assert!(cal.rules().is_empty());
        assert_eq!(cal.country(), None);
        assert!(cal.holidays(2024).is_empty());
        // Samedi 6 janvier 2024 → non ouvré, lundi 8 → ouvré.
        assert!(!cal.is_business_day(Date::new(2024, 1, 6)));
        assert!(cal.is_business_day(Date::new(2024, 1, 8)));
        assert_eq!(
            cal.next_business_day(Date::new(2024, 1, 5)),
            Date::new(2024, 1, 8)
        );
        assert_eq!(
            cal.previous_business_day(Date::new(2024, 1, 8)),
            Date::new(2024, 1, 5)
        );
    }

    #[test]
    fn custom_rules() {
        let cal = HolidayCalendar::empty()
            .with_rule(
                "Fermeture annuelle",
                HolidayRule::Fixed { month: 8, day: 15 },
                ObservedRule::None,
            )
            .with_rule(
                "Pont",
                HolidayRule::Fixed { month: 8, day: 16 },
                ObservedRule::None,
            );
        assert_eq!(cal.holidays(2024).len(), 2);
        assert!(cal.is_holiday(Date::new(2024, 8, 15)));
        assert!(!cal.is_business_day(Date::new(2024, 8, 16)));
        // Jeudi 15 août férié → jour ouvré suivant : lundi 19.
        assert_eq!(
            cal.next_business_day(Date::new(2024, 8, 14)),
            Date::new(2024, 8, 19)
        );
    }

    #[test]
    fn business_day_arithmetic() {
        let cal = HolidayCalendar::empty();
        let friday = Date::new(2024, 1, 5);
        assert_eq!(cal.add_business_days(friday, 1), Date::new(2024, 1, 8));
        assert_eq!(cal.add_business_days(friday, 5), Date::new(2024, 1, 12));
        assert_eq!(cal.add_business_days(friday, 0), friday);
        assert_eq!(cal.add_business_days(Date::new(2024, 1, 8), -1), friday);
        assert_eq!(cal.business_days_between(friday, Date::new(2024, 1, 12)), 5);
        assert_eq!(
            cal.business_days_between(Date::new(2024, 1, 12), friday),
            -5
        );
    }

    #[test]
    fn holidays_between_spanning_years() {
        let cal = HolidayCalendar::for_country(Country::France);
        let list = cal.holidays_between(Date::new(2024, 12, 20), Date::new(2025, 1, 6));
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].date, Date::new(2024, 12, 25));
        assert_eq!(list[1].date, Date::new(2025, 1, 1));
        assert!(cal
            .holidays_between(Date::new(2025, 1, 6), Date::new(2024, 1, 1))
            .is_empty());
    }

    #[test]
    fn out_of_range_years() {
        let cal = HolidayCalendar::for_country(Country::France);
        assert!(cal.holidays(1582).is_empty());
        assert!(cal.holidays(4100).is_empty());
        assert!(!cal.is_holiday(Date::new(1500, 1, 1)));
    }

    #[test]
    fn weekday_helpers() {
        assert_eq!(Date::new(2024, 1, 6).weekday(), Weekday::Saturday);
        assert_eq!(Date::new(2024, 1, 7).weekday(), Weekday::Sunday);
        assert_eq!(Date::new(2024, 1, 8).weekday(), Weekday::Monday);
    }
}
