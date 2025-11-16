//! Performance benchmarks for XML parsing operations
//!
//! These benchmarks verify Constitution Principle 2: Performance Through Specialization
//! and ensure we meet the performance targets defined in spec.md:
//! - Parse 10MB XML: <100ms
//! - Format/validate: <100ms
//! - XPath query on 1MB: <200ms

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::io::Cursor;
use xml::readers::quick::QuickXmlReader;

/// Generate XML test data of specified size
fn generate_xml(size_kb: usize) -> String {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><root>"#);

    let element = r#"<item id="1"><name>Test Item</name><value>12345</value></item>"#;
    let element_size = element.len();
    let target_size = size_kb * 1024;
    let num_elements = target_size / element_size;

    for i in 0..num_elements {
        xml.push_str(&format!(
            r#"<item id="{}"><name>Item {}</name><value>{}</value></item>"#,
            i,
            i,
            i * 2
        ));
    }

    xml.push_str("</root>");
    xml
}

/// Benchmark parsing small XML documents (10KB)
fn bench_parse_small(c: &mut Criterion) {
    let xml = generate_xml(10);

    c.benchmark_group("parse_small")
        .throughput(Throughput::Bytes(xml.len() as u64))
        .bench_function("quick_xml_10kb", |b| {
            b.iter(|| {
                let cursor = Cursor::new(xml.as_bytes());
                let mut reader = QuickXmlReader::new(cursor);
                black_box(reader.parse_metadata())
            });
        });
}

/// Benchmark parsing medium XML documents (1MB)
fn bench_parse_medium(c: &mut Criterion) {
    let xml = generate_xml(1024);

    c.benchmark_group("parse_medium")
        .throughput(Throughput::Bytes(xml.len() as u64))
        .bench_function("quick_xml_1mb", |b| {
            b.iter(|| {
                let cursor = Cursor::new(xml.as_bytes());
                let mut reader = QuickXmlReader::new(cursor);
                black_box(reader.parse_metadata())
            });
        });
}

/// Benchmark parsing large XML documents (10MB)
fn bench_parse_large(c: &mut Criterion) {
    let xml = generate_xml(10 * 1024);

    let mut group = c.benchmark_group("parse_large");
    group.throughput(Throughput::Bytes(xml.len() as u64));
    group.sample_size(10); // Reduce sample size for large benchmarks

    group.bench_function("quick_xml_10mb", |b| {
        b.iter(|| {
            let cursor = Cursor::new(xml.as_bytes());
            let mut reader = QuickXmlReader::new(cursor);
            black_box(reader.parse_metadata())
        });
    });

    group.finish();
}

/// Benchmark formatting operations
fn bench_format(c: &mut Criterion) {
    let mut group = c.benchmark_group("format");

    for size_kb in [10, 100, 1024].iter() {
        let xml = generate_xml(*size_kb);
        group.throughput(Throughput::Bytes(xml.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("format", format!("{}kb", size_kb)),
            size_kb,
            |b, _| {
                b.iter(|| {
                    use quick_xml::events::Event;
                    use quick_xml::{Reader, Writer};

                    let cursor = Cursor::new(xml.as_bytes());
                    let mut reader = Reader::from_reader(cursor);
                    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
                    let mut buf = Vec::new();

                    loop {
                        match reader.read_event_into(&mut buf) {
                            Ok(Event::Eof) => break,
                            Ok(event) => {
                                writer.write_event(event).unwrap();
                            }
                            Err(_) => break,
                        }
                        buf.clear();
                    }

                    black_box(writer.into_inner())
                });
            },
        );
    }

    group.finish();
}

/// Benchmark validation operations
fn bench_validate(c: &mut Criterion) {
    let mut group = c.benchmark_group("validate");

    for size_kb in [10, 100, 1024].iter() {
        let xml = generate_xml(*size_kb);
        group.throughput(Throughput::Bytes(xml.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("validate", format!("{}kb", size_kb)),
            size_kb,
            |b, _| {
                b.iter(|| {
                    use quick_xml::events::Event;
                    use quick_xml::Reader;

                    let cursor = Cursor::new(xml.as_bytes());
                    let mut reader = Reader::from_reader(cursor);
                    let mut buf = Vec::new();
                    let mut valid = true;

                    loop {
                        match reader.read_event_into(&mut buf) {
                            Ok(Event::Eof) => break,
                            Ok(_) => {}
                            Err(_) => {
                                valid = false;
                                break;
                            }
                        }
                        buf.clear();
                    }

                    black_box(valid)
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_parse_small,
    bench_parse_medium,
    bench_parse_large,
    bench_format,
    bench_validate
);

criterion_main!(benches);
