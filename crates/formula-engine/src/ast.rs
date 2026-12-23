//! Arbre syntaxique abstrait des formules, affichage canonique et
//! extraction des dépendances.

use core::fmt;

use crate::error::ExcelError;

/// Référence de cellule A1 (colonne et ligne 1-based).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CellRef {
    /// Colonne (1 = A, 2 = B, …, 16384 = XFD).
    pub col: u32,
    /// Ligne (1 à 1 048 576).
    pub row: u32,
    /// Colonne absolue (`$A1`).
    pub abs_col: bool,
    /// Ligne absolue (`A$1`).
    pub abs_row: bool,
}

impl CellRef {
    /// Limite Excel du nombre de colonnes (XFD).
    pub const MAX_COL: u32 = 16_384;
    /// Limite Excel du nombre de lignes.
    pub const MAX_ROW: u32 = 1_048_576;

    /// Construit une référence relative.
    #[must_use]
    pub const fn new(col: u32, row: u32) -> Self {
        Self {
            col,
            row,
            abs_col: false,
            abs_row: false,
        }
    }

    /// Analyse une référence de cellule (`A1`, `$B$7`, `AA10`).
    ///
    /// Retourne `None` si le texte n'est pas une référence valide dans les
    /// limites d'Excel.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let mut i = 0;
        let mut abs_col = false;
        if i < bytes.len() && bytes[i] == b'$' {
            abs_col = true;
            i += 1;
        }
        let letters_start = i;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        if i == letters_start || i - letters_start > 3 {
            return None;
        }
        let mut col: u32 = 0;
        for &b in &bytes[letters_start..i] {
            let digit = u32::from(b.to_ascii_uppercase() - b'A') + 1;
            col = col * 26 + digit;
        }
        if col == 0 || col > Self::MAX_COL {
            return None;
        }
        let mut abs_row = false;
        if i < bytes.len() && bytes[i] == b'$' {
            abs_row = true;
            i += 1;
        }
        let digits_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == digits_start || i != bytes.len() {
            return None;
        }
        let row: u32 = text[digits_start..].parse().ok()?;
        if row == 0 || row > Self::MAX_ROW {
            return None;
        }
        Some(Self {
            col,
            row,
            abs_col,
            abs_row,
        })
    }

    /// Représentation A1 (`$A$1`, `B2`…).
    #[must_use]
    pub fn to_a1(self) -> String {
        let mut col_name = String::new();
        let mut c = self.col;
        while c > 0 {
            let rem = ((c - 1) % 26) as u8;
            col_name.insert(0, char::from(b'A' + rem));
            c = (c - 1) / 26;
        }
        format!(
            "{}{}{}{}",
            if self.abs_col { "$" } else { "" },
            col_name,
            if self.abs_row { "$" } else { "" },
            self.row
        )
    }
}

impl fmt::Display for CellRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_a1())
    }
}

/// Référence de cellule éventuellement qualifiée par un nom de feuille.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Reference {
    /// Feuille cible (`None` = feuille courante).
    pub sheet: Option<String>,
    /// Cellule référencée.
    pub cell: CellRef,
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(sheet) = &self.sheet {
            write_sheet_prefix(f, sheet)?;
        }
        write!(f, "{}", self.cell)
    }
}

fn write_sheet_prefix(f: &mut fmt::Formatter<'_>, sheet: &str) -> fmt::Result {
    let simple = !sheet.is_empty()
        && sheet
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    if simple {
        write!(f, "{sheet}!")
    } else {
        write!(f, "'{}'!", sheet.replace('\'', "''"))
    }
}

/// Opérateur unaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnaryOp {
    /// `+x`
    Plus,
    /// `-x`
    Neg,
}

/// Opérateur binaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BinaryOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `^`
    Pow,
    /// `&` (concaténation de texte)
    Concat,
    /// `=`
    Eq,
    /// `<>`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

impl BinaryOp {
    /// Symbole de l'opérateur.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Pow => "^",
            Self::Concat => "&",
            Self::Eq => "=",
            Self::Ne => "<>",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
        }
    }

    /// Précédence (1 = la plus faible).
    #[must_use]
    pub const fn precedence(self) -> u8 {
        match self {
            Self::Eq | Self::Ne | Self::Lt | Self::Le | Self::Gt | Self::Ge => 1,
            Self::Concat => 2,
            Self::Add | Self::Sub => 3,
            Self::Mul | Self::Div => 4,
            Self::Pow => 5,
        }
    }

    /// Vrai pour les opérateurs de comparaison.
    #[must_use]
    pub const fn is_comparison(self) -> bool {
        self.precedence() == 1
    }
}

