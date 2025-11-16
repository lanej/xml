//! XML query command implementation
//!
//! Executes XPath queries on XML documents and outputs results in various formats.

use crate::cli::args::OutputFormat;
use crate::models::types::XPathResult;
use crate::models::xpath::evaluate_xpath;
use crate::readers::tree::TreeReader;
use crate::utils::Result;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::PathBuf;

/// Execute the query command
///
/// # Arguments
///
/// * `xpath` - The XPath expression to evaluate
/// * `file` - Optional path to XML file (uses stdin if None)
/// * `format` - Output format (text, json, xml, csv)
///
/// # Errors
///
/// Returns an error if the file cannot be read, XML is malformed, or XPath is invalid
pub fn execute(xpath: String, file: Option<PathBuf>, format: OutputFormat) -> Result<()> {
    // Read XML
    let xml = if let Some(path) = file {
        let mut file = File::open(path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        contents
    } else {
        let mut contents = String::new();
        io::stdin().read_to_string(&mut contents)?;
        contents
    };

    // Parse XML with tree reader
    let reader = TreeReader::from_string(xml)?;

    // Evaluate XPath
    let result = evaluate_xpath(&reader, &xpath)?;

    // Output result in requested format
    let mut stdout = io::stdout();
    match format {
        OutputFormat::Text => output_text(&result, &mut stdout)?,
        OutputFormat::Json => output_json(&result, &mut stdout)?,
        OutputFormat::Xml => output_xml(&result, &mut stdout)?,
        OutputFormat::Csv => output_csv(&result, &mut stdout)?,
    }

    stdout.flush()?;
    Ok(())
}

/// Output result as plain text
fn output_text(result: &XPathResult, writer: &mut impl Write) -> Result<()> {
    match result {
        XPathResult::NodeSet(nodes) => {
            if nodes.is_empty() {
                writeln!(writer, "(empty nodeset)")?;
            } else {
                for (i, node) in nodes.iter().enumerate() {
                    if i > 0 {
                        writeln!(writer)?;
                    }
                    writeln!(writer, "{}", node)?;
                }
            }
        }
        XPathResult::String(s) => {
            writeln!(writer, "{}", s)?;
        }
        XPathResult::Number(n) => {
            writeln!(writer, "{}", n)?;
        }
        XPathResult::Boolean(b) => {
            writeln!(writer, "{}", b)?;
        }
    }
    Ok(())
}

/// Output result as JSON
fn output_json(result: &XPathResult, writer: &mut impl Write) -> Result<()> {
    match result {
        XPathResult::NodeSet(nodes) => {
            writeln!(writer, "{{")?;
            writeln!(writer, "  \"type\": \"nodeset\",")?;
            writeln!(writer, "  \"count\": {},", nodes.len())?;
            writeln!(writer, "  \"nodes\": [")?;
            for (i, node) in nodes.iter().enumerate() {
                let escaped = node.replace('\\', "\\\\").replace('"', "\\\"");
                if i < nodes.len() - 1 {
                    writeln!(writer, "    \"{}\",", escaped)?;
                } else {
                    writeln!(writer, "    \"{}\"", escaped)?;
                }
            }
            writeln!(writer, "  ]")?;
            writeln!(writer, "}}")?;
        }
        XPathResult::String(s) => {
            let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
            writeln!(
                writer,
                "{{\"type\": \"string\", \"value\": \"{}\"}}",
                escaped
            )?;
        }
        XPathResult::Number(n) => {
            writeln!(writer, "{{\"type\": \"number\", \"value\": {}}}", n)?;
        }
        XPathResult::Boolean(b) => {
            writeln!(writer, "{{\"type\": \"boolean\", \"value\": {}}}", b)?;
        }
    }
    Ok(())
}

/// Output result as XML
fn output_xml(result: &XPathResult, writer: &mut impl Write) -> Result<()> {
    writeln!(writer, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>")?;

    match result {
        XPathResult::NodeSet(nodes) => {
            writeln!(
                writer,
                "<result type=\"nodeset\" count=\"{}\">",
                nodes.len()
            )?;
            for node in nodes {
                writeln!(
                    writer,
                    "  <node>{}</node>",
                    node.replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;")
                        .replace('"', "&quot;")
                )?;
            }
            writeln!(writer, "</result>")?;
        }
        XPathResult::String(s) => {
            writeln!(
                writer,
                "<result type=\"string\">{}</result>",
                s.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
            )?;
        }
        XPathResult::Number(n) => {
            writeln!(writer, "<result type=\"number\">{}</result>", n)?;
        }
        XPathResult::Boolean(b) => {
            writeln!(writer, "<result type=\"boolean\">{}</result>", b)?;
        }
    }
    Ok(())
}

/// Output result as CSV
fn output_csv(result: &XPathResult, writer: &mut impl Write) -> Result<()> {
    match result {
        XPathResult::NodeSet(nodes) => {
            writeln!(writer, "index,value")?;
            for (i, node) in nodes.iter().enumerate() {
                let escaped = node.replace('"', "\"\"");
                writeln!(writer, "{},\"{}\"", i, escaped)?;
            }
        }
        XPathResult::String(s) => {
            writeln!(writer, "value")?;
            let escaped = s.replace('"', "\"\"");
            writeln!(writer, "\"{}\"", escaped)?;
        }
        XPathResult::Number(n) => {
            writeln!(writer, "value")?;
            writeln!(writer, "{}", n)?;
        }
        XPathResult::Boolean(b) => {
            writeln!(writer, "value")?;
            writeln!(writer, "{}", b)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_text_nodeset() {
        let result = XPathResult::NodeSet(vec![
            "<item>1</item>".to_string(),
            "<item>2</item>".to_string(),
        ]);
        let mut output = Vec::new();
        output_text(&result, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();

        assert!(text.contains("<item>1</item>"));
        assert!(text.contains("<item>2</item>"));
    }

    #[test]
    fn test_output_text_string() {
        let result = XPathResult::String("Hello".to_string());
        let mut output = Vec::new();
        output_text(&result, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();

        assert!(text.contains("Hello"));
    }

    #[test]
    fn test_output_text_number() {
        let result = XPathResult::Number(42.0);
        let mut output = Vec::new();
        output_text(&result, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();

        assert!(text.contains("42"));
    }

    #[test]
    fn test_output_json_nodeset() {
        let result = XPathResult::NodeSet(vec!["<item>1</item>".to_string()]);
        let mut output = Vec::new();
        output_json(&result, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();

        assert!(text.contains("\"type\": \"nodeset\""));
        assert!(text.contains("\"count\": 1"));
    }

    #[test]
    fn test_output_xml_nodeset() {
        let result = XPathResult::NodeSet(vec!["<item>test</item>".to_string()]);
        let mut output = Vec::new();
        output_xml(&result, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();

        assert!(text.contains("<?xml version"));
        assert!(text.contains("<result type=\"nodeset\""));
    }

    #[test]
    fn test_output_csv_nodeset() {
        let result = XPathResult::NodeSet(vec!["value1".to_string(), "value2".to_string()]);
        let mut output = Vec::new();
        output_csv(&result, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();

        assert!(text.contains("index,value"));
        assert!(text.contains("0,\"value1\""));
        assert!(text.contains("1,\"value2\""));
    }
}
