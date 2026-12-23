//! Définitions officielles des jours fériés par pays (v0.1).
//!
//! Périmètre v0.1 : jours fériés **nationaux** (France métropolitaine,
//! Allemagne au niveau fédéral, États-Unis au niveau fédéral, Royaume-Uni
//! Angleterre & Pays de Galles, Espagne au niveau national, Italie,
//! Belgique). Les particularités régionales peuvent être ajoutées via
//! [`HolidayCalendar::with_rule`] ; un exemple complet est fourni avec
//! [`france_alsace_moselle`].

use std::borrow::Cow;
use std::fmt;

use crate::calendar::{HolidayCalendar, HolidayDef};
use crate::date::Weekday;
use crate::rule::{HolidayRule, ObservedRule};

/// Pays disposant d'un calendrier de jours fériés intégré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Country {
    /// France (11 jours fériés nationaux).
    France,
    /// Allemagne (9 jours fériés fédéraux ; les Länder ajoutent des jours).
    Germany,
    /// États-Unis (11 jours fériés fédéraux, avec report *observed*).
    UnitedStates,
    /// Royaume-Uni — Angleterre et Pays de Galles (8 *bank holidays*).
    UnitedKingdom,
    /// Espagne (10 jours fériés nationaux).
    Spain,
    /// Italie (11 jours fériés nationaux).
    Italy,
    /// Belgique (10 jours fériés légaux).
    Belgium,
}

impl Country {
    /// Tous les pays disponibles.
    pub const ALL: [Self; 7] = [
        Self::France,
        Self::Germany,
        Self::UnitedStates,
        Self::UnitedKingdom,
        Self::Spain,
        Self::Italy,
        Self::Belgium,
    ];

    /// Identifiant stable du pays (minuscules, sans espace).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::France => "france",
            Self::Germany => "germany",
            Self::UnitedStates => "united_states",
            Self::UnitedKingdom => "united_kingdom",
            Self::Spain => "spain",
            Self::Italy => "italy",
            Self::Belgium => "belgium",
        }
    }

    /// Code ISO 3166-1 alpha-2.
    #[must_use]
    pub const fn iso_code(self) -> &'static str {
        match self {
            Self::France => "FR",
            Self::Germany => "DE",
            Self::UnitedStates => "US",
            Self::UnitedKingdom => "GB",
            Self::Spain => "ES",
            Self::Italy => "IT",
            Self::Belgium => "BE",
        }
    }

    /// Définitions des jours fériés pour ce pays.
    #[must_use]
    pub fn definitions(self) -> Vec<HolidayDef> {
        match self {
            Self::France => france(),
            Self::Germany => germany(),
            Self::UnitedStates => united_states(),
            Self::UnitedKingdom => united_kingdom(),
            Self::Spain => spain(),
            Self::Italy => italy(),
            Self::Belgium => belgium(),
        }
    }

    /// Calendrier de jours fériés de ce pays.
    #[must_use]
    pub fn holiday_calendar(self) -> HolidayCalendar {
        HolidayCalendar::for_country(self)
    }
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

fn def(name: &'static str, rule: HolidayRule, observed: ObservedRule) -> HolidayDef {
    HolidayDef {
        name: Cow::Borrowed(name),
        rule,
        observed,
    }
}

fn fixed(month: u8, day: u8) -> HolidayRule {
    HolidayRule::Fixed { month, day }
}

fn easter(days: i32) -> HolidayRule {
    HolidayRule::EasterOffset { days }
}

fn nth(month: u8, weekday: Weekday, n: u8) -> HolidayRule {
    HolidayRule::NthWeekday {
        month,
        weekday,
        nth: n,
    }
}

fn last(month: u8, weekday: Weekday) -> HolidayRule {
    HolidayRule::LastWeekday { month, weekday }
}

