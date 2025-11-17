//! Command-line argument definitions
//!
//! This module defines the CLI structure using clap's derive API.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "xml",
    version,
    about = "A comprehensive XML command-line utility",
    long_about = "A modern, fast, and safe XML tool for viewing, querying, formatting, and validating XML documents."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Display an XML document
    #[command(alias = "cat")]
    View {
        /// Path to XML file (or stdin if not provided)
        file: Option<PathBuf>,

        /// Pretty-print the output
        #[arg(short, long)]
        pretty: bool,

        /// Color output
        #[arg(short, long, default_value = "auto")]
        color: ColorOption,

        /// Show line numbers
        #[arg(short = 'n', long)]
        line_numbers: bool,
    },

    /// Format/pretty-print an XML document
    #[command(alias = "fmt")]
    Format {
        /// Path to XML file (or stdin if not provided)
        file: Option<PathBuf>,

        /// Write output to file instead of stdout
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Indentation width (spaces)
        #[arg(short = 'w', long, default_value = "2")]
        indent: usize,

        /// Don't trim whitespace-only text nodes
        #[arg(long)]
        no_trim: bool,

        /// Modify file in-place
        #[arg(short = 'i', long)]
        in_place: bool,
    },

    /// Validate XML well-formedness
    #[command(alias = "check")]
    Validate {
        /// Path to XML file (or stdin if not provided)
        file: Option<PathBuf>,

        /// Continue validation on error
        #[arg(short, long)]
        keep_going: bool,

        /// Show detailed error messages
        #[arg(short, long)]
        detailed: bool,
    },

    /// Validate XML against XSD schema
    #[command(name = "validate-schema")]
    ValidateSchema {
        /// Path to XML file to validate
        file: PathBuf,

        /// Path to XSD schema file (auto-discover from xsi:schemaLocation if not provided)
        #[arg(short, long)]
        schema: Option<PathBuf>,

        /// Show detailed validation output
        #[arg(short, long)]
        detailed: bool,
    },

    /// Execute XPath queries (Phase 2)
    #[command(alias = "select")]
    Query {
        /// XPath expression to evaluate
        xpath: String,

        /// Path to XML file (or stdin if not provided)
        file: Option<PathBuf>,

        /// Output format
        #[arg(short, long, default_value = "text")]
        format: OutputFormat,
    },

    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },

    /// Start LSP (Language Server Protocol) server
    Lsp {
        /// Use stdio transport (default and only option currently)
        #[arg(long, default_value = "true")]
        stdio: bool,
    },

    /// Start MCP (Model Context Protocol) server
    Mcp {
        /// Use stdio transport (default and only option currently)
        #[arg(long, default_value = "true")]
        stdio: bool,
    },
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum ColorOption {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
    Xml,
    Csv,
}
