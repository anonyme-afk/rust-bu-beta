//! Formatage des nombres, dans l'esprit du module `humanize.number`.
//!
//! Fonctions : [`intcomma`], [`intword`], [`apnumber`], [`ordinal`],
//! [`fractional`], [`scientific`], [`clamp`], [`metric`].
//!
//! Comportement validé par les vecteurs de référence de `humanize` 4.17.0
//! (tests `tests/reference_vectors.rs`).

use core::fmt;

/// Erreur des fonctions de formatage numérique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NumberError {
    /// La valeur n'est pas un nombre fini (`NaN` ou infini).
    NonFinite,
}

impl core::error::Error for NumberError {}

impl fmt::Display for NumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite => f.write_str("valeur non finie (NaN ou infinie)"),
        }
    }
}

/// Séparateurs de milliers, comme `humanize.intcomma`.
///
/// Accepte tout type affichable comme entier ou décimal via [`IntcommaInput`].
///
/// ```
/// use pyhumanize::intcomma;
///
/// assert_eq!(intcomma(1234567), "1,234,567");
/// assert_eq!(intcomma(0.5), "0.5");
/// assert_eq!(intcomma(-12345), "-12,345");
/// ```
#[must_use]
pub fn intcomma(value: impl IntcommaInput) -> String {
    value.intcomma()
}

/// Types acceptés par [`intcomma`] : entiers et flottants.
pub trait IntcommaInput {
    /// Applique le formatage avec séparateurs de milliers.
    fn intcomma(self) -> String;
}

macro_rules! impl_intcomma_signed {
    ($($t:ty),*) => {$(
        impl IntcommaInput for $t {
            fn intcomma(self) -> String {
                let neg = self < 0;
                let digits = self.unsigned_abs().to_string();
                let grouped = group_thousands(&digits);
                if neg {
                    format!("-{grouped}")
                } else {
                    grouped
                }
            }
        }
    )*};
}

macro_rules! impl_intcomma_unsigned {
    ($($t:ty),*) => {$(
        impl IntcommaInput for $t {
            fn intcomma(self) -> String {
                let digits = self.to_string();
                group_thousands(&digits)
            }
        }
    )*};
}

impl_intcomma_signed!(i8, i16, i32, i64, i128, isize);
impl_intcomma_unsigned!(u8, u16, u32, u64, u128, usize);

impl IntcommaInput for f32 {
    fn intcomma(self) -> String {
        intcomma_f64(f64::from(self))
    }
}

impl IntcommaInput for f64 {
    fn intcomma(self) -> String {
        intcomma_f64(self)
    }
}

fn intcomma_f64(value: f64) -> String {
    // Rust imprime 1e18 en notation scientifique ; Python aussi pour les
    // grands flottants. On suit la représentation Python : str(float).
    let fraction_explicit = value.fract() == 0.0;
    let text = python_float_repr(value);
    let (sign, rest) = if let Some(rest) = text.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", &text[..])
    };
    // Partie exponentielle intacte ; on groupe uniquement la mantisse.
    let (mantissa, exponent) = match rest.split_once('e') {
        Some((m, e)) => (m, Some(e)),
        None => (rest, None),
    };
    let (int_part, frac_part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let grouped = group_thousands(int_part);
    let mut out = String::from(sign);
    out.push_str(&grouped);
    if !frac_part.is_empty() {
        out.push('.');
        out.push_str(frac_part);
    } else if fraction_explicit && exponent.is_none() {
        out.push_str(".0");
    }
    if let Some(e) = exponent {
        out.push('e');
        out.push_str(e);
    }
    out
}

/// Représentation textuelle d'un flottant la plus proche de `str(float)` de
/// Python : notation décimale jusqu'à 1e16, puis scientifique.
fn python_float_repr(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0".to_string()
        } else {
            "0.0".to_string()
        };
    }
    let abs = value.abs();
    if (1e-4..1e16).contains(&abs) {
        // Rust imprime le plus court round-trip : identique à Python.
        format!("{value}")
    } else {
        // Python : 1.5e+18 → "1.5e+18" ; Rust : "1.5e18". On aligne le signe.
        let rust = format!("{value:e}");
        match rust.split_once('e') {
            Some((m, e)) if e.starts_with('-') => format!("{m}e{e}"),
            Some((m, e)) => format!("{m}e+{}", e.trim_start_matches('+')),
            None => rust,
        }
    }
}

