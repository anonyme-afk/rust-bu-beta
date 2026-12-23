//! # formula-engine
//!
//! Moteur de formules de tableur compatible Excel, en Rust pur, sans
//! dépendance obligatoire.
//!
//! ## Architecture
//!
//! Le crate est organisé en couches indépendantes :
//!
//! 1. [`lexer`] et [`parser`] : texte → jetons → [`Expr`] (AST) ;
//! 2. [`Expr`] : affichage canonique (`Display`) et extraction des
//!    dépendances (`dependencies`) ;
//! 3. [`evaluate`] / [`evaluate_in`] : évaluation d'une expression sur un
//!    [`Resolver`] (source de cellules quelconque) ;
//! 4. [`Sheet`] : feuille en mémoire avec cellules, formules, tri
//!    topologique, détection de références circulaires et recalcul.
//!
//! ## Exemple
//!
//! ```
//! use formula_engine::{evaluate, parse_formula, MapResolver, Value};
//!
//! // Évaluation d'une formule isolée.
//! let mut resolver = MapResolver::new();
//! resolver.set_a1("A1", 10.0).set_a1("A2", 20.0).set_a1("B1", "ok");
//! let expr = parse_formula("=IF(A1<A2, SUM(A1:A2)*2, 0)").unwrap();
//! assert_eq!(evaluate(&expr, &resolver), Value::Number(60.0));
//! assert_eq!(expr.to_string(), "IF(A1<A2,SUM(A1:A2)*2,0)");
//! ```
//!
//! ```
//! use formula_engine::{Sheet, Value};
//!
//! // Recalcul d'une feuille complète.
//! let mut sheet = Sheet::new("Budget");
//! sheet.set_value(1, 1, 1200.0); // A1 : loyer
//! sheet.set_value(1, 2, 300.0);  // A2 : courses
//! sheet.set_formula(1, 3, "=SUM(A1:A2)").unwrap();
//! sheet.set_formula(1, 4, "=ROUND(A3*0.1, 2)").unwrap();
//! sheet.recalculate().unwrap();
//! assert_eq!(sheet.get_value(1, 3), Value::Number(1500.0));
//! assert_eq!(sheet.get_value(1, 4), Value::Number(150.0));
//! ```
//!
//! ## Sémantique Excel
//!
//! - **Précédence** : comparaisons < `&` < `+ -` < `* /` < `^` < opposé
//!   unaire < `%`. Comme dans Excel, `-2^2 = 4` et `^` est associatif à
//!   gauche (`2^3^2 = 64`).
//! - **Erreurs** : `#NULL!`, `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`,
//!   `#NUM!`, `#N/A` sont des valeurs qui se propagent ; `IFERROR` et `IFNA`
//!   les interceptent.
//! - **Coercitions** : texte numérique → nombre (`"12"`, `"50%"`), booléen →
//!   1/0, vide → 0 / `""` / `FALSE` selon le contexte.
//! - **Comparaisons** : textes insensibles à la casse ; ordre entre types :
//!   nombre < texte < booléen.
//! - **Arrondis** : `ROUND` arrondit les demi-valeurs hors de zéro
//!   (`ROUND(2.5,0)=3`, `ROUND(-2.5,0)=-3`) ; `MOD` suit le signe du
//!   diviseur.
//! - **`IF` / `IFERROR` / `IFNA`** sont paresseux : seule la branche choisie
//!   est évaluée.
//!
//! ## Fonctions supportées (105)
//!
//! - **Mathématiques (38)** : `ABS`, `SIGN`, `INT`, `TRUNC`, `ROUND`, `ROUNDUP`,
//!   `ROUNDDOWN`, `MROUND`, `CEILING`, `FLOOR`, `MOD`, `QUOTIENT`, `POWER`,
//!   `SQRT`, `EXP`, `LN`, `LOG10`, `LOG`, `SIN`, `COS`, `TAN`, `ASIN`,
//!   `ACOS`, `ATAN`, `ATAN2`, `SINH`, `COSH`, `TANH`, `DEGREES`, `RADIANS`,
//!   `PI`, `FACT`, `COMBIN`, `PERMUT`, `GCD`, `LCM`, `PRODUCT`, `SUMSQ`.
//! - **Statistiques (18)** : `SUM`, `AVERAGE`, `COUNT`, `COUNTA`, `COUNTBLANK`,
//!   `MIN`, `MAX`, `MEDIAN`, `STDEV`, `STDEV.S`, `STDEVP`, `STDEV.P`, `VAR`,
//!   `VAR.S`, `VARP`, `VAR.P`, `LARGE`, `SMALL`.
//! - **Logique (11)** : `IF`, `IFERROR`, `IFNA`, `AND`, `OR`, `NOT`, `XOR`,
//!   `TRUE`, `FALSE`, `IFS`, `SWITCH`.
//! - **Texte (22)** : `LEN`, `LEFT`, `RIGHT`, `MID`, `FIND`, `SEARCH`, `SUBSTITUTE`,
//!   `REPLACE`, `UPPER`, `LOWER`, `PROPER`, `TRIM`, `CLEAN`, `CONCAT`,
//!   `CONCATENATE`, `TEXTJOIN`, `EXACT`, `REPT`, `CHAR`, `CODE`, `VALUE`, `T`.
//! - **Information (9)** : `ISBLANK`, `ISERROR`, `ISERR`, `ISNA`, `ISNUMBER`,
//!   `ISTEXT`, `ISLOGICAL`, `N`, `NA`.
//! - **Recherche (7)** : `VLOOKUP`, `HLOOKUP`, `INDEX`, `MATCH`, `CHOOSE`,
//!   `ROWS`, `COLUMNS`.
//!
//! ## Limites connues (v0.1.0)
//!
//! - Pas de tableaux constants `{1,2;3,4}`, de références 3D, de colonnes ou
//!   lignes entières (`A:A`, `1:1`), d'intersection d'espaces.
//! - Pas de fonctions de date sérielle ni de fonctions financières
//!   (`DATE`, `PMT`…) : voir `docs/ROADMAP.md`.
//! - `FIND` / `SEARCH` n'interprètent pas les caractères génériques (`?`, `*`).
//! - `INDEX` sans argument de colonne n'accepte que les plages 1×N ou N×1.
//! - Le classeur est mono-feuille ; les références vers une autre feuille
//!   retournent `#REF!` dans [`Sheet`] (mais fonctionnent avec un
//!   [`Resolver`] multi-feuilles personnalisé).
//!
//! ## Fonctionnalité Cargo
//!
//! - `serde` : dérive `Serialize`/`Deserialize` pour les types de données.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod ast;
pub mod error;
pub mod eval;
mod functions;
pub mod lexer;
pub mod parser;
pub mod resolver;
pub mod sheet;
pub mod value;