fn france() -> Vec<HolidayDef> {
    vec![
        def("Jour de l'an", fixed(1, 1), ObservedRule::None),
        def("Lundi de Pâques", easter(1), ObservedRule::None),
        def("Fête du Travail", fixed(5, 1), ObservedRule::None),
        def("Victoire 1945", fixed(5, 8), ObservedRule::None),
        def("Ascension", easter(39), ObservedRule::None),
        def("Lundi de Pentecôte", easter(50), ObservedRule::None),
        def("Fête nationale", fixed(7, 14), ObservedRule::None),
        def("Assomption", fixed(8, 15), ObservedRule::None),
        def("Toussaint", fixed(11, 1), ObservedRule::None),
        def("Armistice 1918", fixed(11, 11), ObservedRule::None),
        def("Noël", fixed(12, 25), ObservedRule::None),
    ]
}

/// France métropolitaine + régime local Alsace-Moselle : ajoute le Vendredi
/// saint et le 26 décembre (Saint-Étienne).
#[must_use]
pub fn france_alsace_moselle() -> HolidayCalendar {
    HolidayCalendar::for_country(Country::France)
        .with_holiday("Vendredi saint", easter(-2))
        .with_holiday("Saint-Étienne", fixed(12, 26))
}

fn germany() -> Vec<HolidayDef> {
    vec![
        def("Neujahr", fixed(1, 1), ObservedRule::None),
        def("Karfreitag", easter(-2), ObservedRule::None),
        def("Ostermontag", easter(1), ObservedRule::None),
        def("Tag der Arbeit", fixed(5, 1), ObservedRule::None),
        def("Christi Himmelfahrt", easter(39), ObservedRule::None),
        def("Pfingstmontag", easter(50), ObservedRule::None),
        def(
            "Tag der Deutschen Einheit",
            fixed(10, 3),
            ObservedRule::None,
        ),
        def("1. Weihnachtstag", fixed(12, 25), ObservedRule::None),
        def("2. Weihnachtstag", fixed(12, 26), ObservedRule::None),
    ]
}

fn united_states() -> Vec<HolidayDef> {
    vec![
        def("New Year's Day", fixed(1, 1), ObservedRule::UsFederal),
        def(
            "Martin Luther King Jr. Day",
            nth(1, Weekday::Monday, 3),
            ObservedRule::None,
        ),
        def(
            "Washington's Birthday",
            nth(2, Weekday::Monday, 3),
            ObservedRule::None,
        ),
        def("Memorial Day", last(5, Weekday::Monday), ObservedRule::None),
        def(
            "Juneteenth National Independence Day",
            fixed(6, 19),
            ObservedRule::UsFederal,
        ),
        def("Independence Day", fixed(7, 4), ObservedRule::UsFederal),
        def("Labor Day", nth(9, Weekday::Monday, 1), ObservedRule::None),
        def(
            "Columbus Day",
            nth(10, Weekday::Monday, 2),
            ObservedRule::None,
        ),
        def("Veterans Day", fixed(11, 11), ObservedRule::UsFederal),
        def(
            "Thanksgiving Day",
            nth(11, Weekday::Thursday, 4),
            ObservedRule::None,
        ),
        def("Christmas Day", fixed(12, 25), ObservedRule::UsFederal),
    ]
}

fn united_kingdom() -> Vec<HolidayDef> {
    vec![
        def("New Year's Day", fixed(1, 1), ObservedRule::NextMonday),
        def("Good Friday", easter(-2), ObservedRule::None),
        def("Easter Monday", easter(1), ObservedRule::None),
        def(
            "Early May Bank Holiday",
            nth(5, Weekday::Monday, 1),
            ObservedRule::None,
        ),
        def(
            "Spring Bank Holiday",
            last(5, Weekday::Monday),
            ObservedRule::None,
        ),
        def(
            "Summer Bank Holiday",
            last(8, Weekday::Monday),
            ObservedRule::None,
        ),
        def(
            "Christmas Day",
            fixed(12, 25),
            ObservedRule::NextFreeWeekday,
        ),
        def("Boxing Day", fixed(12, 26), ObservedRule::NextFreeWeekday),
    ]
}