/// Expression d'une formule.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Expr {
    /// Nombre littéral.
    Number(f64),
    /// Chaîne littérale.
    String(String),
    /// Booléen littéral.
    Bool(bool),
    /// Erreur Excel littérale.
    Error(ExcelError),
    /// Référence de cellule.
    Reference(Reference),
    /// Plage rectangulaire `A1:B2` (feuille optionnelle).
    Range {
        /// Feuille cible.
        sheet: Option<String>,
        /// Coin supérieur gauche (non normalisé).
        start: CellRef,
        /// Coin inférieur droit (non normalisé).
        end: CellRef,
    },
    /// Nom défini.
    Name(String),
    /// Opérateur unaire.
    Unary {
        /// Opérateur.
        op: UnaryOp,
        /// Opérande.
        operand: Box<Expr>,
    },
    /// Opérateur binaire.
    Binary {
        /// Opérateur.
        op: BinaryOp,
        /// Opérande gauche.
        left: Box<Expr>,
        /// Opérande droit.
        right: Box<Expr>,
    },
    /// Opérateur postfixe `%` (division par 100).
    Percent(Box<Expr>),
    /// Appel de fonction.
    Call {
        /// Nom de la fonction (tel qu'écrit dans la formule).
        name: String,
        /// Arguments.
        args: Vec<Expr>,
    },
}

const PREC_UNARY: u8 = 6;
const PREC_POSTFIX: u8 = 7;

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_prec(f, 0)
    }
}

impl Expr {
    fn fmt_prec(&self, f: &mut fmt::Formatter<'_>, min_prec: u8) -> fmt::Result {
        match self {
            Self::Number(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{n}")
                }
            }
            Self::String(s) => write!(f, "\"{}\"", s.replace('"', "\"\"")),
            Self::Bool(b) => f.write_str(if *b { "TRUE" } else { "FALSE" }),
            Self::Error(e) => f.write_str(e.as_str()),
            Self::Reference(r) => write!(f, "{r}"),
            Self::Range { sheet, start, end } => {
                if let Some(sheet) = sheet {
                    write_sheet_prefix(f, sheet)?;
                }
                write!(f, "{start}:{end}")
            }
            Self::Name(name) => f.write_str(name),
            Self::Unary { op, operand } => {
                let wrap = min_prec > PREC_UNARY;
                if wrap {
                    f.write_str("(")?;
                }
                let symbol = match op {
                    UnaryOp::Plus => "+",
                    UnaryOp::Neg => "-",
                };
                f.write_str(symbol)?;
                operand.fmt_prec(f, PREC_UNARY)?;
                if wrap {
                    f.write_str(")")?;
                }
                Ok(())
            }
            Self::Binary { op, left, right } => {
                let prec = op.precedence();
                let wrap = min_prec > prec;
                if wrap {
                    f.write_str("(")?;
                }
                left.fmt_prec(f, prec)?;
                write!(f, "{}", op.symbol())?;
                // Les opérateurs sont associatifs à gauche : le fils droit de
                // même précédence doit être parenthésé.
                right.fmt_prec(f, prec + 1)?;
                if wrap {
                    f.write_str(")")?;
                }
                Ok(())
            }
            Self::Percent(operand) => {
                let wrap = min_prec > PREC_POSTFIX;
                if wrap {
                    f.write_str("(")?;
                }
                operand.fmt_prec(f, PREC_POSTFIX)?;
                f.write_str("%")?;
                if wrap {
                    f.write_str(")")?;
                }
                Ok(())
            }
            Self::Call { name, args } => {
                write!(f, "{}(", name.to_ascii_uppercase())?;
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    arg.fmt_prec(f, 0)?;
                }
                f.write_str(")")
            }
        }
    }
}

/// Dépendance d'une formule.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Dependency {
    /// Cellule unique.
    Cell {
        /// Feuille (nom résolu ou feuille courante).
        sheet: Option<String>,
        /// Colonne 1-based.
        col: u32,
        /// Ligne 1-based.
        row: u32,
    },
    /// Plage rectangulaire normalisée (bornes incluses).
    Range {
        /// Feuille.
        sheet: Option<String>,
        /// Colonne de début.
        start_col: u32,
        /// Ligne de début.
        start_row: u32,
        /// Colonne de fin.
        end_col: u32,
        /// Ligne de fin.
        end_row: u32,
    },
    /// Nom défini (non résolu par le moteur).
    Name(String),
}

impl Expr {
    /// Extrait les dépendances (cellules, plages, noms) de l'expression.
    ///
    /// `current_sheet` est attribué aux références sans qualificateur de
    /// feuille.
    #[must_use]
    pub fn dependencies(&self, current_sheet: Option<&str>) -> Vec<Dependency> {
        let mut out = Vec::new();
        self.collect_dependencies(current_sheet, &mut out);
        out
    }

