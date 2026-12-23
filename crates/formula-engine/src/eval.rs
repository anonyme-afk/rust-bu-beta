//! Évaluation des expressions.

use std::cmp::Ordering;

use crate::ast::{BinaryOp, CellRef, Expr, Reference, UnaryOp};
use crate::error::ExcelError;
use crate::functions::{self, Operand, RangeData};
use crate::resolver::Resolver;
use crate::value::{compare_values, Value};

/// Évalue une expression sur la feuille courante (`sheet = None`).
///
/// ```
/// use formula_engine::{evaluate, parse_formula, MapResolver, Value};
///
/// let mut resolver = MapResolver::new();
/// resolver.set_a1("A1", 10.0).set_a1("A2", 20.0);
/// let expr = parse_formula("=SUM(A1:A2)*2").unwrap();
/// assert_eq!(evaluate(&expr, &resolver), Value::Number(60.0));
/// ```
#[must_use]
pub fn evaluate(expr: &Expr, resolver: &dyn Resolver) -> Value {
    evaluate_in(expr, resolver, None)
}

/// Évalue une expression en indiquant le nom de la feuille courante (utilisé
/// pour résoudre les plages et pour les références qualifiées).
#[must_use]
pub fn evaluate_in(expr: &Expr, resolver: &dyn Resolver, current_sheet: Option<&str>) -> Value {
    Evaluator {
        resolver,
        sheet: current_sheet,
    }
    .eval(expr)
}

struct Evaluator<'a> {
    resolver: &'a dyn Resolver,
    sheet: Option<&'a str>,
}

impl<'a> Evaluator<'a> {
    fn sheet_for<'b>(&'b self, explicit: Option<&'b str>) -> Option<&'b str> {
        match explicit {
            Some(s) => Some(s),
            None => self.sheet,
        }
    }

    fn eval_reference(&self, reference: &Reference) -> Value {
        let sheet = self.sheet_for(reference.sheet.as_deref());
        self.resolver
            .cell(sheet, reference.cell.col, reference.cell.row)
    }

    fn eval_range(&self, sheet: Option<&str>, start: CellRef, end: CellRef) -> Operand {
        let sheet = self.sheet_for(sheet);
        let (c0, c1) = (start.col.min(end.col), start.col.max(end.col));
        let (r0, r1) = (start.row.min(end.row), start.row.max(end.row));
        let values = self.resolver.range(sheet, start, end);
        Operand::Range(RangeData {
            rows: r1 - r0 + 1,
            cols: c1 - c0 + 1,
            values,
        })
    }

    fn eval_operand(&self, expr: &Expr) -> Operand {
        match expr {
            Expr::Range { sheet, start, end } => self.eval_range(sheet.as_deref(), *start, *end),
            _ => Operand::Scalar(self.eval(expr)),
        }
    }

