//! # formula-engine-capi
//!
//! Interface C stable (FFI) pour le crate [`formula_engine`].
//!
//! ## Conventions
//!
//! - Codes de statut [`FormulaStatus`] (`0` = succès, négatif = erreur).
//! - Type opaque [`FormulaSheet`] créé par [`formula_sheet_new`] et libéré
//!   par [`formula_sheet_free`].
//! - Toute fonction vérifie ses pointeurs (`FORMULA_NULL_POINTER`) et
//!   intercepte les paniques (`FORMULA_PANIC`).
//! - Les chaînes sont en UTF-8, terminées par NUL. La lecture d'un texte
//!   suit la convention `snprintf` : troncature sûre avec NUL terminal et
//!   longueur totale écrite dans `out_len`.
//! - Les indices de cellule sont 1-based (`A1` = colonne 1, ligne 1).
//!
//! L'en-tête C correspondant est `include/formula_engine.h`.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

use core::ffi::c_char;
use core::ffi::CStr;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use formula_engine::{CellRef, ExcelError, RecalcError, Sheet, SheetError, Value};

/// Code de statut retourné par les fonctions de l'API C.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaStatus {
    /// Succès.
    Ok = 0,
    /// Un pointeur requis était nul.
    NullPointer = -1,
    /// Indice de cellule hors des limites Excel (colonne 1..=16384,
    /// ligne 1..=1048576).
    InvalidCell = -2,
    /// La formule est syntaxiquement invalide (position dans `out_position`).
    ParseError = -3,
    /// Référence circulaire détectée pendant le recalcul.
    CircularReference = -4,
    /// Panique interne interceptée.
    Panic = -5,
    /// La cellule ne contient pas un nombre.
    NotANumber = -6,
    /// La cellule ne contient pas un booléen.
    NotABoolean = -7,
    /// La cellule contient une erreur Excel (voir `formula_sheet_get_error`).
    NotText = -8,
    /// Chaîne d'entrée invalide (UTF-8 ou NUL interne).
    InvalidUtf8 = -9,
    /// Nombre invalide (NaN ou infini).
    InvalidNumber = -10,
}

/// Type de valeur d'une cellule, tel que retourné par
/// [`formula_sheet_get_kind`].
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaValueKind {
    /// Cellule vide.
    Empty = 0,
    /// Nombre.
    Number = 1,
    /// Texte.
    Text = 2,
    /// Booléen.
    Bool = 3,
    /// Erreur Excel.
    Error = 4,
}

/// Codes d'erreur Excel (mêmes valeurs que dans `formula_engine.h`).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaErrorCode {
    /// Pas d'erreur.
    None = 0,
    /// `#NULL!`
    Null = 1,
    /// `#DIV/0!`
    Div0 = 2,
    /// `#VALUE!`
    Value = 3,
    /// `#REF!`
    Ref = 4,
    /// `#NAME?`
    Name = 5,
    /// `#NUM!`
    Num = 6,
    /// `#N/A`
    Na = 7,
}

fn error_code(e: ExcelError) -> i32 {
    let code = match e {
        ExcelError::Null => FormulaErrorCode::Null,
        ExcelError::Div0 => FormulaErrorCode::Div0,
        ExcelError::Value => FormulaErrorCode::Value,
        ExcelError::Ref => FormulaErrorCode::Ref,
        ExcelError::Name => FormulaErrorCode::Name,
        ExcelError::Num => FormulaErrorCode::Num,
        ExcelError::Na => FormulaErrorCode::Na,
    };
    code as i32
}

fn kind_of(value: &Value) -> FormulaValueKind {
    match value {
        Value::Empty => FormulaValueKind::Empty,
        Value::Number(_) => FormulaValueKind::Number,
        Value::Text(_) => FormulaValueKind::Text,
        Value::Bool(_) => FormulaValueKind::Bool,
        Value::Error(_) => FormulaValueKind::Error,
    }
}

/// Feuille de calcul (type opaque côté C).
pub struct FormulaSheet {
    sheet: Sheet,
}

/// # Safety
///
/// `out` doit être nul ou pointer vers un `i32` inscriptible.
unsafe fn write_status(out: *mut i32, status: FormulaStatus) {
    if !out.is_null() {
        // SAFETY : `out` est non nul et aligné (contrat C).
        unsafe { out.write(status as i32) };
    }
}

