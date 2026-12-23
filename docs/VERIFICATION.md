# Rapport de vérification (Phases 4 & durcissement)

> Dernière mise à jour : 23 décembre 2026, après l'audit indépendant et le
> durcissement. Environnement local : Windows (Git Bash), Rust 1.100.1
> (`rustc 1.100.1 (20ddd0171 2026-11-25)`), clang 21.1.6 (toolchain Swift)
> pour les tests C.
>
> Chaque résultat ci-dessous correspond à une commande réellement exécutée.
> Les points non vérifiés sont signalés explicitement (§9).

## 1. Compilation et qualité statique

| Commande | Résultat |
|---|---|
| `cargo build --workspace --all-features` | OK |
| `cargo build -p calendrica --no-default-features` | OK (`no_std`) |
| `cargo fmt --all -- --check` | OK |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | OK, 0 avertissement |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` | OK, 0 avertissement |
| `cargo audit` 0.23.0 (RustSec, 1 689 avis, 52 crates analysés) | 0 vulnérabilité, 0 avertissement |

## 2. Tests automatisés : 204 tests, 0 échec

Commande : `cargo test --workspace --all-features`

| Crate | Unitaires | Intégration | Doctests | Total |
|---|---:|---:|---:|---:|
| `calendrica` | 7 | 32 (`hardening` 13, `reference_vectors` 14, `roundtrip` 5) | 10 | **49** |
| `feria` | 21 | 29 (`hardening` 10, `countries_reference` 9, `business_days` 10) | 9 | **59** |
| `formula-engine` | 39 | 42 (`hardening` 10, `evaluation` 13, `parser_and_ast` 8, `sheet_recalc` 11) | 5 | **86** |
| `feria-capi` | 1 | 4 (`capi`) | 0 | **5** |
| `formula-engine-capi` | 1 | 4 (`capi`) | 0 | **5** |
| **Total** | **69** | **111** | **24** | **204** |

## 3. Durcissement issu de l'audit indépendant

### 3.1. Bugs réels trouvés et corrigés

| Crate | Problème | Correction | Test de non-régression |
|---|---|---|---|
| `calendrica` | Débordement (panic en debug) de `julian_day_to_gregorian(i64::MAX)` et des conversions des 10 calendriers sur JDN extrêmes ; boucles de recherche d'année non bornées | Arithmétique `i128` dans les conversions inverses, garde de plage JDN `[-2 000 000, 6 100 000]`, bornes de boucles | `extreme_julian_days_never_panic`, `calendar_year_boundaries`, `add_days_at_boundaries` |
| `calendrica` | `iso_week::days_in_month` ignorait l'année (semaine 53 acceptée pour une année à 52 semaines) | Vérification via `weeks_in_year` | `iso_week_53_only_in_long_years` |
| `feria` | `Date::from_julian_day` / `add_days` débordaient sur `i64::MIN`/`i64::MAX` | `i128` + saturation | `extreme_dates_never_panic` |
| `feria` | `business_days_between` recalculait les fériés de l'année pour chaque jour (1,52 ms pour 365 jours) | Comptage par jours de semaine + déduction des fériés (O(années)) → **5,54 µs**, ~275× plus rapide | `intervals_are_clamped_to_supported_range`, tests existants |
| `feria` | Intervalles hors plage (an 1 à an 999 999) : boucle de plusieurs millions d'années | Bornage aux bornes supportées (1583–4099) | `intervals_are_clamped_to_supported_range` |
| `formula-engine` | `0^0` retournait `1` au lieu de `#NUM!` ; `POWER(0,-1)` retournait `#NUM!` au lieu de `#DIV/0!` | Sémantique Excel explicite | `excel_edge_cases_power` |
| `formula-engine` | `COMBIN`/`PERMUT` pouvaient boucler des milliards d'itérations (débordement `f64`) ; `LCM` débordait `u64` (panic en debug) ; `REPLACE` débordait `usize` | Sortie anticipée sur non-fini, multiplication vérifiée, addition saturante | `combinatorial_functions_do_not_overflow_or_hang`, `gcd_lcm_and_large_arguments`, `text_functions_with_extreme_arguments` |
| `formula-engine` | `parse_number("1,5")` retournait `15` (virgule retirée sans validation du groupement) | Validation stricte `1,234` / `12,345,678` ; `1,5`, `12,34`, `1,23,456` rejetés | `number_parsing_validates_thousands_separators` |
| `formula-engine` | Le parseur n'avait aucune limite de profondeur : 300 parenthèses provoquaient un débordement de pile (constaté en test) | Limite de profondeur à **64** (limite documentée par Excel), rejet propre | `parser_depth_limit_prevents_stack_overflow` |
| `formula-engine` | La documentation annonçait **95** fonctions alors que **105** sont implémentées | Constante publique `FUNCTIONS` (105 noms triés), documentation corrigée | `function_catalog_is_exactly_the_implemented_set` |

