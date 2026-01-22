use criterion::{black_box, criterion_group, criterion_main, Criterion};
use risk_analysis_engine::modules::input::Document;
use risk_analysis_engine::modules::rules::{evaluate_all, load_rules};
use std::collections::HashMap;

fn rule_benchmark(c: &mut Criterion) {
    let rules = load_rules();
    let doc = Document {
        id: "bench_doc".to_string(),
        text: "This document contains critical confidential information that represents a high risk failure.".repeat(100),
        geo: None,
        metadata: HashMap::new(),
    };

    c.bench_function("evaluate_rules", |b| {
        b.iter(|| evaluate_all(black_box(&doc), black_box(&rules)))
    });
}

criterion_group!(benches, rule_benchmark);
criterion_main!(benches);