fn guard<F: FnOnce() -> FormulaStatus>(f: F) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(status) => status as i32,
        Err(_) => FormulaStatus::Panic as i32,
    }
}

fn check_cell(col: u32, row: u32) -> bool {
    (1..=CellRef::MAX_COL).contains(&col) && (1..=CellRef::MAX_ROW).contains(&row)
}

/// Lit une chaîne C en UTF-8. Retourne `None` si le pointeur est nul ou si
/// le contenu n'est pas de l'UTF-8 valide.
///
/// # Safety
///
/// `ptr` doit être nul ou pointer vers une chaîne C valide.
unsafe fn read_cstr(ptr: *const c_char) -> Result<Option<String>, FormulaStatus> {
    if ptr.is_null() {
        return Ok(None);
    }
    // SAFETY : `ptr` est non nul et pointe vers une chaîne terminée par NUL.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    match cstr.to_str() {
        Ok(s) => Ok(Some(s.to_owned())),
        Err(_) => Err(FormulaStatus::InvalidUtf8),
    }
}

/// Crée une feuille de calcul. `name` peut être `NULL` (nom par défaut
/// « Feuil1 »).
///
/// Retourne `NULL` en cas d'erreur (code dans `out_status`, qui peut être
/// `NULL`). L'objet doit être libéré avec [`formula_sheet_free`].
///
/// # Safety
///
/// `name` doit être nul ou une chaîne C valide ; `out_status` doit être nul
/// ou pointer vers un `i32` inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_new(
    name: *const c_char,
    out_status: *mut i32,
) -> *mut FormulaSheet {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let name = match unsafe { read_cstr(name) } {
            Ok(Some(s)) => s,
            Ok(None) => "Feuil1".to_string(),
            Err(status) => return (ptr::null_mut(), status),
        };
        let sheet = Box::new(FormulaSheet {
            sheet: Sheet::new(name),
        });
        (Box::into_raw(sheet), FormulaStatus::Ok)
    }));
    match result {
        Ok((ptr, status)) => {
            // SAFETY : `out_status` est nul ou inscriptible.
            unsafe { write_status(out_status, status) };
            ptr
        }
        Err(_) => {
            // SAFETY : idem.
            unsafe { write_status(out_status, FormulaStatus::Panic) };
            ptr::null_mut()
        }
    }
}

/// Libère une feuille créée par [`formula_sheet_new`]. `NULL` est accepté.
///
/// # Safety
///
/// `sheet` doit être nul ou un pointeur retourné par [`formula_sheet_new`]
/// non encore libéré.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_free(sheet: *mut FormulaSheet) {
    if sheet.is_null() {
        return;
    }
    // SAFETY : provient de `Box::into_raw`, libéré une seule fois.
    drop(unsafe { Box::from_raw(sheet) });
}

/// Écrit un nombre dans une cellule (`col`, `row` 1-based).
///
/// # Safety
///
/// `sheet` doit être un pointeur valide.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_set_number(
    sheet: *mut FormulaSheet,
    col: u32,
    row: u32,
    value: f64,
) -> i32 {
    if sheet.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    if !value.is_finite() {
        return FormulaStatus::InvalidNumber as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &mut *sheet };
    guard(|| {
        s.sheet.set_value(col, row, value);
        FormulaStatus::Ok
    })
}

/// Écrit un texte UTF-8 dans une cellule.
///
/// # Safety
///
/// `sheet` doit être valide ; `text` doit être une chaîne C valide non nulle.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_set_text(
    sheet: *mut FormulaSheet,
    col: u32,
    row: u32,
    text: *const c_char,
) -> i32 {
    if sheet.is_null() || text.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    let text = match unsafe { read_cstr(text) } {
        Ok(Some(s)) => s,
        Ok(None) => return FormulaStatus::NullPointer as i32,
        Err(status) => return status as i32,
    };
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &mut *sheet };
    guard(|| {
        s.sheet.set_value(col, row, text);
        FormulaStatus::Ok
    })
}

