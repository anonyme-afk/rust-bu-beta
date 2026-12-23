# feria

Jours fériés, jours ouvrés et calendriers d'entreprise multi-pays, pilotés par
des règles déclaratives. Aucune dépendance obligatoire, `serde` optionnel,
`#![forbid(unsafe_code)]`.

## Pourquoi `feria` ?

L'audit crates.io de décembre 2026 montre qu'il n'existe pas d'équivalent
Rust mature du paquet Python `holidays` : `holidays` 0.1.0 (Japon, 2023),
`public_holidays` 0.0.0, `spatie-holidays` (68 téléchargements),
`business-calendar` 0.3.0 (242 téléchargements), `fasti` 0.3.1
(875 téléchargements). `feria` fournit un moteur de règles complet et des
calendriers vérifiés par des tests de référence.

## Fonctionnalités

- **Règles déclaratives** : date fixe, offset de Pâques (Vendredi saint,
  lundi de Pâques, Ascension, Pentecôte, Fête-Dieu…), n-ième ou dernier jour
  de semaine du mois, jour de semaine au plus tôt / au plus tard.
- **Reports** : aucun, lundi suivant, vendredi précédent, règle fédérale
  américaine (samedi → vendredi, dimanche → lundi), jour de semaine libre
  suivant avec résolution des collisions (substitute days britanniques).
- **7 pays** : France (11 fériés), Allemagne (9 fédéraux), États-Unis
  (11 fédéraux), Royaume-Uni — Angleterre & Pays de Galles (8 bank
  holidays), Espagne (10), Italie (11), Belgique (10).
- **France Alsace-Moselle** : `france_alsace_moselle()` (Vendredi saint et
  Saint-Étienne en plus).
- **Jours ouvrés** : `is_business_day`, `next_business_day`,
  `previous_business_day`, `add_business_days`, `business_days_between`,
  `holidays_between`.
- **Calendriers personnalisés** : fermetures d'entreprise, ponts, jours
  régionaux via `with_rule`.
- **Plage** : 1583 à 4099 (garantie de l'algorithme de Pâques grégorienne).

## Installation

```toml
[dependencies]
feria = "0.1"
# avec sérialisation :
# feria = { version = "0.1", features = ["serde"] }
```

## Exemples

```rust
use feria::{Country, Date, HolidayCalendar, HolidayRule, ObservedRule};

let fr = HolidayCalendar::for_country(Country::France);
assert_eq!(fr.holidays(2024).len(), 11);
assert!(fr.is_holiday(Date::new(2024, 7, 14))); // dimanche, pas de report en France

// Pont de l'Ascension 2024
assert_eq!(fr.next_business_day(Date::new(2024, 5, 8)), Date::new(2024, 5, 10));

// Ajout de jours ouvrés
assert_eq!(fr.add_business_days(Date::new(2024, 7, 1), 10), Date::new(2024, 7, 15));
assert_eq!(fr.business_days_between(Date::new(2024, 7, 1), Date::new(2024, 7, 15)), 10);

// Calendrier d'entreprise
let company = fr.with_rule(
    "Fermeture estivale",
    HolidayRule::Fixed { month: 8, day: 16 },
    ObservedRule::None,
);
assert!(!company.is_business_day(Date::new(2024, 8, 16)));
```

Reports américains et britanniques :

```rust
use feria::{Country, Date, HolidayCalendar};

let us = Country::UnitedStates.holiday_calendar();
// 1er janvier 2022 (samedi) est observé le vendredi 31 décembre 2021.
assert!(us.is_holiday(Date::new(2021, 12, 31)));
assert!(!us.is_holiday(Date::new(2022, 1, 1)));

let uk = Country::UnitedKingdom.holiday_calendar();
// 2021 : Noël samedi → lundi 27 ; Boxing Day dimanche → mardi 28.
assert!(uk.is_holiday(Date::new(2021, 12, 27)));
assert!(uk.is_holiday(Date::new(2021, 12, 28)));
```

## Couverture et limites (v0.1.0)

| Pays | Périmètre | Particularités régionales |
|---|---|---|
| France | 11 fériés nationaux | `france_alsace_moselle()` fourni ; autres DROM non inclus |
| Allemagne | 9 fériés fédéraux | Länder non inclus (à ajouter via `with_rule`) |
| États-Unis | 11 fériés fédéraux avec report *observed* | États non inclus |
| Royaume-Uni | Angleterre & Pays de Galles (8 bank holidays) | Écosse et Irlande du Nord non incluses |
| Espagne | 10 fériés nationaux | Communautés autonomes non incluses |
| Italie | 11 fériés nationaux | — |
| Belgique | 10 fériés légaux | — |

Les dates de référence 2024 et 2025 de chaque pays sont vérifiées par les
tests d'intégration (`tests/countries_reference.rs`), ainsi que les cas de
report 2021–2023 (États-Unis, Royaume-Uni).

## Tests et benchmarks

```bash
cargo test -p feria --all-features
cargo bench -p feria
```

## Licence

MIT OR Apache-2.0.