/// Insère des virgules tous les trois chiffres depuis la droite.
fn group_thousands(digits: &str) -> String {
    if digits.len() <= 3 {
        return digits.to_string();
    }
    let bytes = digits.as_bytes();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    let first = bytes.len() % 3;
    if first > 0 {
        out.push_str(&digits[..first]);
        out.push(',');
    }
    for (i, chunk) in bytes[first..].chunks(3).enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(core::str::from_utf8(chunk).unwrap_or(""));
    }
    out
}

/// Grands nombres en mots (thousand, million, billion, …), comme
/// `humanize.intword`.
///
/// En dessous de 1 000, le nombre est rendu tel quel ; au-delà de
/// 1 000 000 000 000 000 000 000 000 000 000 (10³⁰), la valeur est rendue
/// en notation scientifique (comportement Python).
///
/// ```
/// use pyhumanize::intword;
///
/// assert_eq!(intword(1500.0).unwrap(), "1.5 thousand");
/// assert_eq!(intword(1_500_000.0).unwrap(), "1.5 million");
/// assert_eq!(intword(999.0).unwrap(), "999");
/// ```
///
/// # Erreurs
///
/// Retourne [`NumberError::NonFinite`] pour `NaN` ou l'infini.
pub fn intword(value: impl Into<f64>) -> Result<String, NumberError> {
    let value = value.into();
    if !value.is_finite() {
        return Err(NumberError::NonFinite);
    }
    // Table de humanize 4.17.0 (number.py) : puissances et noms.
    const POWERS: [f64; 12] = [
        1e3, 1e6, 1e9, 1e12, 1e15, 1e18, 1e21, 1e24, 1e27, 1e30, 1e33, 1e100,
    ];
    const NAMES: [&str; 12] = [
        "thousand",
        "million",
        "billion",
        "trillion",
        "quadrillion",
        "quintillion",
        "sextillion",
        "septillion",
        "octillion",
        "nonillion",
        "decillion",
        "googol",
    ];
    let truncated = value.trunc();
    let negative = truncated < 0.0;
    let abs = truncated.abs();
    let prefix = if negative { "-" } else { "" };
    if abs < POWERS[0] {
        return Ok(format!("{prefix}{}", abs as u64));
    }
    // bisect_right : plus petit indice tel que POWERS[i] > abs, moins 1.
    let mut ordinal = POWERS.iter().position(|&p| p > abs).unwrap_or(POWERS.len());
    let largest = ordinal == POWERS.len();
    ordinal -= 1;
    let power = POWERS[ordinal];
    let chopped = abs / power;
    let mut rounded = format!("{chopped:.1}").parse::<f64>().unwrap_or(chopped);
    if !largest && rounded == (POWERS[ordinal + 1] / power) {
        ordinal += 1;
        rounded = 1.0;
    }
    let unit = NAMES[ordinal];
    Ok(format!("{prefix}{rounded:.1} {unit}"))
}

/// Entiers de 0 à 9 en lettres (style Associated Press), comme
/// `humanize.apnumber`. Les autres valeurs sont rendues telles quelles.
///
/// ```
/// use pyhumanize::apnumber;
///
/// assert_eq!(apnumber(0), "zero");
/// assert_eq!(apnumber(7), "seven");
/// assert_eq!(apnumber(10), "10");
/// assert_eq!(apnumber(-1), "-1");
/// ```
#[must_use]
pub fn apnumber(value: i64) -> String {
    const WORDS: [&str; 10] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    match value {
        0..=9 => WORDS[value as usize].to_string(),
        _ => value.to_string(),
    }
}