/// Écrit un booléen dans une cellule (`0` = faux, toute autre valeur = vrai).
///
/// # Safety
///
/// `sheet` doit être un pointeur valide.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_set_bool(
    sheet: *mut FormulaSheet,
    col: u32,
    row: u32,
    value: i32,
) -> i32 {
    if sheet.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &mut *sheet };
    guard(|| {
        s.sheet.set_value(col, row, value != 0);
        FormulaStatus::Ok
    })
}

/// Compile et installe une formule dans une cellule.
///
/// En cas d'erreur de syntaxe, `FORMULA_PARSE_ERROR` est retourné et la
/// position (en octets) est écrite dans `out_position` s'il est non nul.
/// La cellule n'est pas modifiée en cas d'échec.
///
/// # Safety
///
/// `sheet` doit être valide ; `formula` doit être une chaîne C valide non
/// nulle ; `out_position` doit être nul ou pointer vers un `usize`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_set_formula(
    sheet: *mut FormulaSheet,
    col: u32,
    row: u32,
    formula: *const c_char,
    out_position: *mut usize,
) -> i32 {
    if sheet.is_null() || formula.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    let formula = match unsafe { read_cstr(formula) } {
        Ok(Some(s)) => s,
        Ok(None) => return FormulaStatus::NullPointer as i32,
        Err(status) => return status as i32,
    };
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &mut *sheet };
    guard(|| match s.sheet.set_formula(col, row, &formula) {
        Ok(()) => FormulaStatus::Ok,
        Err(SheetError::Formula { source, .. }) => {
            let position = match &source {
                formula_engine::FormulaError::Lex(e) => e.position,
                formula_engine::FormulaError::Parse(e) => e.position,
            };
            if !out_position.is_null() {
                // SAFETY : `out_position` est non nul et inscriptible.
                unsafe { out_position.write(position) };
            }
            FormulaStatus::ParseError
        }
    })
}

/// Recalcule toutes les formules de la feuille.
///
/// Retourne `FORMULA_CIRCULAR_REFERENCE` si les dépendances forment un cycle.
///
/// # Safety
///
/// `sheet` doit être un pointeur valide.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_recalculate(sheet: *mut FormulaSheet) -> i32 {
    if sheet.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &mut *sheet };
    guard(|| match s.sheet.recalculate() {
        Ok(()) => FormulaStatus::Ok,
        Err(RecalcError::CircularReference { .. }) => FormulaStatus::CircularReference,
    })
}

/// Écrit le type de valeur d'une cellule dans `out_kind`.
///
/// # Safety
///
/// `sheet` doit être valide ; `out_kind` doit pointer vers un `i32`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_get_kind(
    sheet: *const FormulaSheet,
    col: u32,
    row: u32,
    out_kind: *mut i32,
) -> i32 {
    if sheet.is_null() || out_kind.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &*sheet };
    guard(|| {
        let value = s.sheet.get_value(col, row);
        // SAFETY : `out_kind` est non nul et inscriptible.
        unsafe { out_kind.write(kind_of(&value) as i32) };
        FormulaStatus::Ok
    })
}

/// Lit la valeur numérique d'une cellule (`FORMULA_NOT_A_NUMBER` pour un
/// texte, un booléen ou une erreur ; une cellule vide vaut `0`).
///
/// # Safety
///
/// `sheet` doit être valide ; `out_value` doit pointer vers un `f64`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_get_number(
    sheet: *const FormulaSheet,
    col: u32,
    row: u32,
    out_value: *mut f64,
) -> i32 {
    if sheet.is_null() || out_value.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &*sheet };
    guard(|| match s.sheet.get_value(col, row) {
        Value::Number(n) => {
            // SAFETY : `out_value` est non nul et inscriptible.
            unsafe { out_value.write(n) };
            FormulaStatus::Ok
        }
        Value::Empty => {
            // SAFETY : idem.
            unsafe { out_value.write(0.0) };
            FormulaStatus::Ok
        }
        _ => FormulaStatus::NotANumber,
    })
}

