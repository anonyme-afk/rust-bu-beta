//! Tests d'intégration : évaluation et sémantique Excel.

use formula_engine::{
    evaluate, evaluate_in, parse_formula, ExcelError, MapResolver, Resolver, Value,
};

fn eval(formula: &str) -> Value {
    let r = MapResolver::new();
    eval_in(formula, &r)
}

fn eval_in(formula: &str, resolver: &MapResolver) -> Value {
    let expr = parse_formula(formula).unwrap_or_else(|e| panic!("parse {formula}: {e}"));
    evaluate(&expr, resolver)
}

fn sample_resolver() -> MapResolver {
    let mut r = MapResolver::new();
    r.set_a1("A1", 10.0)
        .set_a1("A2", 20.0)
        .set_a1("A3", 30.0)
        .set_a1("B1", "Pomme")
        .set_a1("B2", "Banane")
        .set_a1("B3", "Cerise")
        .set_a1("C1", 1.5)
        .set_a1("C2", 2.5)
        .set_a1("C3", 3.5)
        .set_a1("D1", true)
        .set_a1("D2", false)
        .set_a1("E1", "12")
        .set_a1("E2", "abc")
        .set_a1("E3", ExcelError::Div0);
    r.set_name("TaxRate", 0.2);
    r
}

#[test]
fn arithmetic_and_excel_precedence() {
    assert_eq!(eval("=1+2*3"), Value::Number(7.0));
    assert_eq!(eval("=(1+2)*3"), Value::Number(9.0));
    assert_eq!(eval("=2^3^2"), Value::Number(64.0));
    assert_eq!(eval("=-2^2"), Value::Number(4.0));
    assert_eq!(eval("=-(2^2)"), Value::Number(-4.0));
    assert_eq!(eval("=2^-1"), Value::Number(0.5));
    assert_eq!(eval("=50%"), Value::Number(0.5));
    assert_eq!(eval("=200*10%"), Value::Number(20.0));
    assert_eq!(eval("=1+2&3"), Value::Text("33".into()));
    assert_eq!(eval("=1/0"), Value::Error(ExcelError::Div0));
    assert_eq!(eval("=0/0"), Value::Error(ExcelError::Div0));
    assert_eq!(eval("=1e308*10"), Value::Error(ExcelError::Num));
    assert_eq!(eval("=(-2)^0.5"), Value::Error(ExcelError::Num));
    assert_eq!(eval("=0^-1"), Value::Error(ExcelError::Div0));
}

#[test]
fn coercions_follow_excel() {
    let r = sample_resolver();
    // Texte numérique, booléen et vide dans un contexte arithmétique.
    assert_eq!(eval_in("=E1+1", &r), Value::Number(13.0));
    assert_eq!(eval_in("=E2+1", &r), Value::Error(ExcelError::Value));
    assert_eq!(eval_in("=D1+D2", &r), Value::Number(1.0));
    assert_eq!(eval_in("=Z99+5", &r), Value::Number(5.0));
    // Concaténation.
    assert_eq!(eval_in("=E1&\"€\"", &r), Value::Text("12€".into()));
    assert_eq!(eval_in("=D1&\"\"", &r), Value::Text("TRUE".into()));
    assert_eq!(eval_in("=Z99&\"x\"", &r), Value::Text("x".into()));
    // Propagation d'erreur.
    assert_eq!(eval_in("=E3+1", &r), Value::Error(ExcelError::Div0));
    assert_eq!(eval_in("=SUM(E1:E3)", &r), Value::Error(ExcelError::Div0));
}

