//! Valeurs de cellules et coercitions de types.

use core::cmp::Ordering;
use core::fmt;

use crate::error::ExcelError;

/// Valeur calculée d'une cellule ou d'une expression.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Value {
    /// Nombre (tous les nombres sont des `f64`, comme dans Excel).
    Number(f64),
    /// Texte.
    Text(String),
    /// Booléen.
    Bool(bool),
    /// Erreur Excel.
    Error(ExcelError),
    /// Cellule vide.
    Empty,
}

impl Value {
    /// Construit une valeur numérique.
    #[inline]
    #[must_use]
    pub const fn number(n: f64) -> Self {
        Self::Number(n)
    }

    /// Construit une valeur texte.
    #[inline]
    #[must_use]
    pub fn text(s: impl Into<String>) -> Self {
        Self::Text(s.into())
    }

    /// Vrai si la valeur est une erreur Excel.
    #[inline]
    #[must_use]
    pub const fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }

    /// Erreur contenue, s'il y en a une.
    #[inline]
    #[must_use]
    pub const fn as_error(&self) -> Option<ExcelError> {
        match self {
            Self::Error(e) => Some(*e),
            _ => None,
        }
    }

    /// Vrai pour une cellule vide.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// Coercition numérique (comme Excel dans un contexte arithmétique).
    ///
    /// - nombre → lui-même ;
    /// - booléen → 1 ou 0 ;
    /// - vide → 0 ;
    /// - texte → nombre analysé (`"12"`, `"1.5"`, `"50%"`) sinon `#VALUE!` ;
    /// - erreur → propagée.
    ///
    /// # Errors
    ///
    /// Retourne l'erreur Excel à propager (`#VALUE!` pour un texte non
    /// numérique).
    pub fn as_number(&self) -> Result<f64, ExcelError> {
        match self {
            Self::Number(n) => Ok(*n),
            Self::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Self::Empty => Ok(0.0),
            Self::Error(e) => Err(*e),
            Self::Text(s) => parse_number(s).ok_or(ExcelError::Value),
        }
    }

    /// Coercition texte (comme Excel dans une concaténation).
    ///
    /// # Errors
    ///
    /// Propage l'erreur Excel éventuelle.
    pub fn as_text(&self) -> Result<String, ExcelError> {
        match self {
            Self::Text(s) => Ok(s.clone()),
            Self::Number(n) => Ok(format_number(*n)),
            Self::Bool(b) => Ok(if *b { "TRUE" } else { "FALSE" }.to_string()),
            Self::Empty => Ok(String::new()),
            Self::Error(e) => Err(*e),
        }
    }

    /// Coercition booléenne (contexte logique).
    ///
    /// - booléen → lui-même ;
    /// - nombre → `n != 0` ;
    /// - vide → `false` ;
    /// - texte → `"TRUE"` / `"FALSE"` (insensible à la casse) sinon `#VALUE!` ;
    /// - erreur → propagée.
    ///
    /// # Errors
    ///
    /// Retourne l'erreur Excel à propager.
    pub fn as_bool(&self) -> Result<bool, ExcelError> {
        match self {
            Self::Bool(b) => Ok(*b),
            Self::Number(n) => Ok(*n != 0.0),
            Self::Empty => Ok(false),
            Self::Error(e) => Err(*e),
            Self::Text(s) => match s.trim().to_ascii_uppercase().as_str() {
                "TRUE" => Ok(true),
                "FALSE" => Ok(false),
                _ => Err(ExcelError::Value),
            },
        }
    }
}

/// Formate un nombre comme Excel en format « Général ».
#[must_use]
pub fn format_number(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    // Rust affiche 0.1 + 0.2 comme 0.30000000000000004 ; Excel arrondit à
    // 15 chiffres significatifs. On reproduit ce comportement.
    let formatted = format!("{n:.15e}");
    if let Some((mantissa, exp)) = formatted.split_once('e') {
        let exp: i32 = exp.parse().unwrap_or(0);
        if (-4..=14).contains(&exp) {
            let trimmed = format!("{n:.15}");
            let trimmed = trimmed.trim_end_matches('0').trim_end_matches('.');
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        return format!("{mantissa}E{exp:+}");
    }
    format!("{n}")
}

/// Valide et retire les virgules de milliers d'une partie entière.
/// Accepte `1,234`, `12,345,678`, `+1,000`, `-1,000` ; rejette `1,5`,
/// `12,34`, `,5`, `1,` et `1,,000`.
fn strip_thousands(s: &str) -> Option<String> {
    let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
        ("-", r)
    } else if let Some(r) = s.strip_prefix('+') {
        ("+", r)
    } else {
        ("", s)
    };
    let mut parts = rest.split(',');
    let first = parts.next()?;
    if first.is_empty() || first.len() > 3 || !first.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut out = String::from(sign);
    out.push_str(first);
    let mut groups = 0;
    for part in parts {
        groups += 1;
        if part.len() != 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        out.push_str(part);
    }
    if groups == 0 {
        None
    } else {
        Some(out)
    }
}

/// Analyse un nombre écrit en texte (supporte le signe, l'exposant et le
/// suffixe `%`).
#[must_use]
pub fn parse_number(text: &str) -> Option<f64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    let (body, percent) = match t.strip_suffix('%') {
        Some(rest) => (rest.trim(), true),
        None => (t, false),
    };
    // Virgules de milliers à l'anglo-saxonne : uniquement si le groupement
    // est valide (« 1,234.5 », « 12,345,678 »). « 1,5 » ou « 12,34 » sont
    // rejetés au lieu d'être silencieusement transformés en 15 ou 1234.
    let cleaned: String = if body.contains(',') {
        if let Some((int_part, frac_part)) = body.split_once('.') {
            if frac_part.is_empty()
                || frac_part.contains(',')
                || !frac_part.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let int_clean = strip_thousands(int_part)?;
            format!("{int_clean}.{frac_part}")
        } else {
            strip_thousands(body)?
        }
    } else {
        body.to_string()
    };
    let value: f64 = cleaned.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(if percent { value / 100.0 } else { value })
}

