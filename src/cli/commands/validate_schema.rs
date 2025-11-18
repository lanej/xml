//! Schema validation CLI command

use std::fs;
use std::path::PathBuf;
use std::process;

use crate::schema::{parse_xsd, validate_against_schema};
use crate::utils::{Result, XmlError};

/// Execute the validate-schema command
pub fn execute(file: PathBuf, schema: Option<PathBuf>, detailed: bool) -> Result<()> {
    // Read XML file (support stdin with "-")
    let xml_content = if file.to_str() == Some("-") {
        use std::io::{self, Read};
        let mut buffer = String::new();
        io::stdin()
            .read_to_string(&mut buffer)
            .map_err(|e| XmlError::custom(format!("Failed to read from stdin: {}", e)))?;
        buffer
    } else {
        fs::read_to_string(&file)
            .map_err(|e| XmlError::custom(format!("Failed to read XML file: {}", e)))?
    };

    // Determine schema file path
    let schema_path = if let Some(s) = schema {
        s
    } else {
        // TODO: Auto-discover from xsi:schemaLocation
        // For now, try to infer from XML filename
        let mut inferred = file.clone();
        inferred.set_extension("xsd");

        if !inferred.exists() {
            eprintln!(
                "Error: No schema file specified and could not find {}",
                inferred.display()
            );
            eprintln!(
                "Hint: Specify schema with --schema or ensure {}.xsd exists",
                file.display()
            );
            process::exit(3);
        }

        inferred
    };

    // Parse schema
    let schema = match parse_xsd(&schema_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: Schema error: {}", e);
            process::exit(3);
        }
    };

    if detailed {
        eprintln!("Loaded schema: {}", schema_path.display());
        eprintln!("  Global elements: {}", schema.global_elements.len());
        eprintln!("  Complex types: {}", schema.complex_types.len());
        eprintln!("  Simple types: {}", schema.simple_types.len());
    }

    // Validate XML against schema
    let result = match validate_against_schema(&xml_content, &schema) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: XML parsing error: {}", e);
            process::exit(2);
        }
    };

    if result.valid {
        println!("✓ XML is valid according to schema");
        Ok(())
    } else {
        eprintln!("✗ XML is NOT valid according to schema");
        eprintln!("\nValidation errors ({} found):", result.errors.len());

        for (i, error) in result.errors.iter().enumerate() {
            eprintln!("\n{}. Line {}:{}", i + 1, error.line, error.column);
            eprintln!("   Element: {}", error.element);
            eprintln!("   Error: {}", error.message);

            if detailed {
                eprintln!("   Constraint: {}", error.constraint);
            }
        }

        process::exit(1);
    }
}
