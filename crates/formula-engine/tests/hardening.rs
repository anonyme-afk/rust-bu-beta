//! Tests de durcissement de `formula-engine` : cohérence du catalogue de
//! fonctions, cas limites Excel, débordements, profondeur de récursion,
//! propriétés arithmétiques et aller-retour AST ↔ texte sur des expressions
//! générées aléatoirement (générateur déterministe, sans dépendance).

use formula_engine::{
    evaluate, parse_formula, BinaryOp, CellRef, ExcelError, Expr, MapResolver, Reference, UnaryOp,
    Value, FUNCTIONS,
};

/// Générateur pseudo-aléatoire déterministe (LCG 64 bits).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn eval_str(formula: &str) -> Value {
    let expr = parse_formula(formula).unwrap_or_else(|e| panic!("parse {formula}: {e}"));
    evaluate(&expr, &MapResolver::new())
}

#[test]
fn function_catalog_is_exactly_the_implemented_set() {
    // 105 fonctions, noms uniques et triés.
    assert_eq!(FUNCTIONS.len(), 105);
    let mut sorted = FUNCTIONS.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 105, "noms dupliqués dans FUNCTIONS");
    assert_eq!(sorted, FUNCTIONS, "FUNCTIONS doit être trié");

    // Chaque fonction du catalogue est reconnue par l'évaluateur : appelée
    // sans argument, elle ne retourne jamais #NAME? (au pire #VALUE!, un
    // résultat ou une autre erreur).
    let r = MapResolver::new();
    for name in FUNCTIONS {
        let formula = format!("{name}()");
        let expr = parse_formula(&formula).unwrap_or_else(|e| panic!("parse {formula}: {e}"));
        let value = evaluate(&expr, &r);
        assert_ne!(
            value,
            Value::Error(ExcelError::Name),
            "fonction du catalogue non reconnue : {name}"
        );
    }
    // Une fonction absente retourne #NAME?.
    assert_eq!(
        eval_str("FONCTION_INEXISTANTE()"),
        Value::Error(ExcelError::Name)
    );
}

#[test]
fn excel_edge_cases_power() {
    assert_eq!(eval_str("0^0"), Value::Error(ExcelError::Num));
    assert_eq!(eval_str("POWER(0,0)"), Value::Error(ExcelError::Num));
    assert_eq!(eval_str("0^-1"), Value::Error(ExcelError::Div0));
    assert_eq!(eval_str("POWER(0,-1)"), Value::Error(ExcelError::Div0));
    assert_eq!(eval_str("POWER(-1,0.5)"), Value::Error(ExcelError::Num));
    assert_eq!(eval_str("POWER(2,10)"), Value::Number(1024.0));
    assert_eq!(eval_str("POWER(10,308)"), Value::Number(1e308));
    assert_eq!(eval_str("POWER(10,309)"), Value::Error(ExcelError::Num));
}

#[test]
fn combinatorial_functions_do_not_overflow_or_hang() {
    // Résultats finis.
    assert_eq!(eval_str("COMBIN(5,2)"), Value::Number(10.0));
    assert_eq!(eval_str("COMBIN(52,5)"), Value::Number(2_598_960.0));
    assert_eq!(eval_str("COMBIN(10,0)"), Value::Number(1.0));
    assert_eq!(eval_str("PERMUT(5,2)"), Value::Number(20.0));
    // Débordements : sortie rapide en #NUM! (aucune boucle longue).
    assert_eq!(eval_str("COMBIN(2000,1000)"), Value::Error(ExcelError::Num));
    assert_eq!(
        eval_str("COMBIN(1000000000000,500000000000)"),
        Value::Error(ExcelError::Num)
    );
    assert_eq!(
        eval_str("PERMUT(1000000000,1000000000)"),
        Value::Error(ExcelError::Num)
    );
    // Erreurs d'arguments.
    assert_eq!(eval_str("COMBIN(-1,0)"), Value::Error(ExcelError::Num));
    assert_eq!(eval_str("COMBIN(3,5)"), Value::Error(ExcelError::Num));
    assert_eq!(eval_str("PERMUT(3,5)"), Value::Error(ExcelError::Num));
    // Factorielle bornée.
    assert!(!eval_str("FACT(170)").is_error());
    assert_eq!(eval_str("FACT(171)"), Value::Error(ExcelError::Num));
    assert_eq!(eval_str("FACT(-1)"), Value::Error(ExcelError::Num));
}

