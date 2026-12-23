# formula-engine

Moteur de formules de tableur **compatible Excel**, en Rust pur, sans
dépendance obligatoire (`serde` optionnel, `#![forbid(unsafe_code)]`).

## Pourquoi `formula-engine` ?

L'audit crates.io de décembre 2026 montre qu'aucun moteur de formules
Excel-compatible n'est mature en Rust : `xlformula_engine` 0.1.18 (mai 2023,
inactif), `ganit-core` 0.4.4 (880 téléchargements), `sheet-engine` 0.1.2
(700 téléchargements), `recalc-engine` 0.1.0 (28 téléchargements),
`teburu-formula` 0.5.0 (parseur seul, 122 téléchargements).

`formula-engine` fournit une chaîne complète : **lexer → parseur → AST →
affichage canonique → évaluateur → 105 fonctions → dépendances → recalcul de
feuille avec tri topologique et détection de cycles**.

## Installation

```toml
[dependencies]
formula-engine = "0.1"
# avec sérialisation :
# formula-engine = { version = "0.1", features = ["serde"] }
```

## Exemples

### Évaluer une formule isolée

```rust
use formula_engine::{evaluate, parse_formula, MapResolver, Value};

let mut resolver = MapResolver::new();
resolver.set_a1("A1", 10.0).set_a1("A2", 20.0);
let expr = parse_formula("=IF(A1<A2, SUM(A1:A2)*2, 0)").unwrap();
assert_eq!(evaluate(&expr, &resolver), Value::Number(60.0));
assert_eq!(expr.to_string(), "IF(A1<A2,SUM(A1:A2)*2,0)");
```

### Recalculer une feuille

```rust
use formula_engine::{Sheet, Value};

let mut sheet = Sheet::new("Facture");
sheet.set_value(1, 1, 3.0);   // A1 : quantité
sheet.set_value(2, 1, 12.5);  // B1 : prix unitaire
sheet.set_formula(3, 1, "=ROUND(A1*B1,2)").unwrap();
sheet.set_formula(3, 2, "=IF(C1>30,C1*5%,0)").unwrap();
sheet.set_formula(3, 3, "=C1-C2").unwrap();
sheet.recalculate().unwrap();
assert_eq!(sheet.get_value(3, 1), Value::Number(37.5));
assert_eq!(sheet.get_value(3, 2), Value::Number(1.875));
assert_eq!(sheet.get_value(3, 3), Value::Number(35.625));
```

### Brancher sa propre source de données

```rust
use formula_engine::{evaluate, parse_formula, Resolver, Value};

struct MyData;
impl Resolver for MyData {
    fn cell(&self, sheet: Option<&str>, col: u32, row: u32) -> Value {
        match (sheet, col, row) {
            (None, 1, 1) => Value::Number(42.0),
            (Some("Ventes"), 1, 1) => Value::Number(1000.0),
            _ => Value::Empty,
        }
    }
}
let expr = parse_formula("A1 + Ventes!A1").unwrap();
assert_eq!(evaluate(&expr, &MyData), Value::Number(1042.0));
```

## Architecture

| Module | Rôle |
|---|---|
| `lexer` | Jetons : nombres, chaînes (guillemets doublés), booléens, erreurs Excel, identifiants, noms de feuille entre apostrophes, opérateurs |
| `parser` | Parseur à descente récursive, précédence Excel |
| `ast` | `Expr`, `CellRef`, `Reference`, `Dependency`, affichage canonique |
| `value` | `Value`, coercitions, comparaisons Excel, formatage des nombres |
| `eval` | Évaluation sur un trait `Resolver` |
| `functions` | Bibliothèque de 105 fonctions |
| `sheet` | Feuille en mémoire, dépendances, tri topologique, cycles |

## Sémantique Excel

- **Précédence** : comparaisons < `&` < `+ -` < `* /` < `^` < opposé unaire
  < `%`. Comme dans Excel : `-2^2 = 4`, `2^3^2 = 64` (associatif à gauche),
  `1+2&3 = "33"`.