    fn eval(&self, expr: &Expr) -> Value {
        match expr {
            Expr::Number(n) => Value::Number(*n),
            Expr::String(s) => Value::Text(s.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Error(e) => Value::Error(*e),
            Expr::Reference(r) => self.eval_reference(r),
            Expr::Range { sheet, start, end } => {
                match self.eval_range(sheet.as_deref(), *start, *end) {
                    Operand::Range(r) if r.values.len() == 1 => r.values[0].clone(),
                    Operand::Range(_) => Value::Error(ExcelError::Value),
                    Operand::Scalar(v) => v,
                }
            }
            Expr::Name(name) => self
                .resolver
                .defined_name(name)
                .unwrap_or(Value::Error(ExcelError::Name)),
            Expr::Unary { op, operand } => {
                let v = self.eval(operand);
                if let Some(e) = v.as_error() {
                    return Value::Error(e);
                }
                match v.as_number() {
                    Ok(n) => match op {
                        UnaryOp::Plus => Value::Number(n),
                        UnaryOp::Neg => Value::Number(-n),
                    },
                    Err(e) => Value::Error(e),
                }
            }
            Expr::Percent(operand) => {
                let v = self.eval(operand);
                match v.as_number() {
                    Ok(n) => finite(n / 100.0),
                    Err(e) => Value::Error(e),
                }
            }
            Expr::Binary { op, left, right } => self.eval_binary(*op, left, right),
            Expr::Call { name, args } => self.eval_call(name, args),
        }
    }

    fn eval_binary(&self, op: BinaryOp, left: &Expr, right: &Expr) -> Value {
        let l = self.eval(left);
        let r = self.eval(right);
        if let Some(e) = l.as_error() {
            return Value::Error(e);
        }
        if let Some(e) = r.as_error() {
            return Value::Error(e);
        }
        match op {
            BinaryOp::Concat => match (l.as_text(), r.as_text()) {
                (Ok(a), Ok(b)) => Value::Text(a + &b),
                (Err(e), _) | (_, Err(e)) => Value::Error(e),
            },
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => {
                let ord = match compare_values(&l, &r) {
                    Ok(o) => o,
                    Err(e) => return Value::Error(e),
                };
                let result = match op {
                    BinaryOp::Eq => ord == Ordering::Equal,
                    BinaryOp::Ne => ord != Ordering::Equal,
                    BinaryOp::Lt => ord == Ordering::Less,
                    BinaryOp::Le => ord != Ordering::Greater,
                    BinaryOp::Gt => ord == Ordering::Greater,
                    BinaryOp::Ge => ord != Ordering::Less,
                    _ => unreachable!(),
                };
                Value::Bool(result)
            }
            _ => {
                let (a, b) = match (l.as_number(), r.as_number()) {
                    (Ok(a), Ok(b)) => (a, b),
                    (Err(e), _) | (_, Err(e)) => return Value::Error(e),
                };
                match op {
                    BinaryOp::Add => finite(a + b),
                    BinaryOp::Sub => finite(a - b),
                    BinaryOp::Mul => finite(a * b),
                    BinaryOp::Div => {
                        if b == 0.0 {
                            Value::Error(ExcelError::Div0)
                        } else {
                            finite(a / b)
                        }
                    }
                    BinaryOp::Pow => {
                        if a == 0.0 && b < 0.0 {
                            Value::Error(ExcelError::Div0)
                        } else if (a == 0.0 && b == 0.0) || (a < 0.0 && b.fract() != 0.0) {
                            Value::Error(ExcelError::Num)
                        } else {
                            finite(a.powf(b))
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    fn eval_call(&self, name: &str, args: &[Expr]) -> Value {
        let upper = name.to_ascii_uppercase();
        match upper.as_str() {
            "IF" => {
                if args.len() < 2 || args.len() > 3 {
                    return Value::Error(ExcelError::Value);
                }
                let cond = self.eval(&args[0]);
                let cond = match cond.as_bool() {
                    Ok(b) => b,
                    Err(e) => return Value::Error(e),
                };
                if cond {
                    self.eval(&args[1])
                } else if let Some(else_expr) = args.get(2) {
                    self.eval(else_expr)
                } else {
                    Value::Bool(false)
                }
            }
            "IFERROR" => {
                if args.len() != 2 {
                    return Value::Error(ExcelError::Value);
                }
                let value = self.eval(&args[0]);
                if value.is_error() {
                    self.eval(&args[1])
                } else {
                    value
                }
            }
            "IFNA" => {
                if args.len() != 2 {
                    return Value::Error(ExcelError::Value);
                }
                let value = self.eval(&args[0]);
                if value == Value::Error(ExcelError::Na) {
                    self.eval(&args[1])
                } else {
                    value
                }
            }
            _ => {
                let operands: Vec<Operand> = args.iter().map(|a| self.eval_operand(a)).collect();
                functions::call(&upper, &operands)
            }
        }
    }
}

fn finite(v: f64) -> Value {
    if v.is_finite() {
        Value::Number(v)
    } else {
        Value::Error(ExcelError::Num)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_formula;
    use crate::resolver::MapResolver;

    fn eval_with(formula: &str, resolver: &MapResolver) -> Value {
        let expr = parse_formula(formula).unwrap();
        evaluate(&expr, resolver)
    }

    #[test]
    fn arithmetic_and_precedence() {
        let r = MapResolver::new();
        assert_eq!(eval_with("1+2*3", &r), Value::Number(7.0));
        assert_eq!(eval_with("(1+2)*3", &r), Value::Number(9.0));
        assert_eq!(eval_with("2^3^2", &r), Value::Number(64.0));
        assert_eq!(eval_with("-2^2", &r), Value::Number(4.0));
        assert_eq!(eval_with("2^-1", &r), Value::Number(0.5));
        assert_eq!(eval_with("10/4", &r), Value::Number(2.5));
        assert_eq!(eval_with("50%", &r), Value::Number(0.5));
        assert_eq!(eval_with("1+50%", &r), Value::Number(1.5));
        assert_eq!(eval_with("1/0", &r), Value::Error(ExcelError::Div0));
        assert_eq!(eval_with("0^-1", &r), Value::Error(ExcelError::Div0));
        assert_eq!(eval_with("(-1)^0.5", &r), Value::Error(ExcelError::Num));
        assert_eq!(eval_with("1e308*10", &r), Value::Error(ExcelError::Num));
    }

    #[test]
    fn text_concat_and_comparisons() {
        let r = MapResolver::new();
        assert_eq!(eval_with("\"a\"&\"b\"", &r), Value::Text("ab".into()));
        assert_eq!(eval_with("1&2", &r), Value::Text("12".into()));
        assert_eq!(eval_with("\"a\"=\"A\"", &r), Value::Bool(true));
        assert_eq!(eval_with("1<\"a\"", &r), Value::Bool(true));
        assert_eq!(eval_with("TRUE>\"z\"", &r), Value::Bool(true));
        assert_eq!(eval_with("1<>2", &r), Value::Bool(true));
        assert_eq!(eval_with("\"10\">\"9\"", &r), Value::Bool(false));
        assert_eq!(eval_with("1=TRUE", &r), Value::Bool(false));
    }

    #[test]
    fn references_ranges_names() {
        let mut r = MapResolver::new();
        r.set_a1("A1", 10.0)
            .set_a1("A2", 20.0)
            .set_a1("B1", "texte")
            .set_a1("B2", true);
        r.set_name("TaxRate", 0.2);
        assert_eq!(eval_with("A1+A2", &r), Value::Number(30.0));
        assert_eq!(eval_with("SUM(A1:A2)", &r), Value::Number(30.0));
        assert_eq!(eval_with("SUM(A1:B2)", &r), Value::Number(30.0));
        assert_eq!(eval_with("A1*TaxRate", &r), Value::Number(2.0));
        assert_eq!(eval_with("Inconnu", &r), Value::Error(ExcelError::Name));
        assert_eq!(eval_with("A1:B2", &r), Value::Error(ExcelError::Value));
        assert_eq!(eval_with("$A$1", &r), Value::Number(10.0));
        assert_eq!(eval_with("B3", &r), Value::Empty);
        assert_eq!(eval_with("B3+5", &r), Value::Number(5.0));
    }

    #[test]
    fn lazy_functions_and_errors() {
        let mut r = MapResolver::new();
        r.set_a1("A1", 0.0);
        assert_eq!(
            eval_with("IF(A1=0,\"oui\",\"non\")", &r),
            Value::Text("oui".into())
        );
        // La branche non choisie n'est pas évaluée.
        assert_eq!(eval_with("IF(TRUE,1,1/0)", &r), Value::Number(1.0));
        assert_eq!(eval_with("IF(FALSE,1)", &r), Value::Bool(false));
        assert_eq!(eval_with("IF(1/0,1,2)", &r), Value::Error(ExcelError::Div0));
        assert_eq!(
            eval_with("IFERROR(1/0,\"ok\")", &r),
            Value::Text("ok".into())
        );
        assert_eq!(eval_with("IFERROR(5,\"ok\")", &r), Value::Number(5.0));
        assert_eq!(eval_with("IFNA(#N/A,\"ok\")", &r), Value::Text("ok".into()));
        assert_eq!(
            eval_with("IFNA(1/0,\"ok\")", &r),
            Value::Error(ExcelError::Div0)
        );
        // Propagation des erreurs dans les opérateurs.
        assert_eq!(eval_with("1+#DIV/0!", &r), Value::Error(ExcelError::Div0));
        assert_eq!(eval_with("SUM(1,#N/A)", &r), Value::Error(ExcelError::Na));
        // Fonction inconnue.
        assert_eq!(eval_with("FOO(1)", &r), Value::Error(ExcelError::Name));
    }

    #[test]
    fn sheet_qualified_references() {
        struct MultiSheet;
        impl Resolver for MultiSheet {
            fn cell(&self, sheet: Option<&str>, col: u32, row: u32) -> Value {
                match (sheet, col, row) {
                    (Some("Data"), 1, 1) => Value::Number(100.0),
                    (Some("Data"), 1, 2) => Value::Number(200.0),
                    (None, 1, 1) => Value::Number(1.0),
                    _ => Value::Empty,
                }
            }
        }
        let expr = parse_formula("Data!A1 + A1").unwrap();
        assert_eq!(evaluate(&expr, &MultiSheet), Value::Number(101.0));
        let expr = parse_formula("SUM(Data!A1:A2)").unwrap();
        assert_eq!(evaluate(&expr, &MultiSheet), Value::Number(300.0));
        let expr = parse_formula("A1").unwrap();
        assert_eq!(
            evaluate_in(&expr, &MultiSheet, Some("Data")),
            Value::Number(100.0)
        );
    }
}
