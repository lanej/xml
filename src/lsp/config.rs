//! LSP server configuration.

use serde::{Deserialize, Serialize};

/// LSP server configuration.
///
/// This configuration can be updated at runtime via workspace/didChangeConfiguration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LspConfig {
    /// Validation settings
    pub validation: ValidationConfig,

    /// Formatting settings
    pub format: FormatConfig,

    /// Completion settings
    pub completion: CompletionConfig,

    /// Hover settings
    pub hover: HoverConfig,

    /// Schema cache settings
    pub schema_cache: SchemaCacheConfig,

    /// Trace/logging settings
    pub trace: TraceConfig,
}

impl Default for LspConfig {
    fn default() -> Self {
        Self {
            validation: ValidationConfig::default(),
            format: FormatConfig::default(),
            completion: CompletionConfig::default(),
            hover: HoverConfig::default(),
            schema_cache: SchemaCacheConfig::default(),
            trace: TraceConfig::default(),
        }
    }
}

/// Validation configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationConfig {
    /// Enable validation
    pub enabled: bool,

    /// Schema validation type (auto, xsd, dtd, relaxng, none)
    pub schema: String,

    /// Enable schema-aware features (completions, hover, validation)
    pub schema_enabled: bool,

    /// Additional schema locations (workspace-relative paths or URLs)
    #[serde(default)]
    pub schema_locations: Vec<String>,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            schema: "auto".to_string(),
            schema_enabled: true,
            schema_locations: Vec::new(),
        }
    }
}

/// Formatting configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatConfig {
    /// Enable formatting
    pub enabled: bool,

    /// Indentation size (number of spaces)
    pub indent_size: usize,

    /// Use tabs instead of spaces
    pub use_tabs: bool,

    /// Automatically format documents on save
    pub format_on_save: bool,
}

impl Default for FormatConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            indent_size: 2,
            use_tabs: false,
            format_on_save: false,
        }
    }
}

/// Completion configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletionConfig {
    /// Enable completion
    pub enabled: bool,

    /// Auto-close XML tags
    pub auto_close_tags: bool,
}

impl Default for CompletionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_close_tags: true,
        }
    }
}

/// Hover configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoverConfig {
    /// Enable hover
    pub enabled: bool,
}

impl Default for HoverConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Schema cache configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaCacheConfig {
    /// Enable schema caching
    pub enabled: bool,

    /// Maximum number of schemas to cache
    pub size: usize,
}

impl Default for SchemaCacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            size: 100,
        }
    }
}

/// Trace/logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub struct TraceConfig {
    /// Server trace level (off, messages, verbose)
    pub server: String,
}

impl Default for TraceConfig {
    fn default() -> Self {
        Self {
            server: "off".to_string(),
        }
    }
}