### 3.2. Tests de propriétés et différentiels ajoutés

- `calendrica` : 40 vecteurs différentiels générés par Python (`datetime`,
  `isocalendar`, graine 20261223) ; énumération complète de 8 années pour
  les 10 calendriers ; monotonie sur 3 siècles ; cycles bissextiles
  (7/19 hébreu, 11/30 hégirien, 97/400 grégorien, 100/400 julien) ;
  longueurs d'année hébraïques valides sur 9 999 ans ; Nowruz toujours en
  mars sur 3 000 ans ; 13 tests de bornes et d'entrées invalides.
- `feria` : propriétés sur les 7 pays × 2 517 années (1583–4099) — nombre de
  fériés, tri, appartenance à l'année, noms non vides ; invariants des jours
  ouvrés sur l'année 2024 ; aller-retour `add_business_days` ; reports
  Royaume-Uni 2026/2027 et États-Unis 2026 ; règles personnalisées
  impossibles (29 février, 5ᵉ lundi, mois 13).
- `formula-engine` : catalogue de 105 fonctions vérifié (aucune ne retourne
  `#NAME?`) ; 300 itérations de propriétés arithmétiques comparées à Rust
  (`+ - * /`, `MOD` signe et borne, `QUOTIENT`, comparaisons, `MIN/MAX/ABS`,
  `ROUND` demi-valeur hors de zéro) ; **3 000 expressions AST générées**
  (générateur LCG déterministe) vérifiées en aller-retour
  `Display → parse → AST` et stabilité d'affichage.
- `feria-capi` / `formula-engine-capi` : 10 tests appelant les fonctions
  `extern "C"` (valeurs, textes, booléens, erreurs Excel, position d'erreur
  de syntaxe, cycles, pointeurs nuls, UTF-8 invalide, limites de cellules,
  troncature `snprintf`).

## 4. Benchmarks reproductibles (Criterion, échantillonnage réduit)

Options utilisées : `--warm-up-time 0.2 --measurement-time 0.5
--sample-size 10` (retirer ces options pour les réglages par défaut).

### `calendrica`

| Benchmark | Médiane |
|---|---:|
| `to_julian_day/coptic` | 15,2 ns |
| `to_julian_day/islamic` | 18,6 ns |
| `to_julian_day/gregorian` | 23,8 ns |
| `to_julian_day/iso_week` | 147 ns |
| `to_julian_day/hebrew` | 666 ns |

### `feria` (après optimisation de `business_days_between`)

| Benchmark | Médiane |
|---|---:|
| `holidays_year/france` | 3,70 µs |
| `holidays_year/spain` | 3,49 µs |
| `holidays_year/germany` | 3,92 µs |
| `is_business_day/france` | 4,34 µs |
| `add_business_days_20/france` | 85,5 µs |
| `business_days_between_365/france` | **5,54 µs** (1,52 ms avant) |

### `formula-engine` (inchangé depuis la première mesure)

| Benchmark | Médiane |
|---|---:|
| `parse/simple` | 2,76 µs |
| `parse/nested` | 20,9 µs |
| `evaluate/arithmetic` | 417 ns |
| `evaluate/sum_range` (100 cellules) | 12,1 µs |
| `evaluate/lookup` | 22,5 µs |
| `sheet_recalculate_52_formulas` | 189 µs |

## 5. Préparation de publication (`cargo package`)

| Crate | `cargo package` | Fichiers | Taille compressée | `cargo publish --dry-run` |
|---|---|---|---:|---|
| `calendrica` 0.1.0 | OK (vérifié) | 25 (dont `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`) | 27,1 KiB | OK (« aborting upload due to dry run ») |
| `feria` 0.1.0 | OK (vérifié) | 17 (dont licences + README) | 25,5 KiB | OK |
| `formula-engine` 0.1.0 | OK (vérifié) | 22 (dont licences + README) | 48,8 KiB | OK |
| `feria-capi` 0.1.0 | `publish = false` (dépend du chemin local) | — | — | — |
| `formula-engine-capi` 0.1.0 | `publish = false` (dépend du chemin local) | — | — | — |

Métadonnées vérifiées via `cargo metadata` : licence `MIT OR Apache-2.0`,
dépôt GitHub, 5 mots-clés, catégories crates.io valides, `rust-version = 1.85`,
README présent. Noms vérifiés disponibles sur crates.io (HTTP 404) :
`calendrica`, `feria`, `formula-engine`, `feria-capi`, `formula-engine-capi`.

**Aucune publication n'a été effectuée.**

