//! SCIM filter literal values.

/// SCIM filter literal value.
#[derive(Debug, Clone, PartialEq)]
pub enum ScimValue {
    /// String literal.
    String(String),
    /// Boolean literal.
    Bool(bool),
    /// Numeric literal.
    Number(serde_json::Number),
    /// Null literal.
    Null,
}

impl ScimValue {
    /// Converts a JSON scalar value into a filter value.
    #[must_use]
    pub fn from_json(value: &serde_json::Value) -> Option<Self> {
        match value {
            serde_json::Value::String(value) => Some(Self::String(value.clone())),
            serde_json::Value::Bool(value) => Some(Self::Bool(*value)),
            serde_json::Value::Number(value) => Some(Self::Number(value.clone())),
            serde_json::Value::Null => Some(Self::Null),
            serde_json::Value::Array(_) | serde_json::Value::Object(_) => None,
        }
    }
}

impl std::fmt::Display for ScimValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::String(value) => match serde_json::to_string(value) {
                Ok(encoded) => formatter.write_str(&encoded),
                Err(_) => Err(std::fmt::Error),
            },
            Self::Bool(value) => write!(formatter, "{value}"),
            Self::Number(value) => write!(formatter, "{value}"),
            Self::Null => formatter.write_str("null"),
        }
    }
}
