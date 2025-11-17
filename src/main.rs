//! XML Command-Line Utility
//!
//! A modern, fast, and safe XML tool for viewing, querying, formatting, and validating XML documents.

// Forbid unsafe code per Constitution Principle 1
#![forbid(unsafe_code)]

use clap::Parser;
use xml::cli::{Cli, Commands};
use xml::Result;

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::View {
            file,
            pretty,
            color,
            line_numbers,
        } => xml::cli::commands::view::execute(file, pretty, color, line_numbers),

        Commands::Format {
            file,
            output,
            indent,
            no_trim,
            in_place,
        } => xml::cli::commands::format::execute(file, output, indent, no_trim, in_place),

        Commands::Validate {
            file,
            keep_going,
            detailed,
        } => xml::cli::commands::validate::execute(file, keep_going, detailed),

        Commands::ValidateSchema {
            file,
            schema,
            detailed,
        } => xml::cli::commands::validate_schema::execute(file, schema, detailed),

        Commands::Query {
            xpath,
            file,
            format,
        } => xml::cli::commands::query::execute(xpath, file, format),

        Commands::Completions { shell } => xml::cli::commands::completions::execute(shell),

        Commands::Lsp { stdio: _ } => {
            // LSP server runs asynchronously
            xml::cli::commands::lsp::run_lsp_server()
                .await
                .map_err(|e| xml::utils::XmlError::custom(e.to_string()))
        }

        Commands::Mcp { stdio: _ } => {
            // MCP server runs asynchronously
            xml::cli::commands::mcp::run_mcp().await
        }
    }
}
