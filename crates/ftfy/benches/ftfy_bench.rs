//! Benchmarks reproductibles (`cargo bench -p ftfy`).
#![allow(missing_docs)]

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use ftfy::{fix_encoding, fix_text, uncurl_quotes};

fn bench_fix_text(c: &mut Criterion) {
    let healthy = "The quick brown fox jumps over the lazy dog. ".repeat(10);
    let mojibake = "cafÃ© â€™ â€œquoteâ€\u{009d} Ã©tÃ© naÃ¯ve dÃ©jÃ\u{00a0} vu ".repeat(10);
    let entities = "&amp; &lt;tag&gt; &#233;t&#233; &quot;x&quot; ".repeat(10);
    c.bench_function("fix_text/healthy", |b| {
        b.iter(|| black_box(fix_text(black_box(&healthy))));
    });
    c.bench_function("fix_text/mojibake", |b| {
        b.iter(|| black_box(fix_text(black_box(&mojibake))));
    });
    c.bench_function("fix_text/entities", |b| {
        b.iter(|| black_box(fix_text(black_box(&entities))));
    });
    c.bench_function("fix_encoding/mojibake", |b| {
        b.iter(|| black_box(fix_encoding(black_box(&mojibake))));
    });
    c.bench_function("uncurl_quotes", |b| {
        b.iter(|| {
            black_box(uncurl_quotes(black_box(
                "\u{201c}a\u{201d} \u{2018}b\u{2019}",
            )));
        });
    });
}

criterion_group!(benches, bench_fix_text);
criterion_main!(benches);