#[test]
fn gcd_lcm_and_large_arguments() {
    assert_eq!(eval_str("GCD(12,18)"), Value::Number(6.0));
    assert_eq!(eval_str("LCM(4,6)"), Value::Number(12.0));
    assert_eq!(eval_str("GCD(0,0)"), Value::Number(0.0));
    assert_eq!(eval_str("GCD(-1,5)"), Value::Error(ExcelError::Num));
    // LCM dont le produit dépasse u64 → #NUM!, sans panique.
    // (10^19 et 9×10^18 sont exactement représentables en f64 ; leur PPCM
    // vaut 9×10^19, au-delà de u64::MAX.)
    assert_eq!(
        eval_str("LCM(10000000000000000000,9000000000000000000)"),
        Value::Error(ExcelError::Num)
    );
}

#[test]
fn text_functions_with_extreme_arguments() {
    // Aucun débordement d'indice ni allocation déraisonnable.
    assert_eq!(eval_str("LEFT(\"abc\",1E300)"), Value::Text("abc".into()));
    assert_eq!(eval_str("RIGHT(\"abc\",1E300)"), Value::Text("abc".into()));
    assert_eq!(eval_str("MID(\"abc\",1E300,1)"), Value::Text(String::new()));
    assert_eq!(eval_str("MID(\"abc\",1,1E300)"), Value::Text("abc".into()));
    assert_eq!(
        eval_str("REPLACE(\"abc\",1,1E300,\"x\")"),
        Value::Text("x".into())
    );
    assert_eq!(
        eval_str("REPT(\"ab\",1000000000)"),
        Value::Error(ExcelError::Value)
    );
    assert_eq!(eval_str("REPT(\"ab\",3)"), Value::Text("ababab".into()));
    assert_eq!(eval_str("CHAR(0)"), Value::Error(ExcelError::Value));
    assert_eq!(eval_str("CHAR(256)"), Value::Error(ExcelError::Value));
    assert_eq!(eval_str("CODE(\"\")"), Value::Error(ExcelError::Value));
    assert_eq!(eval_str("FIND(\"\",\"abc\")"), Value::Number(1.0));
    assert_eq!(eval_str("SEARCH(\"\",\"abc\",2)"), Value::Number(2.0));
}

#[test]
fn number_parsing_validates_thousands_separators() {
    assert_eq!(eval_str("VALUE(\"1,234\")"), Value::Number(1234.0));
    assert_eq!(
        eval_str("VALUE(\"12,345,678\")"),
        Value::Number(12_345_678.0)
    );
    assert_eq!(eval_str("VALUE(\"1,234.5\")"), Value::Number(1234.5));
    assert_eq!(eval_str("VALUE(\"-1,000\")"), Value::Number(-1000.0));
    assert_eq!(eval_str("VALUE(\"50%\")"), Value::Number(0.5));
    assert_eq!(eval_str("VALUE(\" 12 \")"), Value::Number(12.0));
    // Groupements invalides : rejetés au lieu d'être « réparés ».
    assert_eq!(eval_str("VALUE(\"1,5\")"), Value::Error(ExcelError::Value));
    assert_eq!(
        eval_str("VALUE(\"12,34\")"),
        Value::Error(ExcelError::Value)
    );
    assert_eq!(
        eval_str("VALUE(\"1,23,456\")"),
        Value::Error(ExcelError::Value)
    );
    assert_eq!(eval_str("VALUE(\"1,\")"), Value::Error(ExcelError::Value));
    assert_eq!(eval_str("VALUE(\",5\")"), Value::Error(ExcelError::Value));
    assert_eq!(
        eval_str("VALUE(\"1,,000\")"),
        Value::Error(ExcelError::Value)
    );
    assert_eq!(
        eval_str("VALUE(\"1,234,56\")"),
        Value::Error(ExcelError::Value)
    );
    assert_eq!(eval_str("VALUE(\"NaN\")"), Value::Error(ExcelError::Value));
    assert_eq!(eval_str("VALUE(\"inf\")"), Value::Error(ExcelError::Value));
    assert_eq!(eval_str("VALUE(\"\")"), Value::Error(ExcelError::Value));
    // En contexte arithmétique direct.
    assert_eq!(eval_str("\"1,234\"+0"), Value::Number(1234.0));
    assert_eq!(eval_str("\"1,5\"+0"), Value::Error(ExcelError::Value));
}

