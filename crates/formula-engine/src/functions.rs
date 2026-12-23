//! Bibliothèque de fonctions Excel.
//!
//! Chaque fonction reçoit des arguments déjà évalués sous forme d'[`Operand`]
//! (valeur scalaire ou plage) et retourne une [`Value`]. Les erreurs sont
//! propagées et les noms inconnus retournent `#NAME?`.
#![allow(clippy::redundant_closure_call)]

use std::cmp::Ordering;

use crate::error::ExcelError;
use crate::value::{compare_values, parse_number, Value};

/// Données d'une plage évaluée.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RangeData {
    pub rows: u32,
    pub cols: u32,
    pub values: Vec<Value>,
}

/// Argument évalué : scalaire ou plage.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Operand {
    Scalar(Value),
    Range(RangeData),
}

impl Operand {
    /// Convertit l'argument en valeur scalaire (intersection implicite : une
    /// plage 1×1 donne sa valeur, sinon `#VALUE!`).
    pub fn scalar(&self) -> Value {
        match self {
            Self::Scalar(v) => v.clone(),
            Self::Range(r) => {
                if r.values.len() == 1 {
                    r.values[0].clone()
                } else {
                    Value::Error(ExcelError::Value)
                }
            }
        }
    }
}

fn err(e: ExcelError) -> Value {
    Value::Error(e)
}

fn scalar(args: &[Operand], i: usize) -> Result<Value, ExcelError> {
    args.get(i).map(Operand::scalar).ok_or(ExcelError::Value)
}

fn number(args: &[Operand], i: usize) -> Result<f64, ExcelError> {
    scalar(args, i)?.as_number()
}

fn text(args: &[Operand], i: usize) -> Result<String, ExcelError> {
    scalar(args, i)?.as_text()
}

fn boolean(args: &[Operand], i: usize) -> Result<bool, ExcelError> {
    scalar(args, i)?.as_bool()
}

fn opt_number(args: &[Operand], i: usize, default: f64) -> Result<f64, ExcelError> {
    match args.get(i) {
        Some(_) => number(args, i),
        None => Ok(default),
    }
}

fn num(v: f64) -> Value {
    if v.is_finite() {
        Value::Number(v)
    } else {
        Value::Error(ExcelError::Num)
    }
}

fn opt_num(v: f64) -> Result<Value, ExcelError> {
    if v.is_finite() {
        Ok(Value::Number(v))
    } else {
        Err(ExcelError::Num)
    }
}

fn finish(r: Result<Value, ExcelError>) -> Value {
    match r {
        Ok(v) => v,
        Err(e) => Value::Error(e),
    }
}

