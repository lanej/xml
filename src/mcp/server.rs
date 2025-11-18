//! MCP server implementation using stdio transport.

use super::protocol::*;
use super::tools;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

/// Run the MCP server using stdio transport
pub async fn run_mcp_server() -> Result<(), Box<dyn std::error::Error>> {
    log::info!("Starting XML MCP server");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        // Parse JSON-RPC request
        let request: JsonRpcRequest = match serde_json::from_str(&line) {
            Ok(req) => req,
            Err(e) => {
                log::error!("Failed to parse request: {}", e);
                send_error_response(&mut stdout, None, -32700, "Parse error")?;
                continue;
            }
        };

        // Handle request
        let response = handle_request(request).await;

        // Send response
        let response_json = serde_json::to_string(&response)?;
        writeln!(stdout, "{}", response_json)?;
        stdout.flush()?;
    }

    Ok(())
}

async fn handle_request(request: JsonRpcRequest) -> JsonRpcResponse {
    match request.method.as_str() {
        "initialize" => handle_initialize(request),
        "tools/list" => handle_tools_list(request),
        "tools/call" => handle_tools_call(request),
        "prompts/list" => handle_prompts_list(request),
        "prompts/get" => handle_prompts_get(request),
        _ => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: None,
            error: Some(JsonRpcError {
                code: -32601,
                message: "Method not found".to_string(),
                data: None,
            }),
        },
    }
}

fn handle_initialize(request: JsonRpcRequest) -> JsonRpcResponse {
    let result = InitializeResult {
        protocol_version: "2024-11-05".to_string(),
        capabilities: ServerCapabilities {
            tools: Some(ToolsCapability {
                list_changed: Some(false),
            }),
            prompts: Some(PromptsCapability {
                list_changed: Some(false),
            }),
            resources: None,
        },
        server_info: ServerInfo {
            name: "xml-mcp-server".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
    };

    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id: request.id,
        result: serde_json::to_value(result).ok(),
        error: None,
    }
}

fn handle_tools_list(request: JsonRpcRequest) -> JsonRpcResponse {
    let tools = vec![
        Tool {
            name: "xml_query".to_string(),
            description: "Execute XPath queries on XML documents to extract specific data. Supports XPath 1.0 with predicates and functions.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "xml_source": {
                        "type": "string",
                        "description": "The XML document to query (as a string)"
                    },
                    "xpath": {
                        "type": "string",
                        "description": "XPath 1.0 expression to evaluate (e.g., '//book/title', '//book[@year>2000]')"
                    },
                    "format": {
                        "type": "string",
                        "enum": ["text", "json", "xml", "csv"],
                        "description": "Output format for results (default: text)",
                        "default": "text"
                    }
                },
                "required": ["xml_source", "xpath"]
            }),
        },
        Tool {
            name: "xml_validate".to_string(),
            description: "Validate XML document for well-formedness. Checks syntax, tag matching, and structure.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "xml_source": {
                        "type": "string",
                        "description": "The XML document to validate"
                    }
                },
                "required": ["xml_source"]
            }),
        },
        Tool {
            name: "xml_format".to_string(),
            description: "Format XML with pretty-printing and configurable indentation. Makes XML human-readable.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "xml_source": {
                        "type": "string",
                        "description": "The XML document to format"
                    },
                    "indent_size": {
                        "type": "integer",
                        "description": "Number of spaces for indentation (default: 2)",
                        "default": 2,
                        "minimum": 0,
                        "maximum": 8
                    },
                    "use_tabs": {
                        "type": "boolean",
                        "description": "Use tabs instead of spaces (default: false)",
                        "default": false
                    }
                },
                "required": ["xml_source"]
            }),
        },
        Tool {
            name: "xml_get_structure".to_string(),
            description: "Get the hierarchical structure of an XML document as JSON. Shows elements, attributes, namespaces, and document tree.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "xml_source": {
                        "type": "string",
                        "description": "The XML document to analyze"
                    }
                },
                "required": ["xml_source"]
            }),
        },
        Tool {
            name: "xml_validate_schema".to_string(),
            description: "Validate XML document against an XSD schema. Returns validation status and detailed error information.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "xml_source": {
                        "type": "string",
                        "description": "The XML document to validate"
                    },
                    "schema_path": {
                        "type": "string",
                        "description": "Path to the XSD schema file"
                    }
                },
                "required": ["xml_source", "schema_path"]
            }),
        },
    ];

    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id: request.id,
        result: Some(json!({ "tools": tools })),
        error: None,
    }
}

fn handle_tools_call(request: JsonRpcRequest) -> JsonRpcResponse {
    let params: CallToolParams = match request.params {
        Some(p) => match serde_json::from_value(p) {
            Ok(params) => params,
            Err(e) => {
                return JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32602,
                        message: format!("Invalid params: {}", e),
                        data: None,
                    }),
                }
            }
        },
        None => {
            return JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32602,
                    message: "Missing params".to_string(),
                    data: None,
                }),
            }
        }
    };

    let result = execute_tool(&params.name, params.arguments);

    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id: request.id,
        result: Some(serde_json::to_value(result).unwrap()),
        error: None,
    }
}

