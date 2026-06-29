//! Extension container map.

use indexmap::IndexMap;

/// Extension map keyed by schema URN.
pub type ExtensionContainer = IndexMap<String, serde_json::Value>;
