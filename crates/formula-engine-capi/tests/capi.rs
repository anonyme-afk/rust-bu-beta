//! Tests d'intégration de l'API C de `formula-engine` : appels directs aux
//! fonctions `extern "C"` comme depuis un programme C.

use std::ffi::{CStr, CString};
use std::ptr;

use formula_engine_capi::*;

fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn new_sheet() -> *mut FormulaSheet {
    let mut status = 0;
    let sheet = unsafe { formula_sheet_new(ptr::null(), &mut status) };
    assert!(!sheet.is_null());
    assert_eq!(status, FormulaStatus::Ok as i32);
    sheet
}

#[test]
fn sheet_formula_recalculation_through_c_abi() {
    let sheet = new_sheet();
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 1, 1, 10.0) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 1, 2, 20.0) },
        FormulaStatus::Ok as i32
    );
    let f = c("=SUM(A1:A2)");
    let mut pos = 0;
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 1, 3, f.as_ptr(), &mut pos) },
        FormulaStatus::Ok as i32
    );
    let f2 = c("=A3*2");
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 2, 3, f2.as_ptr(), ptr::null_mut()) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { formula_sheet_recalculate(sheet) },
        FormulaStatus::Ok as i32
    );

    let mut number = 0.0;
    assert_eq!(
        unsafe { formula_sheet_get_number(sheet, 1, 3, &mut number) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(number, 30.0);
    assert_eq!(
        unsafe { formula_sheet_get_number(sheet, 2, 3, &mut number) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(number, 60.0);

    let mut kind = 0;
    assert_eq!(
        unsafe { formula_sheet_get_kind(sheet, 1, 3, &mut kind) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(kind, FormulaValueKind::Number as i32);

    unsafe { formula_sheet_free(sheet) };
}

#[test]
fn text_bool_error_and_buffer_semantics() {
    let sheet = new_sheet();
    let hello = c("Bonjour é");
    assert_eq!(
        unsafe { formula_sheet_set_text(sheet, 1, 1, hello.as_ptr()) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_bool(sheet, 2, 1, 1) },
        FormulaStatus::Ok as i32
    );
    let f = c("=1/0");
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 3, 1, f.as_ptr(), ptr::null_mut()) },
        FormulaStatus::Ok as i32
    );
    let f2 = c("=\"a\"&\"b\"");
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 4, 1, f2.as_ptr(), ptr::null_mut()) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { formula_sheet_recalculate(sheet) },
        FormulaStatus::Ok as i32
    );

    // Texte : longueur en octets puis lecture dans un tampon.
    let mut len = 0;
    assert_eq!(
        unsafe { formula_sheet_get_text(sheet, 1, 1, ptr::null_mut(), 0, &mut len) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(len, "Bonjour é".len());
    let mut buf = [0_i8; 64];
    assert_eq!(
        unsafe { formula_sheet_get_text(sheet, 1, 1, buf.as_mut_ptr(), buf.len(), &mut len) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap(),
        "Bonjour é"
    );
    // Tampon trop petit : tronqué, NUL terminal, longueur totale.
    let mut small = [0_i8; 4];
    assert_eq!(
        unsafe { formula_sheet_get_text(sheet, 1, 1, small.as_mut_ptr(), small.len(), &mut len) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(len, "Bonjour é".len());
    assert_eq!(
        unsafe { CStr::from_ptr(small.as_ptr()) }.to_str().unwrap(),
        "Bon"
    );

    // Booléen.
    let mut b = -1;
    assert_eq!(
        unsafe { formula_sheet_get_bool(sheet, 2, 1, &mut b) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(b, 1);
    assert_eq!(
        unsafe { formula_sheet_get_number(sheet, 2, 1, &mut 0.0) },
        FormulaStatus::NotANumber as i32
    );

    // Erreur #DIV/0!.
    let mut code = 0;
    assert_eq!(
        unsafe { formula_sheet_get_error(sheet, 3, 1, &mut code) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(code, FormulaErrorCode::Div0 as i32);
    let mut kind = 0;
    assert_eq!(
        unsafe { formula_sheet_get_kind(sheet, 3, 1, &mut kind) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(kind, FormulaValueKind::Error as i32);
    assert_eq!(
        unsafe { formula_sheet_get_text(sheet, 3, 1, buf.as_mut_ptr(), buf.len(), &mut len) },
        FormulaStatus::NotText as i32
    );
    // Cellule sans erreur : code 0.
    assert_eq!(
        unsafe { formula_sheet_get_error(sheet, 1, 1, &mut code) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(code, FormulaErrorCode::None as i32);

    // Résultat texte d'une formule.
    assert_eq!(
        unsafe { formula_sheet_get_text(sheet, 4, 1, buf.as_mut_ptr(), buf.len(), &mut len) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap(),
        "ab"
    );

    unsafe { formula_sheet_free(sheet) };
}

#[test]
fn parse_errors_and_circular_references() {
    let sheet = new_sheet();
    let bad = c("=SUM(");
    let mut pos = 0;
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 1, 1, bad.as_ptr(), &mut pos) },
        FormulaStatus::ParseError as i32
    );
    assert_eq!(pos, 5);

    // Référence circulaire.
    let a = c("=B1");
    let b = c("=A1");
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 1, 1, a.as_ptr(), ptr::null_mut()) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_formula(sheet, 2, 1, b.as_ptr(), ptr::null_mut()) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(
        unsafe { formula_sheet_recalculate(sheet) },
        FormulaStatus::CircularReference as i32
    );
    unsafe { formula_sheet_free(sheet) };
}

#[test]
fn argument_validation() {
    let sheet = new_sheet();
    // Indices hors limites Excel.
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 0, 1, 1.0) },
        FormulaStatus::InvalidCell as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 16_385, 1, 1.0) },
        FormulaStatus::InvalidCell as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 1, 1_048_577, 1.0) },
        FormulaStatus::InvalidCell as i32
    );
    // Nombre non fini.
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 1, 1, f64::NAN) },
        FormulaStatus::InvalidNumber as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_number(sheet, 1, 1, f64::INFINITY) },
        FormulaStatus::InvalidNumber as i32
    );
    // Pointeurs nuls.
    assert_eq!(
        unsafe { formula_sheet_set_number(ptr::null_mut(), 1, 1, 1.0) },
        FormulaStatus::NullPointer as i32
    );
    assert_eq!(
        unsafe { formula_sheet_set_text(sheet, 1, 1, ptr::null()) },
        FormulaStatus::NullPointer as i32
    );
    assert_eq!(
        unsafe { formula_sheet_get_number(sheet, 1, 1, ptr::null_mut()) },
        FormulaStatus::NullPointer as i32
    );
    // UTF-8 invalide.
    let invalid = [0xff_u8 as i8, 0];
    assert_eq!(
        unsafe { formula_sheet_set_text(sheet, 1, 1, invalid.as_ptr()) },
        FormulaStatus::InvalidUtf8 as i32
    );
    // Cellule vide.
    let mut kind = -1;
    assert_eq!(
        unsafe { formula_sheet_get_kind(sheet, 5, 5, &mut kind) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(kind, FormulaValueKind::Empty as i32);
    let mut number = 7.0;
    assert_eq!(
        unsafe { formula_sheet_get_number(sheet, 5, 5, &mut number) },
        FormulaStatus::Ok as i32
    );
    assert_eq!(number, 0.0);
    // Nom de feuille UTF-8.
    let name = c("Budget 2026");
    let mut status = 0;
    let named = unsafe { formula_sheet_new(name.as_ptr(), &mut status) };
    assert!(!named.is_null());
    assert_eq!(status, FormulaStatus::Ok as i32);
    unsafe { formula_sheet_free(named) };
    // Nom invalide (UTF-8).
    let bad_name = [0xc3_u8 as i8, 0];
    let mut status2 = 0;
    let bad = unsafe { formula_sheet_new(bad_name.as_ptr(), &mut status2) };
    assert!(bad.is_null());
    assert_eq!(status2, FormulaStatus::InvalidUtf8 as i32);

    unsafe { formula_sheet_free(sheet) };
}
