//! MCP integration tests for schema validation tool
//!
//! Tests the `xml_validate_schema` MCP tool via JSON-RPC stdio communication.
//!
//! Per plan.md Phase 3, tests should verify:
//! - Tool listed in tools/list
//! - Valid XML returns {"valid": true, ...}
//! - Invalid XML returns {"valid": false, "errors": [...]}
//! - Error format includes line, column, message, constraint

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tempfile::NamedTempFile;

static REQUEST_ID: AtomicU64 = AtomicU64::new(1);

fn get_next_id() -> u64 {
    REQUEST_ID.fetch_add(1, Ordering::SeqCst)
}

/// Helper to spawn MCP server process
fn spawn_mcp_server() -> (Child, ChildStdin, BufReader<ChildStdout>) {
    let mut child = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("Failed to spawn MCP server");

    let stdin = child.stdin.take().expect("Failed to get stdin");
    let stdout = child.stdout.take().expect("Failed to get stdout");
    let reader = BufReader::new(stdout);

    // Give server time to initialize
    std::thread::sleep(Duration::from_millis(100));

    (child, stdin, reader)
}

/// Send a JSON-RPC request and read response
fn send_request(
    stdin: &mut ChildStdin,
    reader: &mut BufReader<ChildStdout>,
    method: &str,
    params: Option<Value>,
) -> Value {
    let id = get_next_id();
    let request = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params
    });

    let request_str = serde_json::to_string(&request).unwrap();
    writeln!(stdin, "{}", request_str).expect("Failed to write request");
    stdin.flush().expect("Failed to flush stdin");

    // Read response
    let mut response_line = String::new();
    reader
        .read_line(&mut response_line)
        .expect("Failed to read response");

    serde_json::from_str(&response_line).expect("Failed to parse response JSON")
}

#[test]
fn test_mcp_initialize() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    let response = send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05",
            "clientInfo": {
                "name": "test-client",
                "version": "1.0"
            }
        })),
    );

    assert_eq!(response["jsonrpc"], "2.0");
    assert!(response["result"].is_object());
    assert_eq!(
        response["result"]["serverInfo"]["name"],
        "xml-mcp-server"
    );

    child.kill().ok();
}

#[test]
fn test_mcp_tools_list_includes_validate_schema() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    // Initialize first
    send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05"
        })),
    );

    // Request tools list
    let response = send_request(&mut stdin, &mut reader, "tools/list", None);

    assert_eq!(response["jsonrpc"], "2.0");
    let tools = response["result"]["tools"].as_array().unwrap();

    // Find xml_validate_schema tool
    let validate_tool = tools
        .iter()
        .find(|t| t["name"] == "xml_validate_schema")
        .expect("xml_validate_schema tool not found in tools list");

    assert_eq!(validate_tool["name"], "xml_validate_schema");
    assert!(validate_tool["description"].is_string());

    // Verify input schema structure (MCP uses camelCase inputSchema)
    let schema = &validate_tool["inputSchema"];
    assert!(schema.is_object(), "inputSchema should be an object");
    assert!(schema["type"] == "object", "schema type should be object");
    assert!(schema["properties"].is_object(), "properties should be an object");
    assert!(schema["properties"]["xml_source"].is_object(),
        "xml_source property should be an object");
    assert!(schema["properties"]["schema_path"].is_object(),
        "schema_path property should be an object");

    // Verify required fields
    let required = schema["required"].as_array().unwrap();
    assert!(required.contains(&json!("xml_source")));
    assert!(required.contains(&json!("schema_path")));

    child.kill().ok();
}

#[test]
fn test_mcp_validate_schema_valid_xml() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    // Initialize
    send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05"
        })),
    );

    // Create schema file
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    use std::io::Write as _;
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

    // Call xml_validate_schema tool
    let response = send_request(
        &mut stdin,
        &mut reader,
        "tools/call",
        Some(json!({
            "name": "xml_validate_schema",
            "arguments": {
                "xml_source": xml,
                "schema_path": schema_file.path().to_str().unwrap()
            }
        })),
    );

    assert_eq!(response["jsonrpc"], "2.0");
    let result = &response["result"];
    assert!(result["content"].is_array());

    let content = &result["content"][0];
    let text = content["text"].as_str().unwrap();
    let validation_result: Value = serde_json::from_str(text).unwrap();

    assert_eq!(validation_result["valid"], true);
    assert!(validation_result["message"]
        .as_str()
        .unwrap()
        .contains("valid"));

    child.kill().ok();
}

