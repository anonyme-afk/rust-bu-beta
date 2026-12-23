//! Tests d'intégration : feuille, dépendances, recalcul, cycles.

use formula_engine::{CellPos, ExcelError, RecalcError, Sheet, SheetError, Value};

fn assert_close(actual: Value, expected: f64) {
    match actual {
        Value::Number(n) => assert!(
            (n - expected).abs() < 1e-9,
            "valeur {n} ≠ {expected} attendue"
        ),
        other => panic!("nombre attendu, obtenu {other:?}"),
    }
}

#[test]
fn recalculates_in_dependency_order() {
    let mut s = Sheet::new("Feuil1");
    // Formules déclarées avant leurs dépendances (ordre volontairement inversé).
    s.set_formula(1, 1, "=B1*2").unwrap(); // A1 dépend de B1
    s.set_formula(2, 1, "=C1+1").unwrap(); // B1 dépend de C1
    s.set_value(3, 1, 5.0); // C1
    s.recalculate().unwrap();
    assert_eq!(s.get_value(3, 1), Value::Number(5.0));
    assert_eq!(s.get_value(2, 1), Value::Number(6.0));
    assert_eq!(s.get_value(1, 1), Value::Number(12.0));
}

#[test]
fn range_dependencies() {
    let mut s = Sheet::new("Budget");
    s.set_formula(1, 4, "=SUM(A1:A3)").unwrap(); // A4 = somme
    s.set_formula(1, 3, "=A1*2").unwrap(); // A3 dépend de A1
    s.set_formula(1, 2, "=A1+1").unwrap(); // A2 dépend de A1
    s.set_value(1, 1, 10.0); // A1
    s.recalculate().unwrap();
    assert_eq!(s.get_value(1, 2), Value::Number(11.0));
    assert_eq!(s.get_value(1, 3), Value::Number(20.0));
    assert_eq!(s.get_value(1, 4), Value::Number(41.0));
    // Modification d'une entrée → recalcul complet cohérent.
    s.set_value(1, 1, 100.0);
    s.recalculate().unwrap();
    assert_eq!(s.get_value(1, 2), Value::Number(101.0));
    assert_eq!(s.get_value(1, 3), Value::Number(200.0));
    assert_eq!(s.get_value(1, 4), Value::Number(401.0));
}

#[test]
fn errors_propagate_through_sheet() {
    let mut s = Sheet::new("F");
    s.set_value(1, 1, 0.0);
    s.set_formula(1, 2, "=10/A1").unwrap();
    s.set_formula(1, 3, "=A2+1").unwrap();
    s.set_formula(1, 4, "=IFERROR(A3,\"protégé\")").unwrap();
    s.recalculate().unwrap();
    assert_eq!(s.get_value(1, 2), Value::Error(ExcelError::Div0));
    assert_eq!(s.get_value(1, 3), Value::Error(ExcelError::Div0));
    assert_eq!(s.get_value(1, 4), Value::Text("protégé".into()));
    // Correction de l'entrée → plus d'erreur.
    s.set_value(1, 1, 2.0);
    s.recalculate().unwrap();
    assert_eq!(s.get_value(1, 2), Value::Number(5.0));
    assert_eq!(s.get_value(1, 3), Value::Number(6.0));
    assert_eq!(s.get_value(1, 4), Value::Number(6.0));
}

#[test]
fn detects_cycles() {
    let mut s = Sheet::new("F");
    s.set_formula(1, 1, "=B1").unwrap();
    s.set_formula(2, 1, "=C1").unwrap();
    s.set_formula(3, 1, "=A1").unwrap();
    match s.recalculate() {
        Err(RecalcError::CircularReference { cycle }) => {
            assert_eq!(
                cycle,
                vec![CellPos::new(1, 1), CellPos::new(2, 1), CellPos::new(3, 1)]
            );
        }
        other => panic!("cycle attendu, obtenu {other:?}"),
    }
    // Une cellule saine qui dépend du cycle reste non calculée mais aucune
    // valeur partielle n'est écrite.
    s.set_formula(4, 1, "=A1+1").unwrap();
    assert!(matches!(
        s.recalculate(),
        Err(RecalcError::CircularReference { .. })
    ));
    assert_eq!(s.get_value(4, 1), Value::Empty);
}

#[test]
fn detects_self_reference_and_cycle_through_range() {
    let mut s = Sheet::new("F");
    s.set_formula(1, 1, "=A1+1").unwrap();
    let err = s.recalculate().unwrap_err();
    assert!(err.to_string().contains("A1"));

    let mut s = Sheet::new("F");
    s.set_formula(1, 1, "=SUM(A1:A3)").unwrap();
    assert!(matches!(
        s.recalculate(),
        Err(RecalcError::CircularReference { .. })
    ));

    // Cycle indirect via plage : A1 = SOMME(B1:B2), B2 = A1.
    let mut s = Sheet::new("F");
    s.set_formula(1, 1, "=SUM(B1:B2)").unwrap();
    s.set_value(2, 1, 4.0);
    s.set_formula(2, 2, "=A1*2").unwrap();
    assert!(matches!(
        s.recalculate(),
        Err(RecalcError::CircularReference { .. })
    ));
}