#[test]
fn parser_depth_limit_prevents_stack_overflow() {
    let deep = format!("{}1{}", "(".repeat(300), ")".repeat(300));
    let err = parse_formula(&deep).unwrap_err();
    assert!(err.to_string().contains("imbriquée"), "{err}");
    let ok = format!("{}1{}", "(".repeat(60), ")".repeat(60));
    assert_eq!(eval_str(&ok), Value::Number(1.0));
    let unary = format!("{}1", "-".repeat(300));
    assert!(parse_formula(&unary).is_err());
    let unary_ok = format!("{}1", "-".repeat(60));
    assert_eq!(eval_str(&unary_ok), Value::Number(1.0));
    let calls = format!("SUM({}1{})", "ABS(".repeat(300), ")".repeat(300));
    assert!(parse_formula(&calls).is_err());
}

#[test]
fn arithmetic_properties_against_rust_math() {
    let mut rng = Rng::new(0xC0FFEE);
    for _ in 0..300 {
        let a = rng.below(4001) as i64 - 2000;
        let b = rng.below(4001) as i64 - 2000;
        let fa = a as f64;
        let fb = b as f64;
        assert_eq!(eval_str(&format!("{a}+{b}")), Value::Number(fa + fb));
        assert_eq!(eval_str(&format!("{a}-{b}")), Value::Number(fa - fb));
        assert_eq!(eval_str(&format!("{a}*{b}")), Value::Number(fa * fb));
        if b != 0 {
            assert_eq!(eval_str(&format!("{a}/{b}")), Value::Number(fa / fb));
            // MOD : même signe que le diviseur, |r| < |b|.
            match eval_str(&format!("MOD({a},{b})")) {
                Value::Number(r) => {
                    assert!(r.abs() < fb.abs(), "MOD({a},{b}) = {r}");
                    if r != 0.0 {
                        assert_eq!(
                            r.is_sign_negative(),
                            fb.is_sign_negative(),
                            "signe MOD({a},{b})"
                        );
                    }
                    let expected = fa - fb * (fa / fb).floor();
                    assert!((r - expected).abs() < 1e-9);
                }
                other => panic!("MOD({a},{b}) = {other:?}"),
            }
            // QUOTIENT : troncature vers zéro.
            assert_eq!(
                eval_str(&format!("QUOTIENT({a},{b})")),
                Value::Number((fa / fb).trunc())
            );
        }
        // Comparaisons.
        assert_eq!(eval_str(&format!("{a}<={b}")), Value::Bool(a <= b));
        assert_eq!(eval_str(&format!("{a}<>{b}")), Value::Bool(a != b));
        // MIN / MAX / ABS.
        assert_eq!(
            eval_str(&format!("MAX({a},{b})")),
            Value::Number(fa.max(fb))
        );
        assert_eq!(
            eval_str(&format!("MIN({a},{b})")),
            Value::Number(fa.min(fb))
        );
        assert_eq!(eval_str(&format!("ABS({a})")), Value::Number(fa.abs()));
        // ROUND(x, 0) : demi-valeurs hors de zéro.
        let x = (rng.below(200_001) as f64 - 100_000.0) / 100.0;
        let sign = if x < 0.0 { -1.0 } else { 1.0 };
        let expected = sign * (x.abs() + 0.5).floor();
        assert_eq!(
            eval_str(&format!("ROUND({x},0)")),
            Value::Number(expected),
            "ROUND({x},0)"
        );
    }
}

