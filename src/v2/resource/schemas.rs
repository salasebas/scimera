//! SCIM schema URN type.

use crate::v2::{error::SchemaSetError, ScimError};

/// SCIM schema URN.
#[derive(
    Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, serde::Deserialize, serde::Serialize,
)]
#[serde(transparent)]
pub struct SchemaUrn(String);

impl SchemaUrn {
    /// Creates a schema URN.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Returns the URN as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for SchemaUrn {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for SchemaUrn {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl std::fmt::Display for SchemaUrn {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

pub(crate) fn validate_message_schema(
    schemas: &[String],
    expected: &str,
    message_name: &str,
) -> Result<(), ScimError> {
    if schemas.len() == 1 && schemas[0] == expected {
        return Ok(());
    }

    Err(
        crate::v2::error::SchemaError::from(SchemaSetError::MessageMismatch {
            message: message_name.to_owned(),
            expected: expected.to_owned(),
        })
        .into(),
    )
}