/// Lit la valeur booléenne d'une cellule (`0`/`1`) ; une cellule vide vaut
/// `0`, tout autre type retourne `FORMULA_NOT_A_BOOLEAN`.
///
/// # Safety
///
/// `sheet` doit être valide ; `out_value` doit pointer vers un `i32`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_get_bool(
    sheet: *const FormulaSheet,
    col: u32,
    row: u32,
    out_value: *mut i32,
) -> i32 {
    if sheet.is_null() || out_value.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &*sheet };
    guard(|| match s.sheet.get_value(col, row) {
        Value::Bool(b) => {
            // SAFETY : `out_value` est non nul et inscriptible.
            unsafe { out_value.write(i32::from(b)) };
            FormulaStatus::Ok
        }
        Value::Empty => {
            // SAFETY : idem.
            unsafe { out_value.write(0) };
            FormulaStatus::Ok
        }
        _ => FormulaStatus::NotABoolean,
    })
}

/// Écrit le code d'erreur Excel d'une cellule (`0` si la cellule ne contient
/// pas d'erreur).
///
/// # Safety
///
/// `sheet` doit être valide ; `out_code` doit pointer vers un `i32`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_get_error(
    sheet: *const FormulaSheet,
    col: u32,
    row: u32,
    out_code: *mut i32,
) -> i32 {
    if sheet.is_null() || out_code.is_null() {
        return FormulaStatus::NullPointer as i32;
    }
    if !check_cell(col, row) {
        return FormulaStatus::InvalidCell as i32;
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &*sheet };
    guard(|| {
        let code = match s.sheet.get_value(col, row) {
            Value::Error(e) => error_code(e),
            _ => FormulaErrorCode::None as i32,
        };
        // SAFETY : `out_code` est non nul et inscriptible.
        unsafe { out_code.write(code) };
        FormulaStatus::Ok
    })
}

/// Lit la représentation texte d'une cellule dans `buffer` (convention
/// `snprintf` : troncature sûre avec NUL terminal, longueur totale dans
/// `out_len`).
///
/// Retourne `FORMULA_NOT_TEXT` si la cellule contient une erreur Excel.
/// `buffer` peut être `NULL` si `capacity` vaut 0.
///
/// # Safety
///
/// `sheet` doit être valide ; `buffer` doit être nul ou pointer vers
/// `capacity` octets inscriptibles ; `out_len` doit pointer vers un `usize`
/// inscriptible.
#[no_mangle]
pub unsafe extern "C" fn formula_sheet_get_text(
    sheet: *const FormulaSheet,
    col: u32,
    row: u32,
    buffer: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
) -> i32 {
    if sheet.is_null()
        || out_len.is_null()
        || (buffer.is_null() && capacity > 0)
        || !check_cell(col, row)
    {
        return if sheet.is_null() || out_len.is_null() || (buffer.is_null() && capacity > 0) {
            FormulaStatus::NullPointer as i32
        } else {
            FormulaStatus::InvalidCell as i32
        };
    }
    // SAFETY : `sheet` est valide pendant l'appel.
    let s = unsafe { &*sheet };
    guard(|| {
        let text = match s.sheet.get_value(col, row) {
            Value::Error(_) => return FormulaStatus::NotText,
            Value::Empty => String::new(),
            other => match other.as_text() {
                Ok(t) => t,
                Err(_) => return FormulaStatus::NotText,
            },
        };
        let bytes = text.as_bytes();
        // SAFETY : `out_len` est non nul et inscriptible.
        unsafe { out_len.write(bytes.len()) };
        if !buffer.is_null() && capacity > 0 {
            let copy_len = bytes.len().min(capacity - 1);
            // SAFETY : `buffer` dispose de `capacity` octets ; écriture de
            // `copy_len <= capacity - 1` octets puis du NUL terminal.
            unsafe {
                ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.cast::<u8>(), copy_len);
                buffer.add(copy_len).write(0);
            }
        }
        FormulaStatus::Ok
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_sheet_is_rejected() {
        assert_eq!(
            unsafe { formula_sheet_recalculate(ptr::null_mut()) },
            FormulaStatus::NullPointer as i32
        );
        assert_eq!(
            unsafe { formula_sheet_get_kind(ptr::null(), 1, 1, ptr::null_mut()) },
            FormulaStatus::NullPointer as i32
        );
        unsafe { formula_sheet_free(ptr::null_mut()) };
    }
}
