//! Tests d'intégration : parseur, AST, affichage canonique, dépendances.

use formula_engine::{
    parse_formula, tokenize, BinaryOp, CellRef, Dependency, ExcelError, Expr, UnaryOp,
};

#[test]
fn display_roundtrip_is_stable() {
    let formulas = [
        "=1+2*3",
        "=(1+2)*3",
        "=1-(2-3)",
        "=1-2-3",
        "=2^3^2",
        "=-2^2",
        "=2^-1",
        "=-(2^3)",
        "=(1+2)%",
        "=1+2%",
        "=\"a\"\"b\"&\"c\"",
        "=IF(A1>0,\"oui\",\"non\")",
        "=SUM(A1:B2,$C$3,Data!D4)",
        "='Mon onglet'!A1:B2",
        "=VLOOKUP(A1,$A$1:$B$10,2,FALSE)",
        "=ROUND(SUM(A1:A10)/COUNT(A1:A10),2)",
        "=A1<=B1",
        "=A1<>B1",
        "=TRUE",
        "=#DIV/0!",
        "=TaxRate*100",
        "=IFERROR(1/0,0)",
        "=CONCAT(UPPER(LEFT(A1,3)),\"-\",TRIM(B1))",
    ];
    for formula in formulas {
        let expr = parse_formula(formula).unwrap();
        let printed = expr.to_string();
        let reparsed = parse_formula(&printed).unwrap();
        assert_eq!(expr, reparsed, "aller-retour pour {formula} → {printed}");
        assert_eq!(
            printed,
            reparsed.to_string(),
            "affichage stable pour {formula}"
        );
    }
}

#[test]
fn canonical_display_examples() {
    let cases = [
        ("=sum( a1 : a10 ) * 2", "SUM(A1:A10)*2"),
        ("= if(true,1,2)", "IF(TRUE,1,2)"),
        ("=1 + 2 * 3", "1+2*3"),
        ("=(1 + 2) * 3", "(1+2)*3"),
        ("=1-(2-3)", "1-(2-3)"),
        ("=--2", "--2"),
        ("=a1&\"-\"&b1", "A1&\"-\"&B1"),
        ("=Data!A1+1", "Data!A1+1"),
    ];
    for (input, expected) in cases {
        assert_eq!(
            parse_formula(input).unwrap().to_string(),
            expected,
            "{input}"
        );
    }
}

#[test]
fn precedence_tree_structure() {
    // 1+2*3 = 1+(2*3)
    let expr = parse_formula("1+2*3").unwrap();
    match expr {
        Expr::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } => {
            assert_eq!(*left, Expr::Number(1.0));
            assert!(matches!(
                *right,
                Expr::Binary {
                    op: BinaryOp::Mul,
                    ..
                }
            ));
        }
        other => panic!("arbre inattendu : {other:?}"),
    }

    // Comparaison moins prioritaire que l'arithmétique : A1+1>B1*2.
    let expr = parse_formula("A1+1>B1*2").unwrap();
    match expr {
        Expr::Binary {
            op: BinaryOp::Gt,
            left,
            right,
        } => {
            assert!(matches!(
                *left,
                Expr::Binary {
                    op: BinaryOp::Add,
                    ..
                }
            ));
            assert!(matches!(
                *right,
                Expr::Binary {
                    op: BinaryOp::Mul,
                    ..
                }
            ));
        }
        other => panic!("arbre inattendu : {other:?}"),
    }

    // Concaténation entre comparaison et addition : 1&2+3 = 1&(2+3).
    let expr = parse_formula("1&2+3").unwrap();
    assert!(matches!(
        expr,
        Expr::Binary {
            op: BinaryOp::Concat,
            ..
        }
    ));

    // -2^2 = (-2)^2 (Excel).
    let expr = parse_formula("-2^2").unwrap();
    match expr {
        Expr::Binary {
            op: BinaryOp::Pow,
            left,
            ..
        } => assert!(matches!(
            *left,
            Expr::Unary {
                op: UnaryOp::Neg,
                ..
            }
        )),
        other => panic!("arbre inattendu : {other:?}"),
    }
}

#[test]
fn references_and_dependencies() {
    let expr = parse_formula("SUM(A1:B3)+C4*Data!$D$5+TaxRate").unwrap();
    let deps = expr.dependencies(Some("Main"));
    assert_eq!(
        deps,
        vec![
            Dependency::Range {
                sheet: Some("Main".into()),
                start_col: 1,
                start_row: 1,
                end_col: 2,
                end_row: 3,
            },
            Dependency::Cell {
                sheet: Some("Main".into()),
                col: 3,
                row: 4,
            },
            Dependency::Cell {
                sheet: Some("Data".into()),
                col: 4,
                row: 5,
            },
            Dependency::Name("TaxRate".into()),
        ]
    );
    // Plage inversée : normalisée dans les dépendances.
    let expr = parse_formula("SUM(B3:A1)").unwrap();
    assert_eq!(
        expr.dependencies(None),
        vec![Dependency::Range {
            sheet: None,
            start_col: 1,
            start_row: 1,
            end_col: 2,
            end_row: 3,
        }]
    );
}

#[test]
fn cell_ref_limits() {
    assert_eq!(CellRef::parse("A1").unwrap().to_a1(), "A1");
    assert_eq!(
        CellRef::parse("$XFD$1048576").unwrap().to_a1(),
        "$XFD$1048576"
    );
    assert!(CellRef::parse("XFE1").is_none());
    assert!(CellRef::parse("A1048577").is_none());
}

#[test]
fn lexer_tokens() {
    let tokens = tokenize("=SUM(A1:A2,1.5)").unwrap();
    assert_eq!(tokens.len(), 8);
    assert_eq!(tokens[0].start, 1);
}

#[test]
fn error_reporting_positions() {
    let err = parse_formula("=1+SUM(A1,").unwrap_err();
    let text = err.to_string();
    assert!(text.contains("position"));
    let err = parse_formula("=1+~2").unwrap_err();
    assert!(matches!(err, formula_engine::FormulaError::Lex(_)));
    assert_eq!(ExcelError::parse("#n/a"), Some(ExcelError::Na));
    assert_eq!(ExcelError::Div0.as_str(), "#DIV/0!");
}

#[test]
fn serde_roundtrip_when_enabled() {
    #[cfg(feature = "serde")]
    {
        let expr = parse_formula("=SUM(A1:B2)*2").unwrap();
        let json = serde_json::to_string(&expr).unwrap();
        let back: Expr = serde_json::from_str(&json).unwrap();
        assert_eq!(expr, back);
    }
}
