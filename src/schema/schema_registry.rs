//! Schema registry with caching and file watching
//!
//! Provides thread-safe schema caching for LSP concurrent requests.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use super::error::{SchemaError, SchemaResult};
use super::schema_types::Schema;
use super::xsd_parser::parse_xsd;

/// Thread-safe schema registry with caching
#[derive(Debug, Clone)]
pub struct SchemaRegistry {
    /// Cached schemas (path -> Schema)
    cache: Arc<RwLock<HashMap<PathBuf, Arc<Schema>>>>,
}

impl SchemaRegistry {
    /// Create a new schema registry
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Parse and cache a schema file
    ///
    /// If the schema is already cached, returns the cached version.
    /// Otherwise, parses the file and adds it to the cache.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the XSD file
    ///
    /// # Returns
    ///
    /// Returns an `Arc<Schema>` on success.
    ///
    /// # Errors
    ///
    /// Returns a `SchemaError` if parsing fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use xml::schema::SchemaRegistry;
    /// use std::path::Path;
    ///
    /// let registry = SchemaRegistry::new();
    /// let schema = registry.parse_and_cache(Path::new("books.xsd"))?;
    /// println!("Cached schema with {} elements", schema.global_elements.len());
    ///
    /// // Second call returns cached version
    /// let schema2 = registry.parse_and_cache(Path::new("books.xsd"))?;
    /// assert!(std::sync::Arc::ptr_eq(&schema, &schema2));
    /// # Ok::<(), xml::schema::SchemaError>(())
    /// ```
    pub fn parse_and_cache(&self, path: &Path) -> SchemaResult<Arc<Schema>> {
        // Check cache first
        {
            let cache = self.cache.read().map_err(|_| {
                SchemaError::ValidationError("Failed to acquire read lock".to_string())
            })?;
            if let Some(schema) = cache.get(path) {
                return Ok(Arc::clone(schema));
            }
        }

        // Parse schema
        let schema = parse_xsd(path)?;
        let schema_arc = Arc::new(schema);

        // Cache it
        {
            let mut cache = self.cache.write().map_err(|_| {
                SchemaError::ValidationError("Failed to acquire write lock".to_string())
            })?;
            cache.insert(path.to_path_buf(), Arc::clone(&schema_arc));
        }

        Ok(schema_arc)
    }

    /// Get a cached schema without parsing
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the XSD file
    ///
    /// # Returns
    ///
    /// Returns `Some(Arc<Schema>)` if cached, `None` otherwise.
    pub fn get_cached(&self, path: &Path) -> Option<Arc<Schema>> {
        let cache = self.cache.read().ok()?;
        cache.get(path).map(Arc::clone)
    }

    /// Invalidate a cached schema
    ///
    /// Removes the schema from the cache, forcing a re-parse on next access.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the XSD file to invalidate
    pub fn invalidate(&self, path: &Path) {
        if let Ok(mut cache) = self.cache.write() {
            cache.remove(path);
        }
    }

    /// Discover schema from XML document
    ///
    /// Parses the XML file and extracts xsi:schemaLocation attribute.
    ///
    /// # Arguments
    ///
    /// * `xml_path` - Path to the XML file
    ///
    /// # Returns
    ///
    /// Returns the path to the schema file if found.
    pub fn discover_schema(&self, _xml_path: &Path) -> Option<PathBuf> {
        // TODO: Implement schema discovery from xsi:schemaLocation
        // This will be implemented in Phase 2
        None
    }
}

impl Default for SchemaRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = SchemaRegistry::new();
        assert!(registry.get_cached(Path::new("test.xsd")).is_none());
    }

    #[test]
    fn test_invalidate_uncached() {
        let registry = SchemaRegistry::new();
        // Should not panic
        registry.invalidate(Path::new("test.xsd"));
    }
}