fn execute_tool(name: &str, arguments: Option<Value>) -> CallToolResult {
    let args = arguments.unwrap_or(json!({}));

    match name {
        "xml_query" => {
            let xml_source = args["xml_source"].as_str().unwrap_or("");
            let xpath = args["xpath"].as_str().unwrap_or("");
            let format = args["format"].as_str();

            match tools::xml_query(xml_source, xpath, format) {
                Ok(result) => CallToolResult {
                    content: vec![ToolContent::Text { text: result }],
                    is_error: None,
                },
                Err(e) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: format!("Error: {}", e),
                    }],
                    is_error: Some(true),
                },
            }
        }
        "xml_validate" => {
            let xml_source = args["xml_source"].as_str().unwrap_or("");

            match tools::xml_validate(xml_source) {
                Ok(result) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: serde_json::to_string_pretty(&result).unwrap(),
                    }],
                    is_error: None,
                },
                Err(e) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: format!("Error: {}", e),
                    }],
                    is_error: Some(true),
                },
            }
        }
        "xml_format" => {
            let xml_source = args["xml_source"].as_str().unwrap_or("");
            let indent_size = args["indent_size"].as_u64().map(|n| n as usize);
            let use_tabs = args["use_tabs"].as_bool();

            match tools::xml_format(xml_source, indent_size, use_tabs) {
                Ok(result) => CallToolResult {
                    content: vec![ToolContent::Text { text: result }],
                    is_error: None,
                },
                Err(e) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: format!("Error: {}", e),
                    }],
                    is_error: Some(true),
                },
            }
        }
        "xml_get_structure" => {
            let xml_source = args["xml_source"].as_str().unwrap_or("");

            match tools::xml_get_structure(xml_source) {
                Ok(result) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: serde_json::to_string_pretty(&result).unwrap(),
                    }],
                    is_error: None,
                },
                Err(e) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: format!("Error: {}", e),
                    }],
                    is_error: Some(true),
                },
            }
        }
        "xml_validate_schema" => {
            let xml_source = args["xml_source"].as_str().unwrap_or("");
            let schema_path = args["schema_path"].as_str();

            match tools::xml_validate_schema(xml_source, schema_path) {
                Ok(result) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: serde_json::to_string_pretty(&result).unwrap(),
                    }],
                    is_error: None,
                },
                Err(e) => CallToolResult {
                    content: vec![ToolContent::Text {
                        text: format!("Error: {}", e),
                    }],
                    is_error: Some(true),
                },
            }
        }
        _ => CallToolResult {
            content: vec![ToolContent::Text {
                text: format!("Unknown tool: {}", name),
            }],
            is_error: Some(true),
        },
    }
}

fn handle_prompts_list(request: JsonRpcRequest) -> JsonRpcResponse {
    let prompts = vec![Prompt {
        name: "xml_analysis".to_string(),
        description: "Guide for analyzing XML documents and extracting useful information"
            .to_string(),
        arguments: Some(vec![
            PromptArgument {
                name: "file_path".to_string(),
                description: "Path to the XML file to analyze".to_string(),
                required: false,
            },
            PromptArgument {
                name: "xml_content".to_string(),
                description: "XML content to analyze (alternative to file_path)".to_string(),
                required: false,
            },
        ]),
    }];

    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id: request.id,
        result: Some(json!({ "prompts": prompts })),
        error: None,
    }
}

fn handle_prompts_get(request: JsonRpcRequest) -> JsonRpcResponse {
    let params: GetPromptParams = match request.params {
        Some(p) => match serde_json::from_value(p) {
            Ok(params) => params,
            Err(e) => {
                return JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32602,
                        message: format!("Invalid params: {}", e),
                        data: None,
                    }),
                }
            }
        },
        None => {
            return JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32602,
                    message: "Missing params".to_string(),
                    data: None,
                }),
            }
        }
    };

    if params.name == "xml_analysis" {
        let result = GetPromptResult {
            messages: vec![PromptMessage {
                role: "user".to_string(),
                content: PromptContent::Text {
                    text: r#"I'll help you analyze this XML document using the available XML tools.

Here's my systematic approach to XML analysis:

1. **Validate the XML** - First, I'll check if the XML is well-formed using xml_validate
2. **Get Document Structure** - Use xml_get_structure to understand the overall organization
3. **Extract Data** - Use xml_query with XPath to pull specific information you need
4. **Format for Readability** - Use xml_format if the XML needs better formatting

For XML documents, I can help you with:
- **Data Extraction**: Finding specific elements or attributes using XPath
- **Validation**: Checking if XML is well-formed
- **Structure Analysis**: Understanding the document hierarchy
- **Formatting**: Making XML more readable
- **Querying**: Running complex XPath expressions with predicates and functions

Common XPath patterns I can execute:
- `//element` - Find all elements with this name
- `//element[@attribute='value']` - Find elements with specific attributes
- `//element[position()=1]` - Find first element
- `//element[@id>100]` - Find elements where attribute meets condition
- `count(//element)` - Count elements
- `string(//element)` - Get text content

What would you like me to analyze or extract from this XML document?"#
                        .to_string(),
                },
            }],
        };

        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(serde_json::to_value(result).unwrap()),
            error: None,
        }
    } else {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: None,
            error: Some(JsonRpcError {
                code: -32602,
                message: "Unknown prompt".to_string(),
                data: None,
            }),
        }
    }
}

fn send_error_response(
    stdout: &mut io::Stdout,
    id: Option<Value>,
    code: i32,
    message: &str,
) -> io::Result<()> {
    let response = JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        id,
        result: None,
        error: Some(JsonRpcError {
            code,
            message: message.to_string(),
            data: None,
        }),
    };

    let response_json = serde_json::to_string(&response)?;
    writeln!(stdout, "{}", response_json)?;
    stdout.flush()
}