fn spain() -> Vec<HolidayDef> {
    vec![
        def("Año Nuevo", fixed(1, 1), ObservedRule::None),
        def("Epifanía del Señor", fixed(1, 6), ObservedRule::None),
        def("Viernes Santo", easter(-2), ObservedRule::None),
        def("Fiesta del Trabajo", fixed(5, 1), ObservedRule::None),
        def("Asunción de la Virgen", fixed(8, 15), ObservedRule::None),
        def(
            "Fiesta Nacional de España",
            fixed(10, 12),
            ObservedRule::None,
        ),
        def("Todos los Santos", fixed(11, 1), ObservedRule::None),
        def("Día de la Constitución", fixed(12, 6), ObservedRule::None),
        def("Inmaculada Concepción", fixed(12, 8), ObservedRule::None),
        def("Navidad", fixed(12, 25), ObservedRule::None),
    ]
}

fn italy() -> Vec<HolidayDef> {
    vec![
        def("Capodanno", fixed(1, 1), ObservedRule::None),
        def("Epifania", fixed(1, 6), ObservedRule::None),
        def("Lunedì dell'Angelo", easter(1), ObservedRule::None),
        def("Festa della Liberazione", fixed(4, 25), ObservedRule::None),
        def("Festa dei Lavoratori", fixed(5, 1), ObservedRule::None),
        def("Festa della Repubblica", fixed(6, 2), ObservedRule::None),
        def("Assunzione", fixed(8, 15), ObservedRule::None),
        def("Tutti i Santi", fixed(11, 1), ObservedRule::None),
        def("Immacolata Concezione", fixed(12, 8), ObservedRule::None),
        def("Natale", fixed(12, 25), ObservedRule::None),
        def("Santo Stefano", fixed(12, 26), ObservedRule::None),
    ]
}

fn belgium() -> Vec<HolidayDef> {
    vec![
        def("Nouvel An / Nieuwjaar", fixed(1, 1), ObservedRule::None),
        def(
            "Lundi de Pâques / Paasmaandag",
            easter(1),
            ObservedRule::None,
        ),
        def(
            "Fête du Travail / Dag van de Arbeid",
            fixed(5, 1),
            ObservedRule::None,
        ),
        def("Ascension / Hemelvaart", easter(39), ObservedRule::None),
        def(
            "Lundi de Pentecôte / Pinkstermaandag",
            easter(50),
            ObservedRule::None,
        ),
        def(
            "Fête nationale / Nationale feestdag",
            fixed(7, 21),
            ObservedRule::None,
        ),
        def(
            "Assomption / O.-L.-V.-Hemelvaart",
            fixed(8, 15),
            ObservedRule::None,
        ),
        def(
            "Toussaint / Allerheiligen",
            fixed(11, 1),
            ObservedRule::None,
        ),
        def(
            "Armistice / Wapenstilstand",
            fixed(11, 11),
            ObservedRule::None,
        ),
        def("Noël / Kerstmis", fixed(12, 25), ObservedRule::None),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countries_metadata() {
        for country in Country::ALL {
            assert!(!country.name().is_empty());
            assert_eq!(country.iso_code().len(), 2);
            assert_eq!(country.to_string(), country.name());
            let cal = country.holiday_calendar();
            assert_eq!(cal.country(), Some(country));
            assert!(!cal.rules().is_empty());
            // Au moins 8 fériés par an, et aucun nom vide.
            let holidays = cal.holidays(2024);
            assert!(holidays.len() >= 8, "{country} : {}", holidays.len());
            for h in holidays {
                assert!(!h.name.is_empty());
            }
        }
    }

    #[test]
    fn alsace_moselle_has_13_holidays() {
        let cal = france_alsace_moselle();
        let holidays = cal.holidays(2024);
        assert_eq!(holidays.len(), 13);
        assert!(cal.is_holiday(crate::date::Date::new(2024, 3, 29))); // Vendredi saint
        assert!(cal.is_holiday(crate::date::Date::new(2024, 12, 26)));
    }
}