/// Compare deux valeurs selon les règles d'Excel.
///
/// - les erreurs sont propagées ;
/// - une cellule vide est coercée selon le type de l'autre opérande
///   (`0`, `""` ou `FALSE`) ;
/// - les textes sont comparés sans tenir compte de la casse ;
/// - entre types différents, l'ordre Excel est : nombre < texte < booléen.
///
/// # Errors
///
/// Retourne l'erreur Excel contenue dans l'un des opérandes.
pub fn compare_values(a: &Value, b: &Value) -> Result<Ordering, ExcelError> {
    if let Some(e) = a.as_error() {
        return Err(e);
    }
    if let Some(e) = b.as_error() {
        return Err(e);
    }
    let ordering = match (a, b) {
        (Value::Empty, Value::Empty) => Ordering::Equal,
        (Value::Empty, Value::Number(n)) => 0.0_f64.total_cmp(n),
        (Value::Number(n), Value::Empty) => n.total_cmp(&0.0),
        (Value::Empty, Value::Text(s)) => "".to_string().cmp(&s.to_lowercase()),
        (Value::Text(s), Value::Empty) => s.to_lowercase().cmp(&String::new()),
        (Value::Empty, Value::Bool(x)) => false.cmp(x),
        (Value::Bool(x), Value::Empty) => x.cmp(&false),
        (Value::Number(x), Value::Number(y)) => x.total_cmp(y),
        (Value::Text(x), Value::Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        _ => type_rank(a).cmp(&type_rank(b)),
    };
    Ok(ordering)
}

fn type_rank(v: &Value) -> u8 {
    match v {
        Value::Number(_) => 0,
        Value::Text(_) => 1,
        Value::Bool(_) => 2,
        _ => 3,
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => f.write_str(&format_number(*n)),
            Self::Text(s) => f.write_str(s),
            Self::Bool(b) => f.write_str(if *b { "TRUE" } else { "FALSE" }),
            Self::Error(e) => f.write_str(e.as_str()),
            Self::Empty => Ok(()),
        }
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Self::Number(n)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::Text(s.to_string())
    }
}

impl From<ExcelError> for Value {
    fn from(e: ExcelError) -> Self {
        Self::Error(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coercions() {
        assert_eq!(Value::Number(2.5).as_number(), Ok(2.5));
        assert_eq!(Value::Bool(true).as_number(), Ok(1.0));
        assert_eq!(Value::Empty.as_number(), Ok(0.0));
        assert_eq!(Value::Text("12".into()).as_number(), Ok(12.0));
        assert_eq!(Value::Text(" 1.5 ".into()).as_number(), Ok(1.5));
        assert_eq!(Value::Text("50%".into()).as_number(), Ok(0.5));
        assert_eq!(Value::Text("1,234.5".into()).as_number(), Ok(1234.5));
        assert_eq!(
            Value::Text("abc".into()).as_number(),
            Err(ExcelError::Value)
        );
        assert_eq!(
            Value::Error(ExcelError::Div0).as_number(),
            Err(ExcelError::Div0)
        );

        assert_eq!(Value::Number(3.0).as_text(), Ok("3".to_string()));
        assert_eq!(Value::Bool(false).as_text(), Ok("FALSE".to_string()));
        assert_eq!(Value::Empty.as_text(), Ok(String::new()));
        assert_eq!(Value::Number(0.5).as_text(), Ok("0.5".to_string()));

        assert_eq!(Value::Bool(true).as_bool(), Ok(true));
        assert_eq!(Value::Number(0.0).as_bool(), Ok(false));
        assert_eq!(Value::Number(-1.0).as_bool(), Ok(true));
        assert_eq!(Value::Text("true".into()).as_bool(), Ok(true));
        assert_eq!(Value::Text("oui".into()).as_bool(), Err(ExcelError::Value));
        assert_eq!(Value::Empty.as_bool(), Ok(false));
    }

    #[test]
    fn number_formatting() {
        assert_eq!(format_number(3.0), "3");
        assert_eq!(format_number(-2.5), "-2.5");
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(0.1 + 0.2), "0.3");
        assert_eq!(format_number(1.0 / 3.0), "0.333333333333333");
        assert_eq!(format_number(1e20), "1E+20");
        assert_eq!(format_number(1.5e-8), "1.5E-8");
    }

    #[test]
    fn value_display() {
        assert_eq!(Value::Number(42.0).to_string(), "42");
        assert_eq!(Value::Text("abc".into()).to_string(), "abc");
        assert_eq!(Value::Bool(true).to_string(), "TRUE");
        assert_eq!(Value::Error(ExcelError::Na).to_string(), "#N/A");
        assert_eq!(Value::Empty.to_string(), "");
        assert!(Value::Error(ExcelError::Num).is_error());
        assert_eq!(
            Value::Error(ExcelError::Num).as_error(),
            Some(ExcelError::Num)
        );
        assert!(Value::Empty.is_empty());
        assert_eq!(Value::from(1.0), Value::Number(1.0));
        assert_eq!(Value::from("x"), Value::Text("x".into()));
    }
}