#[test]
fn comparisons_follow_excel() {
    let r = sample_resolver();
    assert_eq!(eval_in("=\"a\"=\"A\"", &r), Value::Bool(true));
    assert_eq!(eval_in("=\"a\"<>\"A\"", &r), Value::Bool(false));
    assert_eq!(eval_in("=1<\"a\"", &r), Value::Bool(true));
    assert_eq!(eval_in("=\"a\"<TRUE", &r), Value::Bool(true));
    assert_eq!(eval_in("=1=TRUE", &r), Value::Bool(false));
    assert_eq!(eval_in("=Z99=0", &r), Value::Bool(true));
    assert_eq!(eval_in("=Z99=\"\"", &r), Value::Bool(true));
    assert_eq!(eval_in("=Z99=FALSE", &r), Value::Bool(true));
    assert_eq!(eval_in("=A1>=10", &r), Value::Bool(true));
    assert_eq!(eval_in("=B1=\"pomme\"", &r), Value::Bool(true));
    assert_eq!(eval_in("=A1<>A2", &r), Value::Bool(true));
    // Comparaison chaînée : (1=1)=TRUE.
    assert_eq!(eval("=1=1=TRUE"), Value::Bool(true));
}

#[test]
fn references_names_and_ranges() {
    let r = sample_resolver();
    assert_eq!(eval_in("=A1+A2+A3", &r), Value::Number(60.0));
    assert_eq!(eval_in("=SUM(A1:A3)", &r), Value::Number(60.0));
    assert_eq!(eval_in("=SUM($A$1:$A$3)", &r), Value::Number(60.0));
    assert_eq!(eval_in("=SUM(A1:C3)", &r), Value::Number(67.5));
    assert_eq!(eval_in("=A1*TaxRate", &r), Value::Number(2.0));
    assert_eq!(eval_in("=Inconnu", &r), Value::Error(ExcelError::Name));
    assert_eq!(eval_in("=A1:A3", &r), Value::Error(ExcelError::Value));
    assert_eq!(eval_in("=Z99", &r), Value::Empty);
    assert_eq!(eval_in("=Z99&\"\"", &r), Value::Text(String::new()));
}

#[test]
fn lazy_conditionals() {
    let r = sample_resolver();
    assert_eq!(
        eval_in("=IF(A1=10,\"dix\",\"autre\")", &r),
        Value::Text("dix".into())
    );
    assert_eq!(
        eval_in("=IF(A1>100,\"grand\",\"petit\")", &r),
        Value::Text("petit".into())
    );
    // La branche non prise n'est pas évaluée (pas de #DIV/0!).
    assert_eq!(eval_in("=IF(TRUE,1,1/0)", &r), Value::Number(1.0));
    assert_eq!(eval_in("=IF(FALSE,1/0,2)", &r), Value::Number(2.0));
    assert_eq!(eval_in("=IF(FALSE,1)", &r), Value::Bool(false));
    assert_eq!(eval_in("=IF(1/0,1,2)", &r), Value::Error(ExcelError::Div0));
    assert_eq!(
        eval_in("=IFERROR(1/0,\"secours\")", &r),
        Value::Text("secours".into())
    );
    assert_eq!(eval_in("=IFERROR(A1,\"secours\")", &r), Value::Number(10.0));
    assert_eq!(
        eval_in("=IFNA(#N/A,\"secours\")", &r),
        Value::Text("secours".into())
    );
    assert_eq!(
        eval_in("=IFNA(1/0,\"secours\")", &r),
        Value::Error(ExcelError::Div0)
    );
    assert_eq!(
        eval_in("=IFS(A1>100,1,A1>=10,2,TRUE,3)", &r),
        Value::Number(2.0)
    );
    assert_eq!(
        eval_in("=SWITCH(B1,\"Pomme\",1,\"Banane\",2,\"autre\")", &r),
        Value::Number(1.0)
    );
    assert_eq!(
        eval_in("=SWITCH(B2,\"Pomme\",1,\"Banane\",2,\"autre\")", &r),
        Value::Number(2.0)
    );
    assert_eq!(
        eval_in("=SWITCH(B3,\"Pomme\",1,\"Banane\",2,\"autre\")", &r),
        Value::Text("autre".into())
    );
}

