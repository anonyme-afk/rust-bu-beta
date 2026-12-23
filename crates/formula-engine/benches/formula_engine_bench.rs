//! Benchmarks reproductibles (`cargo bench -p formula-engine`).
#![allow(missing_docs)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use formula_engine::{evaluate, parse_formula, MapResolver, Sheet};

fn bench_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse");
    for (name, formula) in [
        ("simple", "=A1+B1*2"),
        ("sum_range", "=SUM(A1:A100)"),
        (
            "nested",
            "=IF(AND(A1>0,B1<10),ROUND(SUM(A1:A10)/COUNT(A1:A10),2),VLOOKUP(A1,C1:D10,2,FALSE))",
        ),
        ("text", "=CONCAT(UPPER(LEFT(A1,3)),\"-\",TRIM(B1))"),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| black_box(parse_formula(black_box(formula)).unwrap()));
        });
    }
    group.finish();
}

fn bench_evaluate(c: &mut Criterion) {
    let mut resolver = MapResolver::new();
    for row in 1..=100 {
        resolver.set(1, row, f64::from(row));
        resolver.set(2, row, f64::from(row) * 0.5);
    }
    resolver.set_a1("D1", 3.0);
    let formulas = [
        ("arithmetic", "=A1+B1*2-4/2"),
        ("sum_range", "=SUM(A1:A100)"),
        ("stats", "=AVERAGE(A1:B100)+STDEV(A1:A100)"),
        ("lookup", "=VLOOKUP(D1,A1:B100,2,FALSE)"),
        (
            "text",
            "=TEXTJOIN(\"-\",TRUE,LEFT(\"abcdef\",2),RIGHT(\"abcdef\",2))",
        ),
    ];
    let mut group = c.benchmark_group("evaluate");
    for (name, formula) in formulas {
        let expr = parse_formula(formula).unwrap();
        group.bench_function(name, |b| {
            b.iter(|| black_box(evaluate(black_box(&expr), &resolver)));
        });
    }
    group.finish();
}

fn bench_sheet_recalc(c: &mut Criterion) {
    let mut sheet = Sheet::new("Feuil1");
    for row in 1..=50 {
        sheet.set_value(1, row, f64::from(row));
        sheet.set_formula(2, row, &format!("=A{row}*2+1")).unwrap();
    }
    sheet.set_formula(3, 1, "=SUM(B1:B50)").unwrap();
    sheet.set_formula(3, 2, "=AVERAGE(B1:B50)").unwrap();
    c.bench_function("sheet_recalculate_52_formulas", |b| {
        b.iter(|| {
            sheet.recalculate().unwrap();
            black_box(sheet.get_value(3, 1))
        });
    });
}

criterion_group!(benches, bench_parse, bench_evaluate, bench_sheet_recalc);
criterion_main!(benches);