    fn collect_dependencies(&self, current_sheet: Option<&str>, out: &mut Vec<Dependency>) {
        match self {
            Self::Number(_) | Self::String(_) | Self::Bool(_) | Self::Error(_) => {}
            Self::Reference(r) => out.push(Dependency::Cell {
                sheet: r
                    .sheet
                    .clone()
                    .or_else(|| current_sheet.map(str::to_string)),
                col: r.cell.col,
                row: r.cell.row,
            }),
            Self::Range { sheet, start, end } => out.push(Dependency::Range {
                sheet: sheet.clone().or_else(|| current_sheet.map(str::to_string)),
                start_col: start.col.min(end.col),
                start_row: start.row.min(end.row),
                end_col: start.col.max(end.col),
                end_row: start.row.max(end.row),
            }),
            Self::Name(name) => out.push(Dependency::Name(name.clone())),
            Self::Unary { operand, .. } | Self::Percent(operand) => {
                operand.collect_dependencies(current_sheet, out);
            }
            Self::Binary { left, right, .. } => {
                left.collect_dependencies(current_sheet, out);
                right.collect_dependencies(current_sheet, out);
            }
            Self::Call { args, .. } => {
                for arg in args {
                    arg.collect_dependencies(current_sheet, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cellref_parsing() {
        let a1 = CellRef::parse("A1").unwrap();
        assert_eq!(
            (a1.col, a1.row, a1.abs_col, a1.abs_row),
            (1, 1, false, false)
        );
        let abs = CellRef::parse("$AB$12").unwrap();
        assert_eq!(
            (abs.col, abs.row, abs.abs_col, abs.abs_row),
            (28, 12, true, true)
        );
        assert_eq!(abs.to_a1(), "$AB$12");
        assert_eq!(CellRef::parse("XFD1048576").unwrap().col, 16_384);
        assert_eq!(CellRef::parse("A0"), None);
        assert_eq!(CellRef::parse("XFE1"), None);
        assert_eq!(CellRef::parse("A1048577"), None);
        assert_eq!(CellRef::parse("ABCD1"), None);
        assert_eq!(CellRef::parse("1A"), None);
        assert_eq!(CellRef::parse("A"), None);
        assert_eq!(CellRef::parse("A1:B2"), None);
    }

    #[test]
    fn display_canonical() {
        let expr = Expr::Binary {
            op: BinaryOp::Add,
            left: Box::new(Expr::Number(1.0)),
            right: Box::new(Expr::Binary {
                op: BinaryOp::Mul,
                left: Box::new(Expr::Number(2.0)),
                right: Box::new(Expr::Number(3.0)),
            }),
        };
        assert_eq!(expr.to_string(), "1+2*3");

        let sub = Expr::Binary {
            op: BinaryOp::Sub,
            left: Box::new(Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(Expr::Number(1.0)),
                right: Box::new(Expr::Number(2.0)),
            }),
            right: Box::new(Expr::Number(3.0)),
        };
        assert_eq!(sub.to_string(), "1-2-3");

        let sub_right = Expr::Binary {
            op: BinaryOp::Sub,
            left: Box::new(Expr::Number(1.0)),
            right: Box::new(Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(Expr::Number(2.0)),
                right: Box::new(Expr::Number(3.0)),
            }),
        };
        assert_eq!(sub_right.to_string(), "1-(2-3)");

        let unary = Expr::Unary {
            op: UnaryOp::Neg,
            operand: Box::new(Expr::Binary {
                op: BinaryOp::Pow,
                left: Box::new(Expr::Number(2.0)),
                right: Box::new(Expr::Number(3.0)),
            }),
        };
        assert_eq!(unary.to_string(), "-(2^3)");

        let percent = Expr::Percent(Box::new(Expr::Binary {
            op: BinaryOp::Add,
            left: Box::new(Expr::Number(1.0)),
            right: Box::new(Expr::Number(2.0)),
        }));
        assert_eq!(percent.to_string(), "(1+2)%");

        let call = Expr::Call {
            name: "sum".into(),
            args: vec![Expr::Range {
                sheet: Some("My Sheet".into()),
                start: CellRef::new(1, 1),
                end: CellRef::new(2, 2),
            }],
        };
        assert_eq!(call.to_string(), "SUM('My Sheet'!A1:B2)");
    }

    #[test]
    fn dependencies_extraction() {
        let expr = Expr::Call {
            name: "SUM".into(),
            args: vec![
                Expr::Range {
                    sheet: None,
                    start: CellRef::new(1, 1),
                    end: CellRef::new(3, 4),
                },
                Expr::Reference(Reference {
                    sheet: Some("Data".into()),
                    cell: CellRef::new(2, 2),
                }),
                Expr::Name("TaxRate".into()),
            ],
        };
        let deps = expr.dependencies(Some("Sheet1"));
        assert_eq!(
            deps,
            vec![
                Dependency::Range {
                    sheet: Some("Sheet1".into()),
                    start_col: 1,
                    start_row: 1,
                    end_col: 3,
                    end_row: 4,
                },
                Dependency::Cell {
                    sheet: Some("Data".into()),
                    col: 2,
                    row: 2,
                },
                Dependency::Name("TaxRate".into()),
            ]
        );
    }
}