/// Liste triée des 105 fonctions supportées par le moteur (noms canoniques
/// en majuscules, alias compris : `STDEV`/`STDEV.S`, `CONCAT`/`CONCATENATE`,
/// `VAR`/`VAR.S`, etc.).
///
/// Toute fonction de cette liste est reconnue par l'évaluateur ; un nom
/// absent retourne `#NAME?`.
pub const FUNCTIONS: [&str; 105] = [
    "ABS",
    "ACOS",
    "AND",
    "ASIN",
    "ATAN",
    "ATAN2",
    "AVERAGE",
    "CEILING",
    "CHAR",
    "CHOOSE",
    "CLEAN",
    "CODE",
    "COLUMNS",
    "COMBIN",
    "CONCAT",
    "CONCATENATE",
    "COS",
    "COSH",
    "COUNT",
    "COUNTA",
    "COUNTBLANK",
    "DEGREES",
    "EXACT",
    "EXP",
    "FACT",
    "FALSE",
    "FIND",
    "FLOOR",
    "GCD",
    "HLOOKUP",
    "IF",
    "IFERROR",
    "IFNA",
    "IFS",
    "INDEX",
    "INT",
    "ISBLANK",
    "ISERR",
    "ISERROR",
    "ISLOGICAL",
    "ISNA",
    "ISNUMBER",
    "ISTEXT",
    "LARGE",
    "LCM",
    "LEFT",
    "LEN",
    "LN",
    "LOG",
    "LOG10",
    "LOWER",
    "MATCH",
    "MAX",
    "MEDIAN",
    "MID",
    "MIN",
    "MOD",
    "MROUND",
    "N",
    "NA",
    "NOT",
    "OR",
    "PERMUT",
    "PI",
    "POWER",
    "PRODUCT",
    "PROPER",
    "QUOTIENT",
    "RADIANS",
    "REPLACE",
    "REPT",
    "RIGHT",
    "ROUND",
    "ROUNDDOWN",
    "ROUNDUP",
    "ROWS",
    "SEARCH",
    "SIGN",
    "SIN",
    "SINH",
    "SMALL",
    "SQRT",
    "STDEV",
    "STDEV.P",
    "STDEV.S",
    "STDEVP",
    "SUBSTITUTE",
    "SUM",
    "SUMSQ",
    "SWITCH",
    "T",
    "TAN",
    "TANH",
    "TEXTJOIN",
    "TRIM",
    "TRUE",
    "TRUNC",
    "UPPER",
    "VALUE",
    "VAR",
    "VAR.P",
    "VAR.S",
    "VARP",
    "VLOOKUP",
    "XOR",
];

pub use ast::{BinaryOp, CellRef, Dependency, Expr, Reference, UnaryOp};
pub use error::{ExcelError, FormulaError, LexError, ParseError};
pub use eval::{evaluate, evaluate_in};
pub use lexer::{tokenize, Punct, Token, TokenKind};
pub use parser::parse_formula;
pub use resolver::{MapResolver, Resolver};
pub use sheet::{Cell, CellInput, CellPos, RecalcError, Sheet, SheetError};
pub use value::{compare_values, format_number, parse_number, Value};
