# Rapport de vérification (Phase 4)

> Exécuté le 23 décembre 2026 sur Windows (Git Bash), Rust 1.100.1
> (`rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`).
> Chaque résultat ci-dessous correspond à une commande réellement exécutée ;
> aucune valeur n'est extrapolée.

## 1. Compilation

| Commande | Résultat |
|---|---|
| `cargo build --workspace --all-features` | OK (via les tests et clippy) |
| `cargo build -p calendrica --no-default-features` | OK — build `no_std` vérifié |
| `cargo fmt --all -- --check` | OK après `cargo fmt --all` |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | OK, 0 avertissement |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` | OK, 0 avertissement |

## 2. Tests automatisés (161 tests, tous réussis)

Commande : `cargo test --workspace --all-features`

| Crate | Unitaires | Intégration | Doctests | Total |
|---|---:|---:|---:|---:|
| `calendrica` | 7 | 19 (`reference_vectors` 14, `roundtrip` 5) | 10 | **36** |
| `feria` | 21 | 19 (`countries_reference` 9, `business_days` 10) | 9 | **49** |
| `formula-engine` | 39 | 32 (`parser_and_ast` 8, `evaluation` 13, `sheet_recalc` 11) | 5 | **76** |
| **Total** | **67** | **70** | **24** | **161** |

Tous les tests rapportent `0 failed`.

### Nature des tests d'intégration

- **`calendrica`** : vecteurs de référence externes (jours juliens vérifiés
  avec Python `datetime`, dates ISO 8601 de Python `isocalendar()`, Roch
  Hachana 5784–5786, Pessah 5784, 1 Muharram 1446/1447, Norouz 1399–1405,
  Nouvel An copte et éthiopien 2022–2024, an 1 Saka 2023–2025, an I et
  années bissextiles du calendrier républicain, réforme grégorienne de
  1582) ; tests de propriétés (aller-retour sur 10 calendriers pour ~43 800
  JDN, cohérence des conversions croisées, somme des jours des mois =
  longueur de l'année sur 2 500 ans, cohérence des jours de semaine).
- **`feria`** : listes officielles complètes des jours fériés 2024 et 2025
  pour les 7 pays (nom + date), cas de report 2021–2023 (États-Unis
  *observed*, jours de remplacement britanniques), jours ouvrés, ponts,
  calendriers d'entreprise personnalisés, propriété « ajouter n jours
  ouvrés puis compter = n » sur les 7 pays.
- **`formula-engine`** : stabilité de l'affichage canonique (aller-retour
  parse → print → parse), structure d'arbre pour la précédence Excel,
  dépendances, évaluation de 95 fonctions, sémantique Excel (coercitions,
  comparaisons, arrondis, paresse de `IF`/`IFERROR`), recalcul topologique,
  détection de cycles (direct, auto-référence, via plage), feuille de facture
  réaliste, recherche `INDEX`/`MATCH`/`VLOOKUP`.

## 3. Analyse de vulnérabilités

Outil : `cargo-audit 0.23.0` (binaire officiel RustSec, base
`RustSec/advisory-db`, 1 689 avis chargés).

```
Scanning Cargo.lock for vulnerabilities (50 crate dependencies)
```

Résultat : **0 vulnérabilité**, 0 avertissement *unmaintained*, 0
avertissement *unsound* (code de sortie 0).

Remarque : les trois crates n'ont **aucune dépendance obligatoire** ; les 50
crates analysés sont des dépendances de développement et de benchmark
(`criterion`, `serde`, `serde_json`, `chrono` via `criterion`).

## 4. Benchmarks reproductibles

Commandes exécutées avec un échantillonnage réduit pour un rendu rapide
(`--warm-up-time 0.2 --measurement-time 0.5 --sample-size 10`) ; les
paramètres par défaut de Criterion s'obtiennent en retirant ces options.

### `calendrica` (`cargo bench -p calendrica`)

| Benchmark | Temps médian |
|---|---:|
| `from_julian_day/french_republican` | 22,2 ns |
| `from_julian_day/indian_national` | 64,3 ns |
| `cross_conversion/gregorian_to_french_republican` | 46,1 ns |
| `cross_conversion/gregorian_to_islamic` | 60,3 ns |
| `cross_conversion/gregorian_to_persian` | 66,6 ns |
| `cross_conversion/gregorian_to_hebrew` | 404 ns |
| `add_days_gregorian` | 55,6 ns |
| `weekday_gregorian` | 28,4 ns |

### `feria` (`cargo bench -p feria`)

| Benchmark | Temps médian |
|---|---:|
| `holidays_year/france` | 7,4 µs |
| `holidays_year/germany` | 6,1 µs |
| `holidays_year/spain` | 4,7 µs |
| `holidays_year/italy` | 6,0 µs |
| `holidays_year/belgium` | 5,4 µs |
| `is_business_day/france` | 5,9 µs |
| `add_business_days_20/france` | 130 µs |
| `business_days_between_365/france` | 1,52 ms |

### `formula-engine` (`cargo bench -p formula-engine`)

| Benchmark | Temps médian |
|---|---:|
| `parse/simple` (`=A1+B1*2`) | 2,76 µs |
| `parse/sum_range` | 3,21 µs |
| `parse/nested` | 20,9 µs |
| `evaluate/arithmetic` | 417 ns |
| `evaluate/sum_range` (`SUM(A1:A100)`) | 12,1 µs |
| `evaluate/stats` | 41,6 µs |
| `evaluate/lookup` | 22,5 µs |
| `sheet_recalculate_52_formulas` | 189 µs |

## 5. Compatibilité multiplateforme

- Le code n'utilise que la bibliothèque standard Rust ; aucune API
  spécifique à une plateforme.
- La CI GitHub Actions (`.github/workflows/ci.yml`) exécute `fmt`, `clippy`,
  `test`, `doc` sur `ubuntu-latest`, `windows-latest` et `macos-latest`, plus
  un job `no_std` et un job `cargo audit` (RustSec).
- La CI n'a pas encore été exécutée sur GitHub (le push initial vient d'être
  fait) : ce point est vérifiable dans l'onglet Actions du dépôt.
- Les présents tests ont été exécutés localement sur Windows uniquement.

## 6. Compatibilité C / C++ (FFI) — proposition

Aucune couche FFI n'est incluse en v0.1.0. Si le besoin se confirme, la
stratégie recommandée est un crate séparé par bibliothèque
(`feria-capi`, `formula-engine-capi`) exposant une API C stable :

- types opaques (`typedef struct FeriaCalendar FeriaCalendar;`),
- chaînes UTF-8 avec longueur explicite, codes d'erreur entiers,
- `catch_unwind` à la frontière pour interdire les dérapages de panique en C,
- en-tête généré par `cbindgen`, tests de non-régression via `cargo test`
  et un exemple C compilé avec `cc`.

Cette proposition n'est pas implémentée ; elle figure dans `ROADMAP.md`.

## 7. Limites connues et non-vérifié

- La CI n'a pas encore tourné sur GitHub (voir §5).
- Les benchmarks n'ont été mesurés que sur une seule machine Windows.
- `cargo audit` couvre les dépendances de développement ; les crates
  elles-mêmes n'ont aucune dépendance d'exécution.
- La couverture régionale de `feria` est volontairement partielle en v0.1.0
  (documentée dans le README).
