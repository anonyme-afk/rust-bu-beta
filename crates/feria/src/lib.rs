//! # feria
//!
//! Jours fériés, jours ouvrés et calendriers d'entreprise multi-pays, pilotés
//! par des règles déclaratives.
//!
//! ## Pourquoi `feria` ?
//!
//! Les crates existants sont soit mono-pays et anciens (`holidays` 0.1.0,
//! Japon uniquement, 2023), soit embryonnaires (`public_holidays` 0.0.0,
//! `spatie-holidays`, `business-calendar` 0.3.0). `feria` propose un moteur
//! de règles complet (dates fixes, fêtes mobiles relatives à Pâques, nièmes
//! jours de semaine, reports week-end → jour ouvré, résolution des collisions
//! britanniques) et des calendriers officiels pour 7 pays.
//!
//! ## Fonctionnalités
//!
//! - **Moteur de règles** : [`HolidayRule`] (date fixe, offset de Pâques,
//!   n-ième / dernier jour de semaine, jour de semaine avant/après une date)
//!   et [`ObservedRule`] (aucun report, lundi suivant, vendredi précédent,
//!   règle fédérale américaine, jour libre suivant).
//! - **Pays inclus** : France, Allemagne (fédéral), États-Unis (fédéral),
//!   Royaume-Uni (Angleterre & Pays de Galles), Espagne, Italie, Belgique.
//!   Voir [`Country`].
//! - **Jours ouvrés** : [`HolidayCalendar::is_business_day`],
//!   [`HolidayCalendar::next_business_day`],
//!   [`HolidayCalendar::previous_business_day`],
//!   [`HolidayCalendar::add_business_days`],
//!   [`HolidayCalendar::business_days_between`].
//! - **Règles personnalisées** : [`HolidayCalendar::with_rule`] pour les
//!   fermetures d'entreprise, ponts, jours régionaux.
//! - **Aucune dépendance obligatoire** ; `serde` optionnel.
//! - Plage d'années : 1583 à 4099 (garantie de l'algorithme de Pâques
//!   grégorienne).
//!
//! ## Exemple
//!
//! ```
//! use feria::{Country, Date, HolidayCalendar, HolidayRule, ObservedRule};
//!
//! let fr = HolidayCalendar::for_country(Country::France);
//!
//! // 14 juillet 2024 tombe un dimanche : pas de report en France.
//! let holidays = fr.holidays(2024);
//! assert_eq!(holidays.len(), 11);
//! assert!(fr.is_holiday(Date::new(2024, 7, 14)));
//!
//! // Jours ouvrés autour du pont de l'Ascension 2024 (Ascension : 9 mai).
//! let ascension = Date::new(2024, 5, 9);
//! assert!(fr.is_holiday(ascension));
//! assert_eq!(fr.next_business_day(Date::new(2024, 5, 8)), Date::new(2024, 5, 10));
//!
//! // Ajout de jours ouvrés et comptage.
//! let start = Date::new(2024, 7, 1);
//! let later = fr.add_business_days(start, 10);
//! assert_eq!(later, Date::new(2024, 7, 15));
//! assert_eq!(fr.business_days_between(start, later), 10);
//!
//! // Calendrier d'entreprise personnalisé.
//! let company = fr.with_rule(
//!     "Fermeture estivale",
//!     HolidayRule::Fixed { month: 8, day: 16 },
//!     ObservedRule::None,
//! );
//! assert!(!company.is_business_day(Date::new(2024, 8, 16)));
//! ```
//!
//! ## Conventions
//!
//! - Un jour férié est une **date observée** : le report est déjà appliqué
//!   dans [`HolidayCalendar::holidays`]. Pour les États-Unis, le 1ᵉʳ janvier
//!   tombant un samedi est ainsi observé le 31 décembre précédent et
//!   apparaît dans la liste de l'année précédente.
//! - La France métropolitaine ne pratique pas de report : un férié tombant
//!   un week-end n'est pas chômé.
//! - Les jours ouvrés excluent samedi, dimanche et jours fériés du
//!   calendrier.
//! - Les particularités régionales ne sont pas incluses par défaut, sauf
//!   [`france_alsace_moselle`].

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod calendar;
pub mod countries;
pub mod date;
pub mod easter;
pub mod rule;

pub use calendar::{Holiday, HolidayCalendar, HolidayDef};
pub use countries::{france_alsace_moselle, Country};
pub use date::{Date, DateError, Weekday, MAX_YEAR, MIN_YEAR};
pub use easter::easter_sunday;
pub use rule::{HolidayRule, ObservedRule};