#[test]
fn statistics_over_ranges() {
    let r = sample_resolver();
    assert_eq!(eval_in("=SUM(A1:C3)", &r), Value::Number(67.5));
    assert_eq!(eval_in("=AVERAGE(A1:A3)", &r), Value::Number(20.0));
    assert_eq!(eval_in("=COUNT(A1:E3)", &r), Value::Number(6.0));
    // COUNTA compte tout sauf le vide : 3 nombres + 3 textes + 3 nombres
    // + 2 booléens + 3 cellules E1:E3 (dont une erreur) = 14.
    assert_eq!(eval_in("=COUNTA(A1:E3)", &r), Value::Number(14.0));
    assert_eq!(eval_in("=COUNTBLANK(A1:Z1)", &r), Value::Number(21.0));
    assert_eq!(eval_in("=MIN(A1:C3)", &r), Value::Number(1.5));
    assert_eq!(eval_in("=MAX(A1:C3)", &r), Value::Number(30.0));
    assert_eq!(eval_in("=MEDIAN(A1:A3)", &r), Value::Number(20.0));
    assert_eq!(eval_in("=LARGE(A1:A3,2)", &r), Value::Number(20.0));
    assert_eq!(eval_in("=SMALL(A1:A3,1)", &r), Value::Number(10.0));
    assert_eq!(eval_in("=PRODUCT(A1:A3)", &r), Value::Number(6000.0));
    assert_eq!(eval_in("=VAR(A1:A3)", &r), Value::Number(100.0));
    assert_eq!(eval_in("=STDEV(A1:A3)", &r), Value::Number(10.0));
    // SUM ignore les textes et booléens des plages.
    assert_eq!(eval_in("=SUM(A1:D1)", &r), Value::Number(11.5));
    // SUM propage l'erreur d'une plage.
    assert_eq!(eval_in("=SUM(E1:E3)", &r), Value::Error(ExcelError::Div0));
    // COUNT ignore l'erreur et les textes dans une plage (même « 12 »).
    assert_eq!(eval_in("=COUNT(E1:E3)", &r), Value::Number(0.0));
    // En argument direct, un texte numérique est coercé et compte.
    assert_eq!(eval_in("=COUNT(\"12\",\"abc\",1)", &r), Value::Number(2.0));
}

#[test]
fn logical_functions() {
    let r = sample_resolver();
    assert_eq!(eval_in("=AND(A1>5,A2<25)", &r), Value::Bool(true));
    assert_eq!(eval_in("=AND(A1>5,A2>25)", &r), Value::Bool(false));
    assert_eq!(eval_in("=OR(A1>100,A2>15)", &r), Value::Bool(true));
    assert_eq!(eval_in("=NOT(D1)", &r), Value::Bool(false));
    assert_eq!(eval_in("=XOR(D1,D2)", &r), Value::Bool(true));
    assert_eq!(eval_in("=XOR(D1,D1)", &r), Value::Bool(false));
    assert_eq!(eval_in("=AND(D1:D2)", &r), Value::Bool(false));
    assert_eq!(eval_in("=OR(D1:D2)", &r), Value::Bool(true));
    assert_eq!(eval_in("=TRUE()", &r), Value::Bool(true));
    assert_eq!(eval_in("=FALSE()", &r), Value::Bool(false));
}