fn gen_string(rng: &mut Rng) -> String {
    match rng.below(5) {
        0 => "a".into(),
        1 => "b\"c".into(),
        2 => "x y".into(),
        3 => String::new(),
        _ => "é-1".into(),
    }
}

fn gen_expr(rng: &mut Rng, depth: u32) -> Expr {
    let choice = if depth == 0 {
        rng.below(4)
    } else {
        rng.below(12)
    };
    match choice {
        // Nombres positifs uniquement : un littéral négatif s'affiche « -12 »
        // et se ré-analyse en Unary(Neg, 12) (même texte canonique, même
        // sémantique ; cas couvert par `negative_literals_share_canonical_text`).
        0 => Expr::Number(rng.below(101) as f64),
        1 => Expr::String(gen_string(rng)),
        2 => Expr::Bool(rng.below(2) == 0),
        3 => Expr::Reference(Reference {
            sheet: None,
            cell: CellRef::new(1 + rng.below(26) as u32, 1 + rng.below(100) as u32),
        }),
        4 => Expr::Range {
            sheet: None,
            start: CellRef::new(1, 1),
            end: CellRef::new(1 + rng.below(3) as u32, 1 + rng.below(5) as u32),
        },
        5 => Expr::Unary {
            op: if rng.below(2) == 0 {
                UnaryOp::Neg
            } else {
                UnaryOp::Plus
            },
            operand: Box::new(gen_expr(rng, depth - 1)),
        },
        6 => Expr::Percent(Box::new(gen_expr(rng, depth - 1))),
        7 => {
            let ops = [
                BinaryOp::Add,
                BinaryOp::Sub,
                BinaryOp::Mul,
                BinaryOp::Div,
                BinaryOp::Pow,
                BinaryOp::Concat,
                BinaryOp::Eq,
                BinaryOp::Ne,
                BinaryOp::Lt,
                BinaryOp::Le,
                BinaryOp::Gt,
                BinaryOp::Ge,
            ];
            Expr::Binary {
                op: ops[rng.below(ops.len() as u64) as usize],
                left: Box::new(gen_expr(rng, depth - 1)),
                right: Box::new(gen_expr(rng, depth - 1)),
            }
        }
        8 => {
            let names = ["SUM", "IF", "ROUND", "ABS", "CONCAT"];
            Expr::Call {
                name: names[rng.below(names.len() as u64) as usize].into(),
                args: vec![gen_expr(rng, depth - 1), gen_expr(rng, depth - 1)],
            }
        }
        9 => Expr::Error(ExcelError::Div0),
        10 => Expr::Name("TaxRate".into()),
        _ => Expr::Reference(Reference {
            sheet: Some("Data".into()),
            cell: CellRef::new(2, 3),
        }),
    }
}

#[test]
fn ast_display_parse_roundtrip_on_random_expressions() {
    let mut rng = Rng::new(0x5EED_1234);
    for i in 0..3000 {
        let expr = gen_expr(&mut rng, 3);
        let printed = expr.to_string();
        let reparsed = parse_formula(&printed)
            .unwrap_or_else(|e| panic!("itération {i}: parse de {printed:?} : {e}"));
        assert_eq!(reparsed, expr, "itération {i}: {printed}");
        assert_eq!(
            reparsed.to_string(),
            printed,
            "itération {i}: affichage instable"
        );
    }
}

#[test]
fn negative_literals_share_canonical_text() {
    // Number(-12) et Unary(Neg, Number(12)) ont le même texte canonique et
    // la même sémantique ; la ré-analyse produit la forme Unary.
    let literal = Expr::Number(-12.0);
    let unary = Expr::Unary {
        op: UnaryOp::Neg,
        operand: Box::new(Expr::Number(12.0)),
    };
    assert_eq!(literal.to_string(), "-12");
    assert_eq!(unary.to_string(), "-12");
    let reparsed = parse_formula("-12").unwrap();
    assert_eq!(reparsed, unary);
    let r = MapResolver::new();
    assert_eq!(evaluate(&literal, &r), evaluate(&unary, &r));
    assert_eq!(evaluate(&reparsed, &r), Value::Number(-12.0));
}
