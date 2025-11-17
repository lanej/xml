//! Schema performance benchmarks

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::path::Path;
use xml::schema::{parse_xsd, SchemaRegistry};

fn benchmark_parse_small_xsd(c: &mut Criterion) {
    c.bench_function("parse 10KB XSD", |b| {
        b.iter(|| {
            // Parse the books.xsd example (small schema)
            let result = parse_xsd(black_box(Path::new("examples/books.xsd")));
            assert!(result.is_ok());
            result
        });
    });
}

fn benchmark_schema_cache_lookup(c: &mut Criterion) {
    let registry = SchemaRegistry::new();
    let path = Path::new("examples/books.xsd");

    // Pre-cache the schema
    let _ = registry.parse_and_cache(path);

    c.bench_function("schema cache lookup", |b| {
        b.iter(|| {
            let result = registry.get_cached(black_box(path));
            assert!(result.is_some());
            result
        });
    });
}

fn benchmark_schema_registry_parse_and_cache(c: &mut Criterion) {
    c.bench_function("schema registry parse and cache", |b| {
        b.iter(|| {
            let registry = SchemaRegistry::new();
            let result = registry.parse_and_cache(black_box(Path::new("examples/books.xsd")));
            assert!(result.is_ok());
            result
        });
    });
}

criterion_group!(
    benches,
    benchmark_parse_small_xsd,
    benchmark_schema_cache_lookup,
    benchmark_schema_registry_parse_and_cache
);
criterion_main!(benches);
