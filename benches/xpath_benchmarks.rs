//! Performance benchmarks for XPath query operations
//!
//! These benchmarks verify Constitution Principle 2: Performance Through Specialization
//! and ensure we meet the XPath performance target:
//! - XPath query on 1MB: <200ms

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use xml::models::xpath::evaluate_xpath;
use xml::readers::tree::TreeReader;

/// Generate XML test data of specified size with items for querying
fn generate_xml_for_xpath(num_items: usize) -> String {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><library>"#);

    for i in 0..num_items {
        xml.push_str(&format!(
            r#"<book id="{}" category="{}"><title>Book {}</title><author>Author {}</author><year>{}</year><price>{}</price></book>"#,
            i,
            if i % 3 == 0 { "fiction" } else if i % 3 == 1 { "science" } else { "programming" },
            i,
            i % 10,
            2000 + (i % 24),
            10.0 + (i as f64 * 0.5)
        ));
    }

    xml.push_str("</library>");
    xml
}

/// Benchmark simple XPath queries
fn bench_xpath_simple(c: &mut Criterion) {
    let xml = generate_xml_for_xpath(1000);
    let reader = TreeReader::from_string(xml).unwrap();

    c.benchmark_group("xpath_simple")
        .bench_function("select_all_titles", |b| {
            b.iter(|| {
                let result = evaluate_xpath(&reader, "//title");
                black_box(result)
            });
        });
}

/// Benchmark XPath with predicates
fn bench_xpath_predicates(c: &mut Criterion) {
    let xml = generate_xml_for_xpath(1000);
    let reader = TreeReader::from_string(xml).unwrap();

    c.benchmark_group("xpath_predicates")
        .bench_function("filter_by_attribute", |b| {
            b.iter(|| {
                let result = evaluate_xpath(&reader, "//book[@category='fiction']//title");
                black_box(result)
            });
        });
}

/// Benchmark XPath functions
fn bench_xpath_functions(c: &mut Criterion) {
    let xml = generate_xml_for_xpath(1000);
    let reader = TreeReader::from_string(xml).unwrap();

    let mut group = c.benchmark_group("xpath_functions");

    group.bench_function("count", |b| {
        b.iter(|| {
            let result = evaluate_xpath(&reader, "count(//book)");
            black_box(result)
        });
    });

    group.bench_function("string", |b| {
        b.iter(|| {
            let result = evaluate_xpath(&reader, "string(//book[@id='1']//title)");
            black_box(result)
        });
    });

    group.bench_function("boolean", |b| {
        b.iter(|| {
            let result = evaluate_xpath(&reader, "boolean(//book[@id='999'])");
            black_box(result)
        });
    });

    group.finish();
}

/// Benchmark XPath on different document sizes
fn bench_xpath_scalability(c: &mut Criterion) {
    let mut group = c.benchmark_group("xpath_scalability");

    for num_items in [100, 500, 1000, 2000].iter() {
        let xml = generate_xml_for_xpath(*num_items);
        let size = xml.len();

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(
            BenchmarkId::new("parse_and_query", format!("{}_items", num_items)),
            num_items,
            |b, _| {
                b.iter(|| {
                    let reader = TreeReader::from_string(xml.clone()).unwrap();
                    let result = evaluate_xpath(&reader, "//book[@category='fiction']//title");
                    black_box(result)
                });
            },
        );
    }

    group.finish();
}

/// Benchmark complex XPath expressions
fn bench_xpath_complex(c: &mut Criterion) {
    let xml = generate_xml_for_xpath(1000);
    let reader = TreeReader::from_string(xml).unwrap();

    c.benchmark_group("xpath_complex")
        .bench_function("multiple_predicates", |b| {
            b.iter(|| {
                let result =
                    evaluate_xpath(&reader, "//book[@category='fiction'][price > 20]//title");
                black_box(result)
            });
        });
}

/// Benchmark Tree parsing (prerequisite for XPath)
fn bench_tree_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("tree_parsing");

    for num_items in [100, 500, 1000, 2000].iter() {
        let xml = generate_xml_for_xpath(*num_items);
        let size = xml.len();

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(
            BenchmarkId::new("parse_tree", format!("{}_items", num_items)),
            &xml,
            |b, xml_data| {
                b.iter(|| {
                    let reader = TreeReader::from_string(xml_data.clone());
                    black_box(reader)
                });
            },
        );
    }

    group.finish();
}

/// Benchmark end-to-end query performance (parsing + XPath)
fn bench_query_end_to_end(c: &mut Criterion) {
    // Test with approximately 1MB of XML (target from spec)
    let xml_1mb = generate_xml_for_xpath(5000); // ~1MB

    let mut group = c.benchmark_group("query_end_to_end");
    group.throughput(Throughput::Bytes(xml_1mb.len() as u64));
    group.sample_size(10); // Reduce sample size for large benchmarks

    group.bench_function("parse_and_query_1mb", |b| {
        b.iter(|| {
            let reader = TreeReader::from_string(xml_1mb.clone()).unwrap();
            let result = evaluate_xpath(&reader, "//book[@category='programming']//title");
            black_box(result)
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_xpath_simple,
    bench_xpath_predicates,
    bench_xpath_functions,
    bench_xpath_scalability,
    bench_xpath_complex,
    bench_tree_parsing,
    bench_query_end_to_end
);

criterion_main!(benches);
