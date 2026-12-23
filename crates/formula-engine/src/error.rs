//! Erreurs Excel (valeurs) et erreurs de compilation (lexer / parseur).

use core::fmt;

/// Erreur Excel, telle qu'elle apparaît dans une cellule.
///
/// Une erreur Excel est une **valeur** : elle se propage dans les calculs et
/// peut être interceptée par `IFERROR` / `ISERROR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ExcelError {
    /// `#NULL!` — intersection de plages vide.
    Null,
    /// `#DIV/0!` — division par zéro.
    Div0,
    /// `#VALUE!` — type d'argument incorrect.
    Value,
    /// `#REF!` — référence invalide.
    Ref,
    /// `#NAME?` — nom ou fonction inconnu.
    Name,
    /// `#NUM!` — résultat numérique invalide (débordement, racine négative…).
    Num,
    /// `#N/A` — valeur indisponible (recherche infructueuse).
    Na,
}

impl ExcelError {
    /// Représentation textuelle Excel (`#DIV/0!`, …).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Null => "#NULL!",
            Self::Div0 => "#DIV/0!",
            Self::Value => "#VALUE!",
            Self::Ref => "#REF!",
            Self::Name => "#NAME?",
            Self::Num => "#NUM!",
            Self::Na => "#N/A",
        }
    }

    /// Analyse une erreur Excel à partir de son texte (insensible à la casse).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_uppercase().as_str() {
            "#NULL!" => Some(Self::Null),
            "#DIV/0!" => Some(Self::Div0),
            "#VALUE!" => Some(Self::Value),
            "#REF!" => Some(Self::Ref),
            "#NAME?" => Some(Self::Name),
            "#NUM!" => Some(Self::Num),
            "#N/A" => Some(Self::Na),
            _ => None,
        }
    }
}

impl fmt::Display for ExcelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::error::Error for ExcelError {}

/// Erreur de lexage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    /// Position (en octets) dans la formule.
    pub position: usize,
    /// Description de l'erreur.
    pub message: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "erreur lexicale à la position {} : {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for LexError {}

/// Erreur de syntaxe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Position (en octets) dans la formule.
    pub position: usize,
    /// Description de l'erreur.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "erreur de syntaxe à la position {} : {}",
            self.position, self.message
        )
    }
}

impl std::error::Error for ParseError {}

/// Erreur de compilation d'une formule (lexage ou syntaxe).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormulaError {
    /// Erreur lexicale.
    Lex(LexError),
    /// Erreur de syntaxe.
    Parse(ParseError),
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lex(e) => e.fmt(f),
            Self::Parse(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for FormulaError {}

impl From<LexError> for FormulaError {
    fn from(e: LexError) -> Self {
        Self::Lex(e)
    }
}

impl From<ParseError> for FormulaError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}