## 6. Interfaces C (FFI)

| Vérification | Résultat |
|---|---|
| `cargo build -p feria-capi -p formula-engine-capi --release` | OK (`libferia_capi` et `libformula_engine_capi` en cdylib + staticlib) |
| `cargo test -p feria-capi -p formula-engine-capi` | 10 tests réussis |
| Compilation C de `feria-capi/examples/smoke.c` (clang 21, Windows/MSVC) | OK |
| Exécution du binaire C `feria-capi` | `feria-capi smoke: OK` (code de sortie 0) |
| Compilation C de `formula-engine-capi/examples/smoke.c` | OK |
| Exécution du binaire C `formula-engine-capi` | `formula-engine-capi smoke: OK` (code de sortie 0) |

Détails : types opaques, codes de statut négatifs, `catch_unwind` à la
frontière, vérification des pointeurs, convention `snprintf` pour les textes,
en-têtes `include/feria.h` et `include/formula_engine.h`.

## 7. CI GitHub Actions

Workflow `.github/workflows/ci.yml` : `fmt`, `clippy -D warnings`, `test
--all-features --locked`, `doc -D warnings` sur `ubuntu-latest`,
`windows-latest`, `macos-26` ; job `no_std` ; job `Interfaces C (FFI)` ;
job `Audit de sécurité (RustSec)` (permissions `contents: read`,
`checks: write`).

### Historique des exécutions

| Commit | Résultat |
|---|---|
| `302cf1d` | Échec du job RustSec (Cargo.lock non suivi, permission `checks: write` absente) |
| `4f76c6f` | RustSec, Ubuntu, Windows, no_std verts ; macOS annulé (resté en file d'attente) |
| `5dfb14a` | RustSec, Ubuntu, Windows, no_std verts ; macOS annulé (resté en file d'attente) |
| `6f50780` | RustSec, Ubuntu, Windows, no_std, FFI verts ; macOS annulé (resté en file d'attente) |
| `c3d71c6` | `macos-14` : annulation immédiate (image retirée des runners GitHub) |
| `4fbb64b` | `macos-latest` : annulé après ~15 min de file |
| `475259c` | `macos-15-intel` : annulé après ~15 min de file |
| **`bcc5f56`** | **SUCCESS — les 6 jobs verts** : Audit RustSec, Tests (ubuntu-latest), Tests (windows-latest), Tests (macos-26), calendrica no_std, Interfaces C (FFI) |

### Cause exacte de l'échec initial RustSec (corrigée)

Le workflow ne versionnait pas `Cargo.lock` (absent du checkout) et
n'accordait pas `checks: write` au `GITHUB_TOKEN` ; `rustsec/audit-check@v2`
échouait alors. Corrigé dans `4f76c6f` : `Cargo.lock` suivi par Git,
permissions explicites (`contents: read`, `checks: write`), installation de
Rust, génération de secours du lockfile, tests CI en `--locked`. Le job
RustSec est vert sur toutes les exécutions depuis.

### Cause des annulations macOS (contournée)

Le job macOS restait en file d'attente sans runner assigné (`runner_name`
vide, 0 étape exécutée) puis était annulé après ~15 min. `macos-14` est
retiré des images GitHub (annulation en 2 s). Les pools `macos-latest` et
`macos-15-intel` étaient saturés au moment des essais. L'image `macos-26`
(documentée en 2026) a obtenu un runner : le job a démarré puis réussi.

### 7.1. Résultat de l'exécution `bcc5f56` (vérifié via l'API GitHub Actions)

```
RUN completed success bcc5f56
Audit de sécurité (RustSec) completed success
Tests (ubuntu-latest) completed success
Tests (windows-latest) completed success
Tests (macos-26) completed success
calendrica no_std completed success
Interfaces C (FFI) completed success
```

## 8. Compatibilité multiplateforme

- Tests verts localement sous Windows ; la CI exécute la suite sur
  `ubuntu-latest` et `windows-latest` (et `macos-latest` lorsque le runner
  est disponible).
- Aucune API spécifique à une plateforme dans le code des bibliothèques.
- `calendrica` compile sans `std`.

## 9. Limites et points non vérifiés

- Les benchmarks n'ont été mesurés que sur une seule machine Windows.
- Le job macOS utilise `macos-26` (pool disponible) ; les images
  `macos-latest`/`macos-15-intel` étaient saturées lors des essais.
- Les crates FFI ne sont pas publiables tels quels (`publish = false`) tant
  que les crates de base ne sont pas sur crates.io.
- Aucune publication crates.io n'a été faite (autorisation humaine requise).
- `cargo audit` couvre les dépendances de développement ; les bibliothèques
  n'ont aucune dépendance d'exécution obligatoire.