- **Erreurs** (`#NULL!`, `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`,
  `#N/A`) : ce sont des valeurs qui se propagent ; `IFERROR` / `IFNA` les
  interceptent.
- **Coercitions** : texte numérique → nombre (`"12"`, `"50%"`), booléen → 1/0,
  vide → 0 / `""` / `FALSE` selon le contexte.
- **Comparaisons** : textes insensibles à la casse ; ordre entre types :
  nombre < texte < booléen.
- **Arrondis** : `ROUND` en demi-valeurs hors de zéro (`ROUND(2.5,0)=3`,
  `ROUND(-2.5,0)=-3`, `ROUND(2.675,2)=2.68`), `ROUNDUP`/`ROUNDDOWN` loin de
  zéro, `MOD` de même signe que le diviseur, `INT` = plancher, `TRUNC` vers
  zéro.
- **Paresse** : `IF`, `IFERROR`, `IFNA` n'évaluent que la branche choisie.

## Fonctions (105)

- **Mathématiques (38)** : `ABS`, `SIGN`, `INT`, `TRUNC`, `ROUND`, `ROUNDUP`,
  `ROUNDDOWN`, `MROUND`, `CEILING`, `FLOOR`, `MOD`, `QUOTIENT`, `POWER`,
  `SQRT`, `EXP`, `LN`, `LOG10`, `LOG`, `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`,
  `ATAN`, `ATAN2`, `SINH`, `COSH`, `TANH`, `DEGREES`, `RADIANS`, `PI`,
  `FACT`, `COMBIN`, `PERMUT`, `GCD`, `LCM`, `PRODUCT`, `SUMSQ`.
- **Statistiques (18)** : `SUM`, `AVERAGE`, `COUNT`, `COUNTA`, `COUNTBLANK`,
  `MIN`, `MAX`, `MEDIAN`, `STDEV`, `STDEV.S`, `STDEVP`, `STDEV.P`, `VAR`,
  `VAR.S`, `VARP`, `VAR.P`, `LARGE`, `SMALL`.
- **Logique (11)** : `IF`, `IFERROR`, `IFNA`, `AND`, `OR`, `NOT`, `XOR`,
  `TRUE`, `FALSE`, `IFS`, `SWITCH`.
- **Texte (22)** : `LEN`, `LEFT`, `RIGHT`, `MID`, `FIND`, `SEARCH`,
  `SUBSTITUTE`, `REPLACE`, `UPPER`, `LOWER`, `PROPER`, `TRIM`, `CLEAN`,
  `CONCAT`, `CONCATENATE`, `TEXTJOIN`, `EXACT`, `REPT`, `CHAR`, `CODE`,
  `VALUE`, `T`.
- **Information (9)** : `ISBLANK`, `ISERROR`, `ISERR`, `ISNA`, `ISNUMBER`,
  `ISTEXT`, `ISLOGICAL`, `N`, `NA`.
- **Recherche (7)** : `VLOOKUP`, `HLOOKUP`, `INDEX`, `MATCH`, `CHOOSE`,
  `ROWS`, `COLUMNS`.

## Limites connues (v0.1.0)

- Pas de tableaux constants `{1,2;3,4}`, de références 3D, de colonnes ou
  lignes entières (`A:A`, `1:1`), d'intersection d'espaces.
- Pas de fonctions de date sérielle ni financières (`DATE`, `PMT`, `IRR`…) :
  voir `docs/ROADMAP.md`.
- `FIND` / `SEARCH` n'interprètent pas les caractères génériques (`?`, `*`).
- `INDEX` sans argument de colonne n'accepte que les plages 1×N ou N×1.
- Le classeur de `Sheet` est mono-feuille ; une référence vers une autre
  feuille renvoie `#REF!` (les `Resolver` personnalisés multi-feuilles sont
  supportés par `evaluate` / `evaluate_in`).
- `COUNT` en argument direct accepte les textes numériques ; dans une plage,
  seuls les nombres sont comptés (comportement Excel).

## Tests et benchmarks

```bash
cargo test -p formula-engine --all-features
cargo bench -p formula-engine
```

## Licence

MIT OR Apache-2.0.