#[test]
fn test_mcp_validate_schema_invalid_xml() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    // Initialize
    send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05"
        })),
    );

    // Create schema with required attribute
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:attribute name="isbn" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    use std::io::Write as _;
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    // XML without required attribute
    let xml = r#"<?xml version="1.0"?>
<book>test</book>"#;

    // Call xml_validate_schema tool
    let response = send_request(
        &mut stdin,
        &mut reader,
        "tools/call",
        Some(json!({
            "name": "xml_validate_schema",
            "arguments": {
                "xml_source": xml,
                "schema_path": schema_file.path().to_str().unwrap()
            }
        })),
    );

    assert_eq!(response["jsonrpc"], "2.0");
    let result = &response["result"];
    let content = &result["content"][0];
    let text = content["text"].as_str().unwrap();
    let validation_result: Value = serde_json::from_str(text).unwrap();

    assert_eq!(validation_result["valid"], false);
    assert!(validation_result["errors"].is_array());

    let errors = validation_result["errors"].as_array().unwrap();
    assert!(!errors.is_empty());

    // Verify error format
    let first_error = &errors[0];
    assert!(first_error["line"].is_number());
    assert!(first_error["column"].is_number());
    assert!(first_error["element"].is_string());
    assert!(first_error["message"].is_string());
    assert!(first_error["constraint"].is_string());

    child.kill().ok();
}

#[test]
fn test_mcp_validate_schema_invalid_element() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    // Initialize
    send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05"
        })),
    );

    // Create schema
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    use std::io::Write as _;
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    // XML with invalid element
    let xml = r#"<?xml version="1.0"?>
<book>
  <title>Test</title>
  <invalid>Not in schema</invalid>
</book>"#;

    // Call xml_validate_schema tool
    let response = send_request(
        &mut stdin,
        &mut reader,
        "tools/call",
        Some(json!({
            "name": "xml_validate_schema",
            "arguments": {
                "xml_source": xml,
                "schema_path": schema_file.path().to_str().unwrap()
            }
        })),
    );

    let result = &response["result"];
    let content = &result["content"][0];
    let text = content["text"].as_str().unwrap();
    let validation_result: Value = serde_json::from_str(text).unwrap();

    assert_eq!(validation_result["valid"], false);
    assert!(validation_result["errors"].is_array());

    let errors = validation_result["errors"].as_array().unwrap();
    assert!(!errors.is_empty());

    // Check that error mentions the invalid element
    let has_invalid_element_error = errors.iter().any(|err| {
        err["element"]
            .as_str()
            .map_or(false, |e| e.contains("invalid"))
    });
    assert!(has_invalid_element_error);

    child.kill().ok();
}

#[test]
fn test_mcp_validate_schema_missing_schema() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    // Initialize
    send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05"
        })),
    );

    let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

    // Call without schema_path (should error)
    let response = send_request(
        &mut stdin,
        &mut reader,
        "tools/call",
        Some(json!({
            "name": "xml_validate_schema",
            "arguments": {
                "xml_source": xml
            }
        })),
    );

    let result = &response["result"];
    let content = &result["content"][0];
    let text = content["text"].as_str().unwrap();

    // Should return error about missing schema
    assert!(text.contains("Error") || text.contains("required"));

    child.kill().ok();
}

#[test]
fn test_mcp_validate_schema_nonexistent_schema_file() {
    let (mut child, mut stdin, mut reader) = spawn_mcp_server();

    // Initialize
    send_request(
        &mut stdin,
        &mut reader,
        "initialize",
        Some(json!({
            "protocolVersion": "2024-11-05"
        })),
    );

    let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

    // Call with non-existent schema file
    let response = send_request(
        &mut stdin,
        &mut reader,
        "tools/call",
        Some(json!({
            "name": "xml_validate_schema",
            "arguments": {
                "xml_source": xml,
                "schema_path": "/nonexistent/schema.xsd"
            }
        })),
    );

    let result = &response["result"];
    let content = &result["content"][0];
    let text = content["text"].as_str().unwrap();

    // Should return error about schema not found
    assert!(
        text.contains("Error") || text.contains("Failed") || text.contains("not found"),
        "Expected error message, got: {}",
        text
    );

    child.kill().ok();
}