#[test]
fn text_functions_integration() {
    let r = sample_resolver();
    assert_eq!(eval_in("=LEFT(B1,3)", &r), Value::Text("Pom".into()));
    assert_eq!(eval_in("=RIGHT(B2,4)", &r), Value::Text("nane".into()));
    assert_eq!(eval_in("=MID(B3,2,3)", &r), Value::Text("eri".into()));
    assert_eq!(eval_in("=LEN(B1)", &r), Value::Number(5.0));
    assert_eq!(
        eval_in("=UPPER(B1)&\"-\"&LOWER(B2)", &r),
        Value::Text("POMME-banane".into())
    );
    assert_eq!(
        eval_in("=PROPER(\"hello world\")", &r),
        Value::Text("Hello World".into())
    );
    assert_eq!(
        eval_in("=TRIM(\"  a   b  \")", &r),
        Value::Text("a b".into())
    );
    assert_eq!(eval_in("=SEARCH(\"AN\",B2)", &r), Value::Number(2.0));
    assert_eq!(eval_in("=FIND(\"an\",B2)", &r), Value::Number(2.0));
    assert_eq!(
        eval_in("=SUBSTITUTE(B1,\"m\",\"MM\")", &r),
        Value::Text("PoMMMMe".into())
    );
    assert_eq!(
        eval_in("=SUBSTITUTE(B1,\"m\",\"MM\",1)", &r),
        Value::Text("PoMMme".into())
    );
    assert_eq!(
        eval_in("=REPLACE(B1,1,1,\"C\")", &r),
        Value::Text("Comme".into())
    );
    assert_eq!(
        eval_in("=CONCAT(B1,\" \",B2)", &r),
        Value::Text("Pomme Banane".into())
    );
    assert_eq!(
        eval_in("=TEXTJOIN(\", \",TRUE,B1,\"\",B2,B3)", &r),
        Value::Text("Pomme, Banane, Cerise".into())
    );
    assert_eq!(eval_in("=EXACT(B1,\"Pomme\")", &r), Value::Bool(true));
    assert_eq!(eval_in("=EXACT(B1,\"pomme\")", &r), Value::Bool(false));
    assert_eq!(eval_in("=REPT(\"ab\",3)", &r), Value::Text("ababab".into()));
    assert_eq!(eval_in("=VALUE(E1)+1", &r), Value::Number(13.0));
    assert_eq!(eval_in("=CODE(\"A\")", &r), Value::Number(65.0));
    assert_eq!(eval_in("=CHAR(65)", &r), Value::Text("A".into()));
}

#[test]
fn lookup_functions_integration() {
    let r = sample_resolver();
    assert_eq!(
        eval_in("=VLOOKUP(\"Banane\",B1:C3,2,FALSE)", &r),
        Value::Number(2.5)
    );
    assert_eq!(
        eval_in("=VLOOKUP(\"Cerise\",B1:C3,2,FALSE)", &r),
        Value::Number(3.5)
    );
    assert_eq!(
        eval_in("=VLOOKUP(\"Fraise\",B1:C3,2,FALSE)", &r),
        Value::Error(ExcelError::Na)
    );
    // Approximation sur une plage triée : clés 10, 20, 30 en colonne A.
    assert_eq!(eval_in("=VLOOKUP(25,A1:C3,3,TRUE)", &r), Value::Number(2.5));
    assert_eq!(
        eval_in("=VLOOKUP(5,A1:C3,3,TRUE)", &r),
        Value::Error(ExcelError::Na)
    );
    assert_eq!(eval_in("=INDEX(A1:A3,2)", &r), Value::Number(20.0));
    assert_eq!(
        eval_in("=INDEX(A1:C3,2,2)", &r),
        Value::Text("Banane".into())
    );
    assert_eq!(eval_in("=MATCH(30,A1:A3,0)", &r), Value::Number(3.0));
    assert_eq!(eval_in("=MATCH(25,A1:A3,1)", &r), Value::Number(2.0));
    assert_eq!(
        eval_in("=CHOOSE(2,\"un\",\"deux\",\"trois\")", &r),
        Value::Text("deux".into())
    );
    assert_eq!(eval_in("=ROWS(A1:C3)", &r), Value::Number(3.0));
    assert_eq!(eval_in("=COLUMNS(A1:C3)", &r), Value::Number(3.0));
    assert_eq!(
        eval_in("=HLOOKUP(10,A1:C3,2,FALSE)", &r),
        Value::Number(20.0)
    );
    assert_eq!(
        eval_in("=HLOOKUP(20,A1:C3,2,FALSE)", &r),
        Value::Error(ExcelError::Na)
    );
}

