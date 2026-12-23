# calendrica

Arithmétique et conversion entre calendriers en Rust pur, sans dépendance
obligatoire (`no_std` compatible, `#![forbid(unsafe_code)]`).

## Calendriers supportés

| Calendrier | Variante | Plage d'années |
|---|---|---|
| Grégorien | proleptique | −9999 à 9999 |
| Julien | proleptique | −9999 à 9999 |
| ISO 8601 | année-semaine | 1 à 9999 |
| Hébreu | luni-solaire standard | 1 à 9999 |
| Hégirien | tabulaire (civil) | 1 à 9999 |
| Persan | arithmétique (cycle de 33 ans) | 1 à 9999 |
| Copte | 12 × 30 + 5/6 jours | 1 à 9999 |
| Éthiopien | 12 × 30 + 5/6 jours | 1 à 9999 |
| Indien national | Saka | 1 à 9999 |
| Républicain français | règle de Romme | 1 à 9999 |

Toutes les conversions passent par le **jour julien** (`JDN`).

## Installation

```toml
[dependencies]
calendrica = "0.1"
```

Options : `serde` (sérialisation), `std` (activée par défaut).

## Exemples

```rust
use calendrica::{Calendar, CalendarDate};

// Grégorien → hégirien tabulaire
let g = CalendarDate::new(Calendar::Gregorian, 2024, 7, 7).unwrap();
let h = g.to_calendar(Calendar::Islamic).unwrap();
assert_eq!((h.date.year, h.date.month, h.date.day), (1446, 1, 1));

// Grégorien → persan
let p = g.to_calendar(Calendar::Persian).unwrap();
println!("{}", p); // 1403-04-17 [persian]

// Arithmétique
let plus_30 = g.add_days(30).unwrap();
assert_eq!(plus_30.date, calendrica::Date::new(2024, 8, 6));
assert_eq!(plus_30.days_since(&g).unwrap(), 30);

// Jour de semaine
assert_eq!(g.weekday().unwrap().name(), "dimanche");
```

Conversion inverse et validation :

```rust
use calendrica::{Calendar, CalendarDate, CalendarError};

assert!(matches!(
    CalendarDate::new(Calendar::Gregorian, 2023, 2, 29),
    Err(CalendarError::InvalidDate { .. })
));

let d = CalendarDate::new(Calendar::Hebrew, 5784, 1, 15).unwrap(); // 15 Nisan 5784
assert_eq!(d.to_calendar(Calendar::Gregorian).unwrap().date,
           calendrica::Date::new(2024, 4, 23));
```

## Conventions

- **Hégirien tabulaire** : cycle de 30 ans (11 années bissextiles), époque
  1ᵉʳ Muharram 1 = 15 juillet 622 (julien). Peut différer de 1 à 2 jours des
  calendriers officiels basés sur l'observation.
- **Persan** : variante arithmétique à cycle de 33 ans, coïncide avec le
  calendrier officiel pour la période moderne.
- **Hébreu** : mois numérotés `1 = Nisan` … `6 = Elul`, `7 = Tishri` (début
  d'année), `12 = Adar` (ou `Adar I`), `13 = Adar II` les années
  embolismiques.
- **ISO 8601** : dans l'API générique `Date`, `month` contient la semaine
  (`1..=53`) et `day` le jour (`1` = lundi … `7` = dimanche).
- **Républicain** : années bissextiles selon la règle de Romme (`year + 1`
  divisible par 4, sauf siècles non divisibles par 400) ; les 5 ou 6 jours
  complémentaires forment le mois 13 « Sansculottides ».

## Tests et benchmarks

```bash
cargo test -p calendrica --all-features
cargo bench -p calendrica
```

Les tests d'intégration vérifient des vecteurs de référence externes
(Python `datetime`, dates de Pâques/Nowruz/Rosh Hashanah connues, réforme
grégorienne de 1582, époques des calendriers) et des propriétés d'aller-retour
sur les 10 calendriers.

## Licence

MIT OR Apache-2.0.
