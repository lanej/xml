//! XML format command implementation
//!
//! Formats and pretty-prints XML documents with configurable indentation.

use crate::utils::Result;
use quick_xml::events::Event;
use quick_xml::{Reader, Writer};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

/// Execute the format command
///
/// # Arguments
///
/// * `file` - Optional path to XML file (uses stdin if None)
/// * `output` - Optional output file path (uses stdout if None)
/// * `indent` - Indentation width in spaces
/// * `no_trim` - Don't trim whitespace-only text nodes
/// * `in_place` - Modify file in-place
///
/// # Errors
///
/// Returns an error if the file cannot be read, XML is malformed, or output cannot be written
pub fn execute(
    file: Option<PathBuf>,
    output: Option<PathBuf>,
    indent: usize,
    no_trim: bool,
    in_place: bool,
) -> Result<()> {
    // Validate arguments
    if in_place && file.is_none() {
        return Err(crate::utils::XmlError::Custom(
            "Cannot use --in-place with stdin".to_string(),
        ));
    }

    if in_place && output.is_some() {
        return Err(crate::utils::XmlError::Custom(
            "Cannot use both --in-place and --output".to_string(),
        ));
    }

    let reader: Box<dyn BufRead> = match &file {
        Some(path) => {
            let f = File::open(path)?;
            Box::new(BufReader::new(f))
        }
        None => Box::new(BufReader::new(io::stdin())),
    };

    // Format the XML
    let formatted = format_xml(reader, indent, !no_trim)?;

    // Write output
    if in_place {
        let path = file.unwrap(); // Safe because we validated above
        fs::write(&path, formatted)?;
    } else if let Some(output_path) = output {
        fs::write(&output_path, formatted)?;
    } else {
        io::stdout().write_all(formatted.as_bytes())?;
        io::stdout().flush()?;
    }

    Ok(())
}

/// Format XML with pretty-printing
fn format_xml(reader: Box<dyn BufRead>, indent: usize, trim: bool) -> Result<String> {
    let mut xml_reader = Reader::from_reader(reader);
    xml_reader.config_mut().trim_text(trim);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', indent);
    let mut buf = Vec::new();

    loop {
        match xml_reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,
            Ok(event) => {
                writer.write_event(event)?;
            }
            Err(e) => {
                return Err(crate::utils::XmlError::ParseError(format!(
                    "Error at position {}: {}",
                    xml_reader.buffer_position(),
                    e
                )));
            }
        }
        buf.clear();
    }

    let result = writer.into_inner();
    Ok(String::from_utf8_lossy(&result).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_format_xml_simple() {
        let xml = r#"<?xml version="1.0"?><root><child>text</child></root>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let result = format_xml(Box::new(cursor), 2, true).unwrap();

        assert!(result.contains("<root>"));
        assert!(result.contains("  <child>"));
    }

    #[test]
    fn test_format_xml_with_trim() {
        let xml = r#"<root>   <child>  text  </child>   </root>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let result = format_xml(Box::new(cursor), 2, true).unwrap();

        // Whitespace should be trimmed
        assert!(result.contains("<child>text</child>"));
    }

    #[test]
    fn test_format_xml_no_trim() {
        let xml = r#"<root>   <child>  text  </child>   </root>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let result = format_xml(Box::new(cursor), 2, false).unwrap();

        // Whitespace should be preserved
        assert!(result.contains("  text  "));
    }

    #[test]
    fn test_format_xml_nested() {
        let xml = r#"<root><level1><level2><level3>deep</level3></level2></level1></root>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let result = format_xml(Box::new(cursor), 2, true).unwrap();

        assert!(result.contains("    <level2>"));
        assert!(result.contains("      <level3>"));
    }
}