#[test]
fn replacing_formula_by_value_breaks_cycle() {
    let mut s = Sheet::new("F");
    s.set_formula(1, 1, "=B1").unwrap();
    s.set_formula(2, 1, "=A1").unwrap();
    assert!(s.recalculate().is_err());
    s.set_value(2, 1, 5.0);
    s.recalculate().unwrap();
    assert_eq!(s.get_value(1, 1), Value::Number(5.0));
}

#[test]
fn formula_parse_error_is_reported_and_cell_unchanged() {
    let mut s = Sheet::new("F");
    s.set_value(1, 1, 42.0);
    let err = s.set_formula(1, 1, "=SUM(").unwrap_err();
    assert!(matches!(err, SheetError::Formula { col: 1, row: 1, .. }));
    assert!(err.to_string().contains("A1"));
    assert!(std::error::Error::source(&err).is_some());
    assert_eq!(s.get_value(1, 1), Value::Number(42.0));
    assert!(s.formula_cells().is_empty());
}

#[test]
fn sheet_qualified_references_in_sheet() {
    let mut s = Sheet::new("Data");
    s.set_value(1, 1, 4.0);
    s.set_formula(2, 1, "=Data!A1*2").unwrap();
    s.set_formula(3, 1, "=Autre!A1").unwrap();
    s.recalculate().unwrap();
    assert_eq!(s.get_value(2, 1), Value::Number(8.0));
    assert_eq!(s.get_value(3, 1), Value::Error(ExcelError::Ref));
}

#[test]
fn realistic_invoice_sheet() {
    let mut s = Sheet::new("Facture");
    // En-têtes : quantités en A, prix unitaires en B, lignes 2..=4.
    s.set_value(1, 2, 3.0);
    s.set_value(2, 2, 12.5);
    s.set_value(1, 3, 2.0);
    s.set_value(2, 3, 49.9);
    s.set_value(1, 4, 10.0);
    s.set_value(2, 4, 0.99);
    // Montants par ligne en C, sous-total en C5, remise en C6, TVA en C7, total C8.
    for row in 2..=4 {
        s.set_formula(3, row, &format!("=A{row}*B{row}")).unwrap();
    }
    s.set_formula(3, 5, "=ROUND(SUM(C2:C4),2)").unwrap();
    s.set_formula(3, 6, "=IF(C5>100,C5*5%,0)").unwrap();
    s.set_formula(3, 7, "=ROUND((C5-C6)*20%,2)").unwrap();
    s.set_formula(3, 8, "=C5-C6+C7").unwrap();
    s.recalculate().unwrap();
    assert_close(s.get_value(3, 2), 37.5);
    assert_close(s.get_value(3, 3), 99.8);
    assert_close(s.get_value(3, 4), 9.9);
    assert_close(s.get_value(3, 5), 147.2);
    assert_close(s.get_value(3, 6), 7.36);
    assert_close(s.get_value(3, 7), 27.97);
    assert_close(s.get_value(3, 8), 167.81);
}

#[test]
fn lookup_sheet_with_index_match() {
    let mut s = Sheet::new("Produits");
    let data = [
        ("A1", "Pomme"),
        ("B1", "1.2"),
        ("A2", "Banane"),
        ("B2", "0.5"),
        ("A3", "Cerise"),
        ("B3", "4.0"),
    ];
    for (a1, v) in data {
        let col = if a1.starts_with('A') { 1 } else { 2 };
        let row: u32 = a1[1..].parse().unwrap();
        match v.parse::<f64>() {
            Ok(n) => s.set_value(col, row, n),
            Err(_) => s.set_value(col, row, v),
        }
    }
    s.set_formula(4, 1, "=INDEX(B1:B3,MATCH(\"Cerise\",A1:A3,0))")
        .unwrap();
    s.set_formula(4, 2, "=VLOOKUP(\"Banane\",A1:B3,2,FALSE)")
        .unwrap();
    s.recalculate().unwrap();
    assert_eq!(s.get_value(4, 1), Value::Number(4.0));
    assert_eq!(s.get_value(4, 2), Value::Number(0.5));
}

#[test]
fn empty_sheet_recalculation() {
    let mut s = Sheet::new("Vide");
    assert!(s.is_empty());
    s.recalculate().unwrap();
    assert_eq!(s.get_value(1, 1), Value::Empty);
    assert!(s.cell(1, 1).is_none());
    assert!(s.formula_cells().is_empty());
}