#[test]
fn information_functions() {
    let r = sample_resolver();
    assert_eq!(eval_in("=ISBLANK(Z99)", &r), Value::Bool(true));
    assert_eq!(eval_in("=ISBLANK(A1)", &r), Value::Bool(false));
    assert_eq!(eval_in("=ISERROR(E3)", &r), Value::Bool(true));
    assert_eq!(eval_in("=ISERR(E3)", &r), Value::Bool(true));
    assert_eq!(eval_in("=ISERR(NA())", &r), Value::Bool(false));
    assert_eq!(eval_in("=ISNA(NA())", &r), Value::Bool(true));
    assert_eq!(eval_in("=ISNA(E3)", &r), Value::Bool(false));
    assert_eq!(eval_in("=ISNUMBER(A1)", &r), Value::Bool(true));
    assert_eq!(eval_in("=ISTEXT(B1)", &r), Value::Bool(true));
    assert_eq!(eval_in("=ISLOGICAL(D1)", &r), Value::Bool(true));
    assert_eq!(eval_in("=N(D1)", &r), Value::Number(1.0));
    assert_eq!(eval_in("=N(B1)", &r), Value::Number(0.0));
}

#[test]
fn rounding_end_to_end() {
    assert_eq!(eval("=ROUND(2.5,0)"), Value::Number(3.0));
    assert_eq!(eval("=ROUND(-2.5,0)"), Value::Number(-3.0));
    assert_eq!(eval("=ROUND(2.675,2)"), Value::Number(2.68));
    assert_eq!(eval("=ROUND(1234.5678,2)"), Value::Number(1234.57));
    assert_eq!(eval("=ROUND(1234.5678,-2)"), Value::Number(1200.0));
    assert_eq!(eval("=ROUNDUP(1.01,1)"), Value::Number(1.1));
    assert_eq!(eval("=ROUNDDOWN(1.99,1)"), Value::Number(1.9));
    assert_eq!(eval("=INT(-1.5)"), Value::Number(-2.0));
    assert_eq!(eval("=TRUNC(-1.5)"), Value::Number(-1.0));
    assert_eq!(eval("=MOD(10,3)"), Value::Number(1.0));
    assert_eq!(eval("=MOD(-10,3)"), Value::Number(2.0));
    assert_eq!(eval("=MOD(10,-3)"), Value::Number(-2.0));
    assert_eq!(eval("=CEILING(2.1,1)"), Value::Number(3.0));
    assert_eq!(eval("=FLOOR(2.9,1)"), Value::Number(2.0));
    assert_eq!(eval("=MROUND(7,5)"), Value::Number(5.0));
}

#[test]
fn multi_sheet_resolver() {
    struct Multi;
    impl Resolver for Multi {
        fn cell(&self, sheet: Option<&str>, col: u32, row: u32) -> Value {
            match (sheet, col, row) {
                (Some("Ventes"), 1, 1) => Value::Number(100.0),
                (Some("Ventes"), 1, 2) => Value::Number(150.0),
                (Some("Ventes"), 2, 1) => Value::Number(0.2),
                (None, 1, 1) => Value::Number(5.0),
                (Some("Inconnue"), _, _) => Value::Error(ExcelError::Ref),
                _ => Value::Empty,
            }
        }
        fn defined_name(&self, name: &str) -> Option<Value> {
            (name == "TVA").then_some(Value::Number(0.2))
        }
    }
    let expr = parse_formula("SUM(Ventes!A1:A2)*(1+TVA)").unwrap();
    assert_eq!(evaluate(&expr, &Multi), Value::Number(300.0));
    let expr = parse_formula("Ventes!A1+A1").unwrap();
    assert_eq!(evaluate(&expr, &Multi), Value::Number(105.0));
    let expr = parse_formula("A1*2").unwrap();
    assert_eq!(
        evaluate_in(&expr, &Multi, Some("Ventes")),
        Value::Number(200.0)
    );
    let expr = parse_formula("Inconnue!A1").unwrap();
    assert_eq!(evaluate(&expr, &Multi), Value::Error(ExcelError::Ref));
}

#[test]
fn unknown_functions_and_arity() {
    let r = MapResolver::new();
    assert_eq!(eval_in("=NOPE(1)", &r), Value::Error(ExcelError::Name));
    assert_eq!(eval_in("=SQRT()", &r), Value::Error(ExcelError::Value));
    assert_eq!(eval_in("=IF(TRUE)", &r), Value::Error(ExcelError::Value));
    assert_eq!(
        eval_in("=IF(TRUE,1,2,3)", &r),
        Value::Error(ExcelError::Value)
    );
}