/// Suffixe ordinal anglais (`1st`, `2nd`, `3rd`, `4th`), comme
/// `humanize.ordinal`. La partie entière est utilisée.
///
/// ```
/// use pyhumanize::ordinal;
///
/// assert_eq!(ordinal(1), "1st");
/// assert_eq!(ordinal(11), "11th");
/// assert_eq!(ordinal(113), "113th");
/// assert_eq!(ordinal(7.5), "7th");
/// ```
#[must_use]
pub fn ordinal(value: impl Into<f64>) -> String {
    let value = value.into();
    let n = value.trunc() as i128;
    let suffix = match (n % 100).abs() {
        11..=13 => "th",
        _ => match (n % 10).abs() {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{n}{suffix}")
}

/// Représentation fractionnaire d'un nombre, comme `humanize.fractional`
/// (`Fraction(x).limit_denominator(1000)` de Python).
///
/// ```
/// use pyhumanize::fractional;
///
/// assert_eq!(fractional(0.5), "1/2");
/// assert_eq!(fractional(1.5), "1 1/2");
/// assert_eq!(fractional(0.3), "3/10");
/// assert_eq!(fractional(1.0 / 3.0), "1/3");
/// assert_eq!(fractional(0.0), "0");
/// ```
#[must_use]
pub fn fractional(value: f64) -> String {
    if !value.is_finite() {
        return format!("{value}");
    }
    let whole = value.trunc();
    let frac = (value - whole).abs();
    let (num, den) = limit_denominator_1000(frac);
    if den == 1 {
        let total = whole + (num as f64) * if value < 0.0 { -1.0 } else { 1.0 };
        return format!("{}", total.round() as i64);
    }
    let sign = if value < 0.0 { "-" } else { "" };
    if whole == 0.0 {
        format!("{sign}{num}/{den}")
    } else {
        format!("{sign}{} {num}/{den}", whole.abs() as i64)
    }
}

/// Meilleure fraction `p/q` approchant `x` (0 ≤ x < 1) avec `q <= 1000`,
/// comme `fractions.Fraction(x).limit_denominator(1000)` de Python
/// (algorithme des fractions continues).
#[must_use]
pub fn limit_denominator_1000(x: f64) -> (u64, u64) {
    if x <= 0.0 {
        return (0, 1);
    }
    if x >= 1.0 {
        let whole = x.floor();
        let (n, d) = limit_denominator_1000(x - whole);
        return ((whole as u64) * d + n, d);
    }
    // Fractions continues : p[-2]=0, p[-1]=1, q[-2]=1, q[-1]=0.
    let mut p0: u64 = 0;
    let mut p1: u64 = 1;
    let mut q0: u64 = 1;
    let mut q1: u64 = 0;
    let mut cur = x;
    loop {
        let a = cur.floor() as u64;
        let p2 = a.saturating_mul(p1).saturating_add(p0);
        let q2 = a.saturating_mul(q1).saturating_add(q0);
        if q2 > 1000 {
            break;
        }
        p0 = p1;
        p1 = p2;
        q0 = q1;
        q1 = q2;
        let frac = cur - a as f64;
        if frac < 1e-15 {
            return (p1, q1);
        }
        cur = 1.0 / frac;
    }
    // Deux candidats : la meilleure borne atteinte (p1/q1) et la borne
    // complétée au dénominateur maximal (p0 + k*p1)/(q0 + k*q1).
    let k = (1000 - q0) / q1;
    let bound_p = p0 + k * p1;
    let bound_q = q0 + k * q1;
    let err1 = (p1 as f64 / q1 as f64 - x).abs();
    let err2 = (bound_p as f64 / bound_q as f64 - x).abs();
    if err2 < err1 {
        (bound_p, bound_q)
    } else {
        (p1, q1)
    }
}

/// Notation scientifique avec exposant en exposants Unicode, comme
/// `humanize.scientific`.
///
/// ```
/// use pyhumanize::scientific;
///
/// assert_eq!(scientific(1000.0).unwrap(), "1.00 x 10³");
/// assert_eq!(scientific(6.02e23).unwrap(), "6.02 x 10²³");
/// assert_eq!(scientific(0.1).unwrap(), "1.00 x 10⁻¹");
/// ```
///
/// # Erreurs
///
/// Retourne [`NumberError::NonFinite`] pour `NaN` ou l'infini.
pub fn scientific(value: impl Into<f64>) -> Result<String, NumberError> {
    let value = value.into();
    if !value.is_finite() {
        return Err(NumberError::NonFinite);
    }
    let mantissa_exp = format!("{value:.2e}");
    let (mantissa, exp) = mantissa_exp
        .split_once("e")
        .unwrap_or((mantissa_exp.as_str(), "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    Ok(format!("{mantissa} x 10{}", superscript(exp)))
}

/// Convertit un entier en exposants Unicode (`10³`, `10⁻¹`).
#[must_use]
pub fn superscript(value: i32) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let negative = value < 0;
    let mut digits = String::new();
    let mut n = value.unsigned_abs();
    if n == 0 {
        digits.push('⁰');
    }
    while n > 0 {
        digits.insert(0, DIGITS[(n % 10) as usize]);
        n /= 10;
    }
    if negative {
        digits.insert(0, '⁻');
    }
    digits
}

/// Limite l'affichage d'un nombre entre un plancher et un plafond, avec
/// préfixes `<` / `>`, comme `humanize.clamp`.
///
/// ```
/// use pyhumanize::clamp;
///
/// assert_eq!(clamp(123.456, None, None, "{:}"), "123.456");
/// assert_eq!(clamp(0.0001, Some(0.01), None, "{:}"), "<0.01");
/// assert_eq!(clamp(5.0, None, Some(1.0), "{:}"), ">1");
/// ```
#[must_use]
pub fn clamp(value: f64, floor: Option<f64>, ceil: Option<f64>, format: &str) -> String {
    let rendered = |v: f64| -> String {
        // Formats supportés : {:}, {:.N}, {:.N%}.
        if let Some(rest) = format.strip_prefix("{:.") {
            if let Some(pct) = rest.strip_suffix("%}") {
                let digits: usize = pct.parse().unwrap_or(2);
                return format!("{:.1$}", v * 100.0, digits) + "%";
            }
            if let Some(digits) = rest.strip_suffix('}') {
                let digits: usize = digits.parse().unwrap_or(2);
                return format!("{v:.digits$}");
            }
        }
        python_float_repr(v)
    };
    if let Some(ceil) = ceil {
        if value > ceil {
            return format!(">{}", rendered(ceil));
        }
    }
    if let Some(floor) = floor {
        if value < floor {
            return format!("<{}", rendered(floor));
        }
    }
    rendered(value)
}

/// Préfixes SI (k, M, G, T, P, E, Z, Y, R, Q et sous-unités m, μ, n, p, f,
/// a, z, y, r, q), comme `humanize.metric` (humanize 4.17.0).
///
/// ```
/// use pyhumanize::metric;
///
/// assert_eq!(metric(1500.0), "1.50 k");
/// assert_eq!(metric(0.0001), "100 μ");
/// assert_eq!(metric(1e12), "1.00 T");
/// assert_eq!(metric(0.0), "0.00");
/// ```
#[must_use]
pub fn metric(value: impl Into<f64>) -> String {
    metric_precision(value.into(), 3)
}

/// [`metric`] avec un nombre de chiffres significatifs (défaut : 3).
#[must_use]
pub fn metric_precision(value: f64, precision: i32) -> String {
    if !value.is_finite() {
        return format!("{value}");
    }
    let precision = precision.max(1);
    let mut exponent = if value == 0.0 {
        0
    } else {
        value.abs().log10().floor() as i32
    };
    if !(-30..33).contains(&exponent) {
        return scientific(value).unwrap_or_else(|_| "NaN".to_string());
    }
    let old_bucket = exponent.div_euclid(3) * 3;
    let mut value = value / 10_f64.powi(old_bucket);
    let mut digits = (precision - exponent.rem_euclid(3) - 1).max(0) as usize;
    // Retenue d'arrondi (9.999 -> 10.0) : on monte d'un cran l'exposant.
    let threshold = 10_f64.powi(exponent.rem_euclid(3) + 1);
    let factor = 10_f64.powi(digits as i32);
    let rounded = (value.abs() * factor).round() / factor;
    if exponent < 30 && rounded >= threshold {
        exponent += 1;
        let new_bucket = exponent.div_euclid(3) * 3;
        value /= 10_f64.powi(new_bucket - old_bucket);
        digits = (precision - exponent.rem_euclid(3) - 1).max(0) as usize;
    }
    const BIG: [char; 10] = ['k', 'M', 'G', 'T', 'P', 'E', 'Z', 'Y', 'R', 'Q'];
    const SMALL: [char; 10] = ['m', 'μ', 'n', 'p', 'f', 'a', 'z', 'y', 'r', 'q'];
    let ordinal = if exponent >= 3 {
        let idx = (exponent / 3 - 1).clamp(0, 9) as usize;
        BIG[idx]
    } else if exponent < 0 {
        let idx = ((-exponent - 1) / 3).clamp(0, 9) as usize;
        SMALL[idx]
    } else {
        '\0'
    };
    let rendered = format!("{value:.digits$}");
    if ordinal == '\0' {
        rendered
    } else {
        format!("{rendered} {ordinal}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intcomma_basics() {
        assert_eq!(intcomma(0), "0");
        assert_eq!(intcomma(7), "7");
        assert_eq!(intcomma(100), "100");
        assert_eq!(intcomma(999), "999");
        assert_eq!(intcomma(1000), "1,000");
        assert_eq!(intcomma(12345), "12,345");
        assert_eq!(intcomma(1_000_000), "1,000,000");
        assert_eq!(intcomma(1234567), "1,234,567");
        assert_eq!(intcomma(999_999_999), "999,999,999");
        assert_eq!(intcomma(1_000_000_000), "1,000,000,000");
        assert_eq!(intcomma(-12345), "-12,345");
        assert_eq!(intcomma(0.5), "0.5");
        assert_eq!(intcomma(1234567.891), "1,234,567.891");
        assert_eq!(intcomma(1e15), "1,000,000,000,000,000.0");
    }

    #[test]
    fn apnumber_basics() {
        assert_eq!(apnumber(0), "zero");
        assert_eq!(apnumber(9), "nine");
        assert_eq!(apnumber(10), "10");
        assert_eq!(apnumber(-2), "-2");
        assert_eq!(apnumber(12), "12");
    }

    #[test]
    fn ordinal_basics() {
        for (n, expected) in [
            (1, "1st"),
            (2, "2nd"),
            (3, "3rd"),
            (4, "4th"),
            (11, "11th"),
            (12, "12th"),
            (13, "13th"),
            (21, "21st"),
            (22, "22nd"),
            (23, "23rd"),
            (100, "100th"),
            (101, "101st"),
            (111, "111th"),
            (112, "112th"),
            (113, "113th"),
            (1000, "1000th"),
            (1001, "1001st"),
        ] {
            assert_eq!(ordinal(n), expected, "ordinal({n})");
        }
    }

    #[test]
    fn fractional_basics() {
        assert_eq!(fractional(0.0), "0");
        assert_eq!(fractional(0.5), "1/2");
        assert_eq!(fractional(0.25), "1/4");
        assert_eq!(fractional(0.75), "3/4");
        assert_eq!(fractional(0.125), "1/8");
        assert_eq!(fractional(1.0), "1");
        assert_eq!(fractional(1.5), "1 1/2");
        assert_eq!(fractional(2.25), "2 1/4");
        assert_eq!(fractional(100.5), "100 1/2");
        assert_eq!(fractional(3.75), "3 3/4");
        assert_eq!(fractional(0.3), "3/10");
        assert_eq!(fractional(1.0 / 3.0), "1/3");
    }

    #[test]
    fn superscript_basics() {
        assert_eq!(superscript(0), "⁰");
        assert_eq!(superscript(3), "³");
        assert_eq!(superscript(23), "²³");
        assert_eq!(superscript(-1), "⁻¹");
        assert_eq!(superscript(-4), "⁻⁴");
        assert_eq!(superscript(123), "¹²³");
    }

    #[test]
    fn metric_basics() {
        assert_eq!(metric(0.0), "0.00");
        assert_eq!(metric(1.0), "1.00");
        assert_eq!(metric(999.0), "999");
        assert_eq!(metric(1000.0), "1.00 k");
        assert_eq!(metric(1500.0), "1.50 k");
        assert_eq!(metric(1e6), "1.00 M");
        assert_eq!(metric(1e12), "1.00 T");
        assert_eq!(metric(0.001), "1.00 m");
        assert_eq!(metric(1e-15), "1.00 f");
        assert_eq!(metric(1e18), "1.00 E");
    }
}