/// Applique une fonction par son nom (déjà normalisé en majuscules).
pub(crate) fn call(name: &str, args: &[Operand]) -> Value {
    match name {
        // ----- Mathématiques et trigonométrie -----
        "ABS" => finish((|| opt_num(number(args, 0)?.abs()))()),
        "SIGN" => finish((|| {
            let x = number(args, 0)?;
            Ok(Value::Number(if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            }))
        })()),
        "INT" => finish((|| opt_num(number(args, 0)?.floor()))()),
        "TRUNC" => finish((|| {
            let x = number(args, 0)?;
            let digits = opt_number(args, 1, 0.0)?.trunc();
            Ok(num(truncate_digits(x, digits as i32)))
        })()),
        "ROUND" => finish((|| {
            let x = number(args, 0)?;
            let digits = opt_number(args, 1, 0.0)?.trunc();
            Ok(num(round_digits(x, digits as i32, RoundMode::HalfAway)))
        })()),
        "ROUNDUP" => finish((|| {
            let x = number(args, 0)?;
            let digits = opt_number(args, 1, 0.0)?.trunc();
            Ok(num(round_digits(x, digits as i32, RoundMode::Up)))
        })()),
        "ROUNDDOWN" => finish((|| {
            let x = number(args, 0)?;
            let digits = opt_number(args, 1, 0.0)?.trunc();
            Ok(num(round_digits(x, digits as i32, RoundMode::Down)))
        })()),
        "MROUND" => finish((|| {
            let x = number(args, 0)?;
            let m = number(args, 1)?;
            if m == 0.0 {
                return Ok(Value::Number(0.0));
            }
            if x != 0.0 && x.signum() != m.signum() {
                return Err(ExcelError::Num);
            }
            let sign = if x < 0.0 { -1.0 } else { 1.0 };
            Ok(num(((x / m).abs() + 1e-9).round() * m.abs() * sign))
        })()),
        "CEILING" => finish((|| {
            let x = number(args, 0)?;
            let s = number(args, 1)?;
            if s == 0.0 {
                return Ok(Value::Number(0.0));
            }
            if x > 0.0 && s < 0.0 {
                return Err(ExcelError::Num);
            }
            Ok(num(((x / s) - 1e-9).ceil() * s))
        })()),
        "FLOOR" => finish((|| {
            let x = number(args, 0)?;
            let s = number(args, 1)?;
            if s == 0.0 {
                return Err(ExcelError::Div0);
            }
            if x > 0.0 && s < 0.0 {
                return Err(ExcelError::Num);
            }
            Ok(num(((x / s) + 1e-9).floor() * s))
        })()),
        "MOD" => finish((|| {
            let n = number(args, 0)?;
            let d = number(args, 1)?;
            if d == 0.0 {
                return Err(ExcelError::Div0);
            }
            // Le signe du résultat suit celui du diviseur (comme Excel).
            Ok(num(n - d * (n / d).floor()))
        })()),
        "QUOTIENT" => finish((|| {
            let n = number(args, 0)?;
            let d = number(args, 1)?;
            if d == 0.0 {
                return Err(ExcelError::Div0);
            }
            Ok(num((n / d).trunc()))
        })()),
        "POWER" => finish((|| {
            let x = number(args, 0)?;
            let y = number(args, 1)?;
            excel_pow(x, y).map(Value::Number)
        })()),
        "SQRT" => finish((|| {
            let x = number(args, 0)?;
            if x < 0.0 {
                return Err(ExcelError::Num);
            }
            Ok(num(x.sqrt()))
        })()),
        "EXP" => finish((|| opt_num(number(args, 0)?.exp()))()),
        "LN" => finish((|| {
            let x = number(args, 0)?;
            if x <= 0.0 {
                return Err(ExcelError::Num);
            }
            Ok(num(x.ln()))
        })()),
        "LOG10" => finish((|| {
            let x = number(args, 0)?;
            if x <= 0.0 {
                return Err(ExcelError::Num);
            }
            Ok(num(x.log10()))
        })()),
        "LOG" => finish((|| {
            let x = number(args, 0)?;
            let base = opt_number(args, 1, 10.0)?;
            if x <= 0.0 || base <= 0.0 || base == 1.0 {
                return Err(ExcelError::Num);
            }
            Ok(num(x.log(base)))
        })()),
        "SIN" => finish((|| opt_num(number(args, 0)?.sin()))()),
        "COS" => finish((|| opt_num(number(args, 0)?.cos()))()),
        "TAN" => finish((|| opt_num(number(args, 0)?.tan()))()),
        "ASIN" => finish((|| {
            let x = number(args, 0)?;
            if !(-1.0..=1.0).contains(&x) {
                return Err(ExcelError::Num);
            }
            Ok(num(x.asin()))
        })()),
        "ACOS" => finish((|| {
            let x = number(args, 0)?;
            if !(-1.0..=1.0).contains(&x) {
                return Err(ExcelError::Num);
            }
            Ok(num(x.acos()))
        })()),
        "ATAN" => finish((|| opt_num(number(args, 0)?.atan()))()),
        "ATAN2" => finish((|| {
            // Excel : ATAN2(x_num, y_num) = atan2(y, x).
            let x = number(args, 0)?;
            let y = number(args, 1)?;
            if x == 0.0 && y == 0.0 {
                return Err(ExcelError::Div0);
            }
            Ok(num(y.atan2(x)))
        })()),
        "SINH" => finish((|| opt_num(number(args, 0)?.sinh()))()),
        "COSH" => finish((|| opt_num(number(args, 0)?.cosh()))()),
        "TANH" => finish((|| opt_num(number(args, 0)?.tanh()))()),
        "DEGREES" => finish((|| opt_num(number(args, 0)?.to_degrees()))()),
        "RADIANS" => finish((|| opt_num(number(args, 0)?.to_radians()))()),
        "PI" => Value::Number(std::f64::consts::PI),
        "FACT" => finish((|| {
            let x = number(args, 0)?.trunc();
            if x < 0.0 || x > 170.0 {
                return Err(ExcelError::Num);
            }
            let mut acc = 1.0_f64;
            let mut i = 2.0;
            while i <= x {
                acc *= i;
                i += 1.0;
            }
            Ok(num(acc))
        })()),
        "COMBIN" => finish((|| {
            let n = number(args, 0)?.trunc();
            let k = number(args, 1)?.trunc();
            if n < 0.0 || k < 0.0 || k > n {
                return Err(ExcelError::Num);
            }
            combin_checked(n as u64, k as u64)
        })()),
        "PERMUT" => finish((|| {
            let n = number(args, 0)?.trunc();
            let k = number(args, 1)?.trunc();
            if n < 0.0 || k < 0.0 || k > n {
                return Err(ExcelError::Num);
            }
            let mut acc = 1.0_f64;
            let mut i = 0_u64;
            while i < k as u64 {
                acc *= (n - i as f64).max(1.0);
                if !acc.is_finite() {
                    return Err(ExcelError::Num);
                }
                i += 1;
            }
            Ok(num(acc))
        })()),
        "GCD" => finish(gcd_lcm(args, true)),
        "LCM" => finish(gcd_lcm(args, false)),
        "PRODUCT" => finish((|| {
            let nums = collect_numbers(args)?;
            if nums.is_empty() {
                return Ok(Value::Number(0.0));
            }
            Ok(num(nums.iter().product()))
        })()),
        "SUMSQ" => finish((|| {
            Ok(num(collect_numbers(args)?.iter().map(|x| x * x).sum()))
        })()),

        // ----- Statistiques -----
        "SUM" => finish((|| Ok(num(collect_numbers(args)?.iter().sum())))()),
        "AVERAGE" => finish((|| {
            let nums = collect_numbers(args)?;
            if nums.is_empty() {
                return Err(ExcelError::Div0);
            }
            Ok(num(nums.iter().sum::<f64>() / nums.len() as f64))
        })()),
        "COUNT" => finish(count_numbers(args)),
        "COUNTA" => finish(count_non_empty(args)),
        "COUNTBLANK" => finish(count_blank(args)),
        "MIN" => finish((|| {
            let nums = collect_numbers(args)?;
            if nums.is_empty() {
                return Ok(Value::Number(0.0));
            }
            Ok(num(nums.iter().copied().fold(f64::INFINITY, f64::min)))
        })()),
        "MAX" => finish((|| {
            let nums = collect_numbers(args)?;
            if nums.is_empty() {
                return Ok(Value::Number(0.0));
            }
            Ok(num(nums.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
        })()),
        "MEDIAN" => finish((|| {
            let mut nums = collect_numbers(args)?;
            if nums.is_empty() {
                return Err(ExcelError::Num);
            }
            nums.sort_by(|a, b| a.total_cmp(b));
            let mid = nums.len() / 2;
            let median = if nums.len() % 2 == 1 {
                nums[mid]
            } else {
                (nums[mid - 1] + nums[mid]) / 2.0
            };
            Ok(num(median))
        })()),
        "STDEV" | "STDEV.S" => finish((|| variance_result(args, VarianceKind::SampleStdev))()),
        "STDEVP" | "STDEV.P" => finish((|| variance_result(args, VarianceKind::PopulationStdev))()),
        "VAR" | "VAR.S" => finish((|| variance_result(args, VarianceKind::SampleVariance))()),
        "VARP" | "VAR.P" => finish((|| variance_result(args, VarianceKind::PopulationVariance))()),
        "LARGE" => finish((|| kth_number(args, true))()),
        "SMALL" => finish((|| kth_number(args, false))()),

        // ----- Logique -----
        "NOT" => finish((|| Ok(Value::Bool(!boolean(args, 0)?)))()),
        "AND" => finish(logical_fold(args, LogicalFold::And)),
        "OR" => finish(logical_fold(args, LogicalFold::Or)),
        "XOR" => finish(logical_fold(args, LogicalFold::Xor)),
        "TRUE" => Value::Bool(true),
        "FALSE" => Value::Bool(false),
        "IFS" => finish(ifs(args)),
        "SWITCH" => finish(switch(args)),
        "NA" => err(ExcelError::Na),

        // ----- Texte -----
        "LEN" => finish((|| {
            Ok(Value::Number(text(args, 0)?.chars().count() as f64))
        })()),
        "LEFT" => finish((|| {
            let s = text(args, 0)?;
            let n = opt_number(args, 1, 1.0)?.trunc();
            if n < 0.0 {
                return Err(ExcelError::Value);
            }
            Ok(Value::Text(s.chars().take(n as usize).collect()))
        })()),
        "RIGHT" => finish((|| {
            let s = text(args, 0)?;
            let n = opt_number(args, 1, 1.0)?.trunc();
            if n < 0.0 {
                return Err(ExcelError::Value);
            }
            let count = s.chars().count();
            let skip = count.saturating_sub(n as usize);
            Ok(Value::Text(s.chars().skip(skip).collect()))
        })()),
        "MID" => finish((|| {
            let s = text(args, 0)?;
            let start = number(args, 1)?.trunc();
            let n = number(args, 2)?.trunc();
            if start < 1.0 || n < 0.0 {
                return Err(ExcelError::Value);
            }
            Ok(Value::Text(
                s.chars()
                    .skip((start - 1.0) as usize)
                    .take(n as usize)
                    .collect(),
            ))
        })()),
        "FIND" => finish((|| find_text(args, false))()),
        "SEARCH" => finish((|| find_text(args, true))()),
        "SUBSTITUTE" => finish((|| {
            let s = text(args, 0)?;
            let old = text(args, 1)?;
            let new = text(args, 2)?;
            if old.is_empty() {
                return Ok(Value::Text(s));
            }
            let instance = match args.get(3) {
                Some(_) => Some(number(args, 3)?.trunc()),
                None => None,
            };
            match instance {
                None => Ok(Value::Text(s.replace(&old, &new))),
                Some(n) if n < 1.0 => Err(ExcelError::Value),
                Some(n) => {
                    let target = n as usize;
                    let mut count = 0_usize;
                    let mut out = String::new();
                    let mut rest = s.as_str();
                    while let Some(pos) = rest.find(&old) {
                        count += 1;
                        out.push_str(&rest[..pos]);
                        if count == target {
                            out.push_str(&new);
                        } else {
                            out.push_str(&old);
                        }
                        rest = &rest[pos + old.len()..];
                    }
                    out.push_str(rest);
                    Ok(Value::Text(out))
                }
            }
        })()),
        "REPLACE" => finish((|| {
            let s = text(args, 0)?;
            let start = number(args, 1)?.trunc();
            let count = number(args, 2)?.trunc();
            let new = text(args, 3)?;
            if start < 1.0 || count < 0.0 {
                return Err(ExcelError::Value);
            }
            let chars: Vec<char> = s.chars().collect();
            let start_idx = ((start - 1.0) as usize).min(chars.len());
            let end_idx = start_idx.saturating_add(count as usize).min(chars.len());
            let mut out: String = chars[..start_idx].iter().collect();
            out.push_str(&new);
            out.extend(chars[end_idx..].iter());
            Ok(Value::Text(out))
        })()),
        "UPPER" => finish((|| Ok(Value::Text(text(args, 0)?.to_uppercase())))()),
        "LOWER" => finish((|| Ok(Value::Text(text(args, 0)?.to_lowercase())))()),
        "PROPER" => finish((|| Ok(Value::Text(proper_case(&text(args, 0)?))))()),
        "TRIM" => finish((|| {
            let s = text(args, 0)?;
            let words: Vec<&str> = s.split(' ').filter(|w| !w.is_empty()).collect();
            Ok(Value::Text(words.join(" ")))
        })()),
        "CLEAN" => finish((|| {
            let s = text(args, 0)?;
            Ok(Value::Text(
                s.chars().filter(|&c| (c as u32) >= 32).collect(),
            ))
        })()),
        "CONCAT" | "CONCATENATE" => finish(concat(args)),
        "TEXTJOIN" => finish(textjoin(args)),
        "EXACT" => finish((|| Ok(Value::Bool(text(args, 0)? == text(args, 1)?)))()),
        "REPT" => finish((|| {
            let s = text(args, 0)?;
            let n = number(args, 1)?.trunc();
            if n < 0.0 {
                return Err(ExcelError::Value);
            }
            let total = s.len().saturating_mul(n as usize);
            if total > 1_000_000 {
                return Err(ExcelError::Value);
            }
            Ok(Value::Text(s.repeat(n as usize)))
        })()),
        "CHAR" => finish((|| {
            let n = number(args, 0)?.trunc();
            if !(1.0..=255.0).contains(&n) {
                return Err(ExcelError::Value);
            }
            Ok(Value::Text(
                char::from_u32(n as u32).unwrap_or('\u{fffd}').to_string(),
            ))
        })()),
        "CODE" => finish((|| {
            let s = text(args, 0)?;
            match s.chars().next() {
                Some(c) if (c as u32) <= 255 => Ok(Value::Number(f64::from(c as u32))),
                _ => Err(ExcelError::Value),
            }
        })()),
        "VALUE" => finish((|| {
            let s = text(args, 0)?;
            parse_number(&s).map(Value::Number).ok_or(ExcelError::Value)
        })()),
        "T" => finish((|| match scalar(args, 0)? {
            Value::Text(s) => Ok(Value::Text(s)),
            Value::Error(e) => Err(e),
            _ => Ok(Value::Text(String::new())),
        })()),

        // ----- Information -----
        "ISBLANK" => finish((|| Ok(Value::Bool(scalar(args, 0)?.is_empty())))()),
        "ISERROR" => finish((|| Ok(Value::Bool(scalar(args, 0)?.is_error())))()),
        "ISERR" => finish((|| {
            Ok(Value::Bool(matches!(
                scalar(args, 0)?,
                Value::Error(e) if e != ExcelError::Na
            )))
        })()),
        "ISNA" => finish((|| {
            Ok(Value::Bool(
                scalar(args, 0)? == Value::Error(ExcelError::Na),
            ))
        })()),
        "ISNUMBER" => finish((|| {
            Ok(Value::Bool(matches!(scalar(args, 0)?, Value::Number(_))))
        })()),
        "ISTEXT" => finish((|| {
            Ok(Value::Bool(matches!(scalar(args, 0)?, Value::Text(_))))
        })()),
        "ISLOGICAL" => finish((|| {
            Ok(Value::Bool(matches!(scalar(args, 0)?, Value::Bool(_))))
        })()),
        "N" => finish((|| match scalar(args, 0)? {
            Value::Number(n) => Ok(Value::Number(n)),
            Value::Bool(b) => Ok(Value::Number(if b { 1.0 } else { 0.0 })),
            Value::Error(e) => Err(e),
            _ => Ok(Value::Number(0.0)),
        })()),

        // ----- Recherche -----
        "VLOOKUP" => finish(vlookup(args)),
        "HLOOKUP" => finish(hlookup(args)),
        "INDEX" => finish(index(args)),
        "MATCH" => finish(match_pos(args)),
        "CHOOSE" => finish(choose(args)),
        "ROWS" => finish(rows_cols(args, true)),
        "COLUMNS" => finish(rows_cols(args, false)),

        _ => err(ExcelError::Name),
    }
}

// ---------------------------------------------------------------------------
// Aides numériques
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum RoundMode {
    HalfAway,
    Up,
    Down,
}

fn round_digits(x: f64, digits: i32, mode: RoundMode) -> f64 {
    let digits = digits.clamp(-15, 15);
    let factor = 10_f64.powi(digits);
    if factor == 0.0 || !factor.is_finite() {
        return x;
    }
    let scaled = x * factor;
    let sign = if scaled < 0.0 { -1.0 } else { 1.0 };
    let magnitude = scaled.abs();
    let rounded = match mode {
        RoundMode::HalfAway => (magnitude + 1e-9).round(),
        RoundMode::Up => (magnitude - 1e-9).ceil(),
        RoundMode::Down => (magnitude + 1e-9).floor(),
    };
    sign * rounded / factor
}

fn truncate_digits(x: f64, digits: i32) -> f64 {
    round_digits(x, digits, RoundMode::Down)
}

/// Puissance avec la sémantique Excel : `0^0` → `#NUM!`, `0^negatif` →
/// `#DIV/0!`, base négative avec exposant fractionnaire → `#NUM!`.
fn excel_pow(x: f64, y: f64) -> Result<f64, ExcelError> {
    if x == 0.0 && y < 0.0 {
        return Err(ExcelError::Div0);
    }
    if x == 0.0 && y == 0.0 {
        return Err(ExcelError::Num);
    }
    if x < 0.0 && y.fract() != 0.0 {
        return Err(ExcelError::Num);
    }
    let v = x.powf(y);
    if v.is_finite() {
        Ok(v)
    } else {
        Err(ExcelError::Num)
    }
}

fn combin_checked(n: u64, k: u64) -> Result<Value, ExcelError> {
    let k = k.min(n - k);
    let mut acc = 1.0_f64;
    for i in 0..k {
        acc = acc * (n - i) as f64 / (i + 1) as f64;
        // Sortie anticipée : le coefficient dépasse la capacité d'un f64.
        if !acc.is_finite() {
            return Err(ExcelError::Num);
        }
    }
    Ok(num(acc))
}

fn gcd_lcm(args: &[Operand], is_gcd: bool) -> Result<Value, ExcelError> {
    let nums = collect_numbers(args)?;
    if nums.is_empty() {
        return Err(ExcelError::Value);
    }
    let mut ints = Vec::with_capacity(nums.len());
    for x in nums {
        if x < 0.0 {
            return Err(ExcelError::Num);
        }
        ints.push(x.trunc() as u64);
    }
    let mut acc = ints[0];
    for &v in &ints[1..] {
        let (mut a, mut b) = (acc, v);
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        acc = if is_gcd {
            a
        } else if a == 0 {
            0
        } else {
            let q = acc.checked_div(a).unwrap_or(0);
            q.checked_mul(v).ok_or(ExcelError::Num)?
        };
    }
    Ok(Value::Number(acc as f64))
}

// ---------------------------------------------------------------------------
// Aides statistiques
// ---------------------------------------------------------------------------

/// Collecte les nombres d'arguments : les plages n'apportent que leurs
/// cellules numériques (les textes, booléens et vides sont ignorés, comme
/// Excel) ; les scalaires sont coercés.
fn collect_numbers(args: &[Operand]) -> Result<Vec<f64>, ExcelError> {
    let mut out = Vec::new();
    for arg in args {
        match arg {
            Operand::Scalar(v) => match v {
                Value::Number(n) => out.push(*n),
                Value::Bool(b) => out.push(if *b { 1.0 } else { 0.0 }),
                Value::Empty => {}
                Value::Error(e) => return Err(*e),
                Value::Text(s) => match parse_number(s) {
                    Some(n) => out.push(n),
                    None => return Err(ExcelError::Value),
                },
            },
            Operand::Range(r) => {
                for v in &r.values {
                    match v {
                        Value::Number(n) => out.push(*n),
                        Value::Error(e) => return Err(*e),
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(out)
}

fn count_numbers(args: &[Operand]) -> Result<Value, ExcelError> {
    let mut count = 0_usize;
    for arg in args {
        match arg {
            Operand::Scalar(v) => match v {
                Value::Number(_) | Value::Bool(_) => count += 1,
                Value::Text(s) if parse_number(s).is_some() => count += 1,
                Value::Error(e) => return Err(*e),
                _ => {}
            },
            Operand::Range(r) => {
                count += r
                    .values
                    .iter()
                    .filter(|v| matches!(v, Value::Number(_)))
                    .count();
            }
        }
    }
    Ok(Value::Number(count as f64))
}

fn count_non_empty(args: &[Operand]) -> Result<Value, ExcelError> {
    let mut count = 0_usize;
    for arg in args {
        match arg {
            Operand::Scalar(v) => {
                if !v.is_empty() {
                    count += 1;
                }
            }
            Operand::Range(r) => {
                count += r.values.iter().filter(|v| !v.is_empty()).count();
            }
        }
    }
    Ok(Value::Number(count as f64))
}

fn count_blank(args: &[Operand]) -> Result<Value, ExcelError> {
    let mut count = 0_usize;
    for arg in args {
        match arg {
            Operand::Scalar(v) => {
                if matches!(v, Value::Empty) || matches!(v, Value::Text(s) if s.is_empty()) {
                    count += 1;
                }
            }
            Operand::Range(r) => {
                count += r
                    .values
                    .iter()
                    .filter(|v| {
                        matches!(v, Value::Empty) || matches!(v, Value::Text(s) if s.is_empty())
                    })
                    .count();
            }
        }
    }
    Ok(Value::Number(count as f64))
}

#[derive(Clone, Copy)]
enum VarianceKind {
    SampleVariance,
    PopulationVariance,
    SampleStdev,
    PopulationStdev,
}

fn variance_result(args: &[Operand], kind: VarianceKind) -> Result<Value, ExcelError> {
    let nums = collect_numbers(args)?;
    let n = nums.len();
    let sample = matches!(
        kind,
        VarianceKind::SampleVariance | VarianceKind::SampleStdev
    );
    if n == 0 || (sample && n < 2) {
        return Err(ExcelError::Div0);
    }
    let mean = nums.iter().sum::<f64>() / n as f64;
    let ss: f64 = nums.iter().map(|x| (x - mean) * (x - mean)).sum();
    let denom = if sample { (n - 1) as f64 } else { n as f64 };
    let variance = ss / denom;
    let result = match kind {
        VarianceKind::SampleVariance | VarianceKind::PopulationVariance => variance,
        VarianceKind::SampleStdev | VarianceKind::PopulationStdev => variance.sqrt(),
    };
    Ok(num(result))
}

fn kth_number(args: &[Operand], largest: bool) -> Result<Value, ExcelError> {
    if args.is_empty() {
        return Err(ExcelError::Value);
    }
    // Seul le premier argument (la plage) fournit les nombres ; le second
    // est le rang k.
    let mut nums = collect_numbers(&args[..1])?;
    let k = number(args, 1)?.trunc();
    if k < 1.0 || nums.is_empty() || k > nums.len() as f64 {
        return Err(ExcelError::Num);
    }
    nums.sort_by(|a, b| a.total_cmp(b));
    let idx = if largest {
        nums.len() - k as usize
    } else {
        k as usize - 1
    };
    Ok(Value::Number(nums[idx]))
}

// ---------------------------------------------------------------------------
// Aides logiques
// ---------------------------------------------------------------------------

enum LogicalFold {
    And,
    Or,
    Xor,
}

fn logical_fold(args: &[Operand], fold: LogicalFold) -> Result<Value, ExcelError> {
    let mut seen = false;
    let mut and_acc = true;
    let mut or_acc = false;
    let mut xor_acc = false;
    for arg in args {
        match arg {
            Operand::Scalar(v) => {
                if v.is_empty() {
                    continue;
                }
                if let Value::Text(s) = v {
                    // Un texte non booléen dans un argument direct est une erreur.
                    let trimmed = s.trim();
                    if !trimmed.eq_ignore_ascii_case("TRUE")
                        && !trimmed.eq_ignore_ascii_case("FALSE")
                    {
                        return Err(ExcelError::Value);
                    }
                }
                let b = v.as_bool()?;
                seen = true;
                and_acc &= b;
                or_acc |= b;
                xor_acc ^= b;
            }
            Operand::Range(r) => {
                for v in &r.values {
                    match v {
                        Value::Bool(b) => {
                            seen = true;
                            and_acc &= *b;
                            or_acc |= *b;
                            xor_acc ^= *b;
                        }
                        Value::Number(n) => {
                            let b = *n != 0.0;
                            seen = true;
                            and_acc &= b;
                            or_acc |= b;
                            xor_acc ^= b;
                        }
                        Value::Error(e) => return Err(*e),
                        _ => {}
                    }
                }
            }
        }
    }
    if !seen {
        return Err(ExcelError::Value);
    }
    Ok(Value::Bool(match fold {
        LogicalFold::And => and_acc,
        LogicalFold::Or => or_acc,
        LogicalFold::Xor => xor_acc,
    }))
}

fn ifs(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 2 || args.len() % 2 != 0 {
        return Err(ExcelError::Value);
    }
    let mut i = 0;
    while i < args.len() {
        if boolean(args, i)? {
            return Ok(args[i + 1].scalar());
        }
        i += 2;
    }
    Err(ExcelError::Na)
}

fn switch(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 3 {
        return Err(ExcelError::Value);
    }
    let target = scalar(args, 0)?;
    let rest = &args[1..];
    let mut i = 0;
    while i + 1 < rest.len() {
        let candidate = rest[i].scalar();
        if compare_values(&target, &candidate)? == Ordering::Equal {
            return Ok(rest[i + 1].scalar());
        }
        i += 2;
    }
    if i < rest.len() {
        Ok(rest[i].scalar())
    } else {
        Err(ExcelError::Na)
    }
}

// ---------------------------------------------------------------------------
// Aides texte
// ---------------------------------------------------------------------------

fn proper_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut new_word = true;
    for c in s.chars() {
        if c.is_alphabetic() {
            if new_word {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            new_word = false;
        } else {
            out.push(c);
            new_word = true;
        }
    }
    out
}

fn find_text(args: &[Operand], case_insensitive: bool) -> Result<Value, ExcelError> {
    let needle = text(args, 0)?;
    let haystack = text(args, 1)?;
    let start = opt_number(args, 2, 1.0)?.trunc();
    if start < 1.0 {
        return Err(ExcelError::Value);
    }
    let hay: Vec<char> = haystack.chars().collect();
    let needle_chars: Vec<char> = needle.chars().collect();
    let start_idx = (start - 1.0) as usize;
    if start_idx > hay.len() {
        return Err(ExcelError::Value);
    }
    if needle_chars.is_empty() {
        return Ok(Value::Number((start_idx + 1) as f64));
    }
    let (hay_cmp, needle_cmp): (Vec<char>, Vec<char>) = if case_insensitive {
        (
            hay.iter().flat_map(|c| c.to_lowercase()).collect(),
            needle_chars.iter().flat_map(|c| c.to_lowercase()).collect(),
        )
    } else {
        (hay.clone(), needle_chars.clone())
    };
    // La recherche se fait sur les caractères ; pour les textes dont la
    // casse ne change pas la longueur (cas courant), les indices coïncident.
    if hay_cmp.len() == hay.len() && needle_cmp.len() == needle_chars.len() {
        let n = needle_cmp.len();
        if n <= hay_cmp.len() {
            for i in start_idx..=(hay_cmp.len() - n) {
                if hay_cmp[i..i + n] == needle_cmp[..] {
                    return Ok(Value::Number((i + 1) as f64));
                }
            }
        }
        return Err(ExcelError::Value);
    }
    // Repli caractère par caractère (casse Unicode modifiant la longueur).
    for i in start_idx..hay.len() {
        let slice: String = hay[i..].iter().collect();
        let (slice_cmp, needle_str) = if case_insensitive {
            (slice.to_lowercase(), needle.to_lowercase())
        } else {
            (slice.clone(), needle.clone())
        };
        if slice_cmp.starts_with(&needle_str) {
            return Ok(Value::Number((i + 1) as f64));
        }
    }
    Err(ExcelError::Value)
}

fn concat(args: &[Operand]) -> Result<Value, ExcelError> {
    let mut out = String::new();
    for arg in args {
        match arg {
            Operand::Scalar(v) => out.push_str(&v.as_text()?),
            Operand::Range(r) => {
                for v in &r.values {
                    out.push_str(&v.as_text()?);
                }
            }
        }
    }
    Ok(Value::Text(out))
}

fn textjoin(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 3 {
        return Err(ExcelError::Value);
    }
    let delimiter = text(args, 0)?;
    let ignore_empty = boolean(args, 1)?;
    let mut parts = Vec::new();
    for arg in &args[2..] {
        match arg {
            Operand::Scalar(v) => {
                let s = v.as_text()?;
                if !(ignore_empty && s.is_empty()) {
                    parts.push(s);
                }
            }
            Operand::Range(r) => {
                for v in &r.values {
                    let s = v.as_text()?;
                    if !(ignore_empty && s.is_empty()) {
                        parts.push(s);
                    }
                }
            }
        }
    }
    Ok(Value::Text(parts.join(&delimiter)))
}

// ---------------------------------------------------------------------------
// Aides recherche
// ---------------------------------------------------------------------------

fn as_range(args: &[Operand], i: usize) -> Result<&RangeData, ExcelError> {
    match args.get(i) {
        Some(Operand::Range(r)) => Ok(r),
        Some(Operand::Scalar(Value::Error(e))) => Err(*e),
        _ => Err(ExcelError::Value),
    }
}

fn lookup_result(v: &Value) -> Value {
    if v.is_empty() {
        Value::Number(0.0)
    } else {
        v.clone()
    }
}

fn vlookup(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 3 {
        return Err(ExcelError::Value);
    }
    let lookup = scalar(args, 0)?;
    let table = as_range(args, 1)?;
    let col_index = number(args, 2)?.trunc();
    let approx = match args.get(3) {
        Some(_) => boolean(args, 3)?,
        None => true,
    };
    if col_index < 1.0 || col_index > f64::from(table.cols) {
        return Err(ExcelError::Ref);
    }
    let cols = table.cols as usize;
    let col = col_index as usize - 1;
    let mut found: Option<usize> = None;
    for row in 0..table.rows as usize {
        let key = &table.values[row * cols];
        if key.is_error() {
            continue;
        }
        if approx {
            if compare_values(key, &lookup)? != Ordering::Greater {
                found = Some(row);
            } else {
                break;
            }
        } else if compare_values(key, &lookup)? == Ordering::Equal {
            found = Some(row);
            break;
        }
    }
    match found {
        Some(row) => Ok(lookup_result(&table.values[row * cols + col])),
        None => Err(ExcelError::Na),
    }
}

fn hlookup(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 3 {
        return Err(ExcelError::Value);
    }
    let lookup = scalar(args, 0)?;
    let table = as_range(args, 1)?;
    let row_index = number(args, 2)?.trunc();
    let approx = match args.get(3) {
        Some(_) => boolean(args, 3)?,
        None => true,
    };
    if row_index < 1.0 || row_index > f64::from(table.rows) {
        return Err(ExcelError::Ref);
    }
    let cols = table.cols as usize;
    let row = row_index as usize - 1;
    let mut found: Option<usize> = None;
    for (col, key) in table.values[..cols].iter().enumerate() {
        if key.is_error() {
            continue;
        }
        if approx {
            if compare_values(key, &lookup)? != Ordering::Greater {
                found = Some(col);
            } else {
                break;
            }
        } else if compare_values(key, &lookup)? == Ordering::Equal {
            found = Some(col);
            break;
        }
    }
    match found {
        Some(col) => Ok(lookup_result(&table.values[row * cols + col])),
        None => Err(ExcelError::Na),
    }
}

fn index(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 2 {
        return Err(ExcelError::Value);
    }
    let table = as_range(args, 0)?;
    let row_arg = number(args, 1)?.trunc();
    let col_arg = match args.get(2) {
        Some(_) => Some(number(args, 2)?.trunc()),
        None => None,
    };
    let (row, col) = match col_arg {
        Some(c) => {
            if row_arg < 1.0 || c < 1.0 {
                return Err(ExcelError::Ref);
            }
            (row_arg as usize, c as usize)
        }
        None => {
            if row_arg < 1.0 {
                return Err(ExcelError::Ref);
            }
            if table.cols == 1 {
                (row_arg as usize, 1)
            } else if table.rows == 1 {
                (1, row_arg as usize)
            } else {
                return Err(ExcelError::Value);
            }
        }
    };
    if row > table.rows as usize || col > table.cols as usize {
        return Err(ExcelError::Ref);
    }
    Ok(lookup_result(
        &table.values[(row - 1) * table.cols as usize + (col - 1)],
    ))
}

fn match_pos(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 2 {
        return Err(ExcelError::Value);
    }
    let lookup = scalar(args, 0)?;
    let array = as_range(args, 1)?;
    let match_type = match args.get(2) {
        Some(_) => number(args, 2)?.trunc(),
        None => 1.0,
    };
    let values = &array.values;
    match match_type as i32 {
        0 => {
            for (i, v) in values.iter().enumerate() {
                if v.is_error() {
                    continue;
                }
                if compare_values(v, &lookup)? == Ordering::Equal {
                    return Ok(Value::Number((i + 1) as f64));
                }
            }
            Err(ExcelError::Na)
        }
        1 => {
            let mut found = None;
            for (i, v) in values.iter().enumerate() {
                if v.is_error() {
                    continue;
                }
                if compare_values(v, &lookup)? != Ordering::Greater {
                    found = Some(i);
                } else {
                    break;
                }
            }
            found
                .map(|i| Value::Number((i + 1) as f64))
                .ok_or(ExcelError::Na)
        }
        -1 => {
            let mut found = None;
            for (i, v) in values.iter().enumerate() {
                if v.is_error() {
                    continue;
                }
                if compare_values(v, &lookup)? != Ordering::Less {
                    found = Some(i);
                } else {
                    break;
                }
            }
            found
                .map(|i| Value::Number((i + 1) as f64))
                .ok_or(ExcelError::Na)
        }
        _ => Err(ExcelError::Na),
    }
}

fn choose(args: &[Operand]) -> Result<Value, ExcelError> {
    if args.len() < 2 {
        return Err(ExcelError::Value);
    }
    let index = number(args, 0)?.trunc();
    if index < 1.0 || index as usize > args.len() - 1 {
        return Err(ExcelError::Value);
    }
    Ok(args[index as usize].scalar())
}

fn rows_cols(args: &[Operand], rows: bool) -> Result<Value, ExcelError> {
    match args.first() {
        Some(Operand::Range(r)) => Ok(Value::Number(f64::from(if rows { r.rows } else { r.cols }))),
        Some(Operand::Scalar(Value::Error(e))) => Err(*e),
        Some(Operand::Scalar(_)) => Ok(Value::Number(1.0)),
        None => Err(ExcelError::Value),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::cloned_ref_to_slice_refs)]
    use super::*;

    fn s(v: impl Into<Value>) -> Operand {
        Operand::Scalar(v.into())
    }

    fn range(rows: u32, cols: u32, values: Vec<Value>) -> Operand {
        Operand::Range(RangeData { rows, cols, values })
    }

    #[test]
    fn math_basics() {
        assert_eq!(call("ABS", &[s(-3.0)]), Value::Number(3.0));
        assert_eq!(call("SIGN", &[s(-3.0)]), Value::Number(-1.0));
        assert_eq!(call("SIGN", &[s(0.0)]), Value::Number(0.0));
        assert_eq!(call("INT", &[s(-2.5)]), Value::Number(-3.0));
        assert_eq!(call("TRUNC", &[s(-2.5)]), Value::Number(-2.0));
        assert_eq!(call("MOD", &[s(-3.0), s(2.0)]), Value::Number(1.0));
        assert_eq!(call("MOD", &[s(3.0), s(-2.0)]), Value::Number(-1.0));
        assert_eq!(call("MOD", &[s(3.0), s(0.0)]), err(ExcelError::Div0));
        assert_eq!(call("QUOTIENT", &[s(7.0), s(2.0)]), Value::Number(3.0));
        assert_eq!(call("QUOTIENT", &[s(-7.0), s(2.0)]), Value::Number(-3.0));
        assert_eq!(call("SQRT", &[s(-1.0)]), err(ExcelError::Num));
        assert_eq!(call("SQRT", &[s(9.0)]), Value::Number(3.0));
        assert_eq!(call("POWER", &[s(2.0), s(10.0)]), Value::Number(1024.0));
        assert_eq!(call("POWER", &[s(-1.0), s(0.5)]), err(ExcelError::Num));
        assert_eq!(call("LOG", &[s(8.0), s(2.0)]), Value::Number(3.0));
        assert_eq!(call("LOG10", &[s(1000.0)]), Value::Number(3.0));
        assert_eq!(call("LN", &[s(0.0)]), err(ExcelError::Num));
        assert_eq!(call("EXP", &[s(0.0)]), Value::Number(1.0));
        assert_eq!(call("PI", &[]), Value::Number(std::f64::consts::PI));
        assert_eq!(call("FACT", &[s(5.0)]), Value::Number(120.0));
        assert_eq!(call("FACT", &[s(-1.0)]), err(ExcelError::Num));
        assert_eq!(call("COMBIN", &[s(5.0), s(2.0)]), Value::Number(10.0));
        assert_eq!(call("PERMUT", &[s(5.0), s(2.0)]), Value::Number(20.0));
        assert_eq!(call("GCD", &[s(12.0), s(18.0)]), Value::Number(6.0));
        assert_eq!(call("LCM", &[s(4.0), s(6.0)]), Value::Number(12.0));
        assert_eq!(
            call("DEGREES", &[s(std::f64::consts::PI)]),
            Value::Number(180.0)
        );
        assert_eq!(
            call("ATAN2", &[s(1.0), s(1.0)]),
            Value::Number(std::f64::consts::FRAC_PI_4)
        );
    }

    #[test]
    fn rounding_matches_excel() {
        assert_eq!(call("ROUND", &[s(2.5), s(0.0)]), Value::Number(3.0));
        assert_eq!(call("ROUND", &[s(-2.5), s(0.0)]), Value::Number(-3.0));
        assert_eq!(call("ROUND", &[s(2.675), s(2.0)]), Value::Number(2.68));
        assert_eq!(call("ROUND", &[s(1.005), s(2.0)]), Value::Number(1.01));
        assert_eq!(call("ROUND", &[s(1234.0), s(-2.0)]), Value::Number(1200.0));
        assert_eq!(call("ROUNDUP", &[s(2.1), s(0.0)]), Value::Number(3.0));
        assert_eq!(call("ROUNDUP", &[s(-2.1), s(0.0)]), Value::Number(-3.0));
        assert_eq!(call("ROUNDDOWN", &[s(2.9), s(0.0)]), Value::Number(2.0));
        assert_eq!(call("ROUNDDOWN", &[s(-2.9), s(0.0)]), Value::Number(-2.0));
        assert_eq!(call("CEILING", &[s(2.5), s(1.0)]), Value::Number(3.0));
        assert_eq!(call("CEILING", &[s(-2.5), s(-2.0)]), Value::Number(-4.0));
        assert_eq!(call("CEILING", &[s(2.5), s(-1.0)]), err(ExcelError::Num));
        assert_eq!(call("FLOOR", &[s(2.5), s(1.0)]), Value::Number(2.0));
        assert_eq!(call("FLOOR", &[s(-2.5), s(-2.0)]), Value::Number(-2.0));
        assert_eq!(call("MROUND", &[s(10.0), s(3.0)]), Value::Number(9.0));
        assert_eq!(call("MROUND", &[s(10.0), s(-3.0)]), err(ExcelError::Num));
    }

    #[test]
    fn stats() {
        let r = range(
            1,
            4,
            vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Text("x".into()),
                Value::Number(4.0),
            ],
        );
        assert_eq!(call("SUM", &[r.clone()]), Value::Number(7.0));
        assert_eq!(call("SUM", &[s(1.0), s(true), s("2")]), Value::Number(4.0));
        assert_eq!(call("AVERAGE", &[r.clone()]), Value::Number(7.0 / 3.0));
        assert_eq!(call("COUNT", &[r.clone()]), Value::Number(3.0));
        assert_eq!(call("COUNTA", &[r.clone()]), Value::Number(4.0));
        assert_eq!(call("MIN", &[r.clone()]), Value::Number(1.0));
        assert_eq!(call("MAX", &[r.clone()]), Value::Number(4.0));
        assert_eq!(call("PRODUCT", &[r.clone()]), Value::Number(8.0));
        assert_eq!(call("SUMSQ", &[r.clone()]), Value::Number(21.0));
        assert_eq!(call("MEDIAN", &[r.clone()]), Value::Number(2.0));
        assert_eq!(call("LARGE", &[r.clone(), s(2.0)]), Value::Number(2.0));
        assert_eq!(call("SMALL", &[r.clone(), s(1.0)]), Value::Number(1.0));
        assert_eq!(call("LARGE", &[r.clone(), s(9.0)]), err(ExcelError::Num));
        let empty = range(1, 2, vec![Value::Text("a".into()), Value::Empty]);
        assert_eq!(call("COUNTBLANK", &[empty.clone()]), Value::Number(1.0));
        assert_eq!(call("SUM", &[empty.clone()]), Value::Number(0.0));
        assert_eq!(call("AVERAGE", &[empty.clone()]), err(ExcelError::Div0));
        let nums = range(
            1,
            3,
            vec![Value::Number(2.0), Value::Number(4.0), Value::Number(6.0)],
        );
        assert_eq!(call("VAR", &[nums.clone()]), Value::Number(4.0));
        assert_eq!(call("STDEV", &[nums.clone()]), Value::Number(2.0));
        assert_eq!(call("VARP", &[nums.clone()]), Value::Number(8.0 / 3.0));
        assert_eq!(
            call("STDEVP", &[nums.clone()]),
            Value::Number((8.0_f64 / 3.0).sqrt())
        );
        assert_eq!(call("VAR", &[s(1.0)]), err(ExcelError::Div0));
    }

    #[test]
    fn logical() {
        assert_eq!(call("NOT", &[s(true)]), Value::Bool(false));
        assert_eq!(call("AND", &[s(true), s(1.0)]), Value::Bool(true));
        assert_eq!(call("AND", &[s(true), s(false)]), Value::Bool(false));
        assert_eq!(call("OR", &[s(false), s(0.0)]), Value::Bool(false));
        assert_eq!(call("OR", &[s(false), s(2.0)]), Value::Bool(true));
        assert_eq!(call("XOR", &[s(true), s(true)]), Value::Bool(false));
        assert_eq!(call("XOR", &[s(true), s(false)]), Value::Bool(true));
        assert_eq!(call("AND", &[s("texte")]), err(ExcelError::Value));
        let r = range(
            1,
            3,
            vec![Value::Bool(true), Value::Text("x".into()), Value::Empty],
        );
        assert_eq!(call("AND", &[r.clone()]), Value::Bool(true));
        assert_eq!(call("OR", &[r]), Value::Bool(true));
        assert_eq!(
            call("IFS", &[s(false), s(1.0), s(true), s(2.0)]),
            Value::Number(2.0)
        );
        assert_eq!(call("IFS", &[s(false), s(1.0)]), err(ExcelError::Na));
        assert_eq!(
            call("SWITCH", &[s(2.0), s(1.0), s("un"), s(2.0), s("deux")]),
            Value::Text("deux".into())
        );
        assert_eq!(
            call("SWITCH", &[s(3.0), s(1.0), s("un"), s("autre")]),
            Value::Text("autre".into())
        );
    }

    #[test]
    fn text_functions() {
        assert_eq!(call("LEN", &[s("héllo")]), Value::Number(5.0));
        assert_eq!(
            call("LEFT", &[s("abcdef"), s(2.0)]),
            Value::Text("ab".into())
        );
        assert_eq!(call("LEFT", &[s("abcdef")]), Value::Text("a".into()));
        assert_eq!(
            call("RIGHT", &[s("abcdef"), s(2.0)]),
            Value::Text("ef".into())
        );
        assert_eq!(
            call("MID", &[s("abcdef"), s(2.0), s(3.0)]),
            Value::Text("bcd".into())
        );
        assert_eq!(call("UPPER", &[s("abc")]), Value::Text("ABC".into()));
        assert_eq!(call("LOWER", &[s("ABC")]), Value::Text("abc".into()));
        assert_eq!(
            call("PROPER", &[s("hello world-foo")]),
            Value::Text("Hello World-Foo".into())
        );
        assert_eq!(call("TRIM", &[s("  a   b  ")]), Value::Text("a b".into()));
        assert_eq!(call("FIND", &[s("b"), s("abcabc")]), Value::Number(2.0));
        assert_eq!(call("FIND", &[s("B"), s("abcabc")]), err(ExcelError::Value));
        assert_eq!(call("SEARCH", &[s("B"), s("abcabc")]), Value::Number(2.0));
        assert_eq!(
            call("SEARCH", &[s("b"), s("abcabc"), s(3.0)]),
            Value::Number(5.0)
        );
        assert_eq!(
            call("SUBSTITUTE", &[s("a-b-c"), s("-"), s("+")]),
            Value::Text("a+b+c".into())
        );
        assert_eq!(
            call("SUBSTITUTE", &[s("a-b-c"), s("-"), s("+"), s(2.0)]),
            Value::Text("a-b+c".into())
        );
        assert_eq!(
            call("REPLACE", &[s("abcdef"), s(2.0), s(3.0), s("X")]),
            Value::Text("aXef".into())
        );
        assert_eq!(
            call("CONCAT", &[s("a"), s(1.0), s(true)]),
            Value::Text("a1TRUE".into())
        );
        assert_eq!(
            call("CONCATENATE", &[s("a"), s("b")]),
            Value::Text("ab".into())
        );
        assert_eq!(
            call("TEXTJOIN", &[s("-"), s(true), s("a"), s(""), s("b")]),
            Value::Text("a-b".into())
        );
        assert_eq!(call("EXACT", &[s("abc"), s("ABC")]), Value::Bool(false));
        assert_eq!(
            call("REPT", &[s("ab"), s(3.0)]),
            Value::Text("ababab".into())
        );
        assert_eq!(call("CHAR", &[s(65.0)]), Value::Text("A".into()));
        assert_eq!(call("CODE", &[s("A")]), Value::Number(65.0));
        assert_eq!(call("VALUE", &[s("12.5")]), Value::Number(12.5));
        assert_eq!(call("VALUE", &[s("abc")]), err(ExcelError::Value));
        assert_eq!(call("T", &[s("abc")]), Value::Text("abc".into()));
        assert_eq!(call("T", &[s(12.0)]), Value::Text(String::new()));
        assert_eq!(call("CLEAN", &[s("a\u{1}b")]), Value::Text("ab".into()));
    }

    #[test]
    fn information() {
        assert_eq!(call("ISBLANK", &[s(Value::Empty)]), Value::Bool(true));
        assert_eq!(call("ISBLANK", &[s("")]), Value::Bool(false));
        assert_eq!(call("ISERROR", &[s(ExcelError::Div0)]), Value::Bool(true));
        assert_eq!(call("ISERR", &[s(ExcelError::Na)]), Value::Bool(false));
        assert_eq!(call("ISERR", &[s(ExcelError::Div0)]), Value::Bool(true));
        assert_eq!(call("ISNA", &[s(ExcelError::Na)]), Value::Bool(true));
        assert_eq!(call("ISNUMBER", &[s(1.0)]), Value::Bool(true));
        assert_eq!(call("ISTEXT", &[s("x")]), Value::Bool(true));
        assert_eq!(call("ISLOGICAL", &[s(true)]), Value::Bool(true));
        assert_eq!(call("N", &[s(true)]), Value::Number(1.0));
        assert_eq!(call("N", &[s("x")]), Value::Number(0.0));
        assert_eq!(call("NA", &[]), err(ExcelError::Na));
    }

    #[test]
    fn lookups() {
        // Table 3×2 : clés 1, 2, 3 ; valeurs "un", "deux", "trois".
        let table = range(
            3,
            2,
            vec![
                Value::Number(1.0),
                Value::Text("un".into()),
                Value::Number(2.0),
                Value::Text("deux".into()),
                Value::Number(3.0),
                Value::Text("trois".into()),
            ],
        );
        assert_eq!(
            call("VLOOKUP", &[s(2.0), table.clone(), s(2.0), s(false)]),
            Value::Text("deux".into())
        );
        assert_eq!(
            call("VLOOKUP", &[s(2.5), table.clone(), s(2.0), s(true)]),
            Value::Text("deux".into())
        );
        assert_eq!(
            call("VLOOKUP", &[s(0.5), table.clone(), s(2.0), s(true)]),
            err(ExcelError::Na)
        );
        assert_eq!(
            call("VLOOKUP", &[s(2.0), table.clone(), s(3.0), s(false)]),
            err(ExcelError::Ref)
        );
        assert_eq!(
            call("INDEX", &[table.clone(), s(2.0), s(2.0)]),
            Value::Text("deux".into())
        );
        assert_eq!(
            call("INDEX", &[table.clone(), s(2.0)]),
            err(ExcelError::Value)
        );
        assert_eq!(
            call("INDEX", &[table.clone(), s(4.0), s(1.0)]),
            err(ExcelError::Ref)
        );
        let col = range(
            3,
            1,
            vec![
                Value::Number(10.0),
                Value::Number(20.0),
                Value::Number(30.0),
            ],
        );
        assert_eq!(call("INDEX", &[col.clone(), s(2.0)]), Value::Number(20.0));
        assert_eq!(
            call("MATCH", &[s(20.0), col.clone(), s(0.0)]),
            Value::Number(2.0)
        );
        assert_eq!(
            call("MATCH", &[s(25.0), col.clone(), s(1.0)]),
            Value::Number(2.0)
        );
        assert_eq!(
            call("MATCH", &[s(5.0), col.clone(), s(1.0)]),
            err(ExcelError::Na)
        );
        assert_eq!(
            call("CHOOSE", &[s(2.0), s("a"), s("b"), s("c")]),
            Value::Text("b".into())
        );
        assert_eq!(call("CHOOSE", &[s(5.0), s("a")]), err(ExcelError::Value));
        assert_eq!(call("ROWS", &[table.clone()]), Value::Number(3.0));
        assert_eq!(call("COLUMNS", &[table]), Value::Number(2.0));
    }

    #[test]
    fn unknown_function() {
        assert_eq!(call("NOPE", &[]), err(ExcelError::Name));
    }
}
