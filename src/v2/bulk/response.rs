//! SCIM BulkResponse.

use crate::v2::{
    error::error_response::validate_status_string, resource::schemas::validate_message_schema,
    ETag, ScimError, BULK_RESPONSE_SCHEMA,
};

/// Standard SCIM BulkResponse body.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct BulkResponse {
    /// BulkResponse schema URN.
    pub schemas: Vec<String>,
    /// Operation responses.
    #[serde(rename = "Operations")]
    pub operations: Vec<BulkOperationResponse>,
}

impl BulkResponse {
    /// Creates a BulkResponse.
    #[must_use]
    pub fn new(operations: Vec<BulkOperationResponse>) -> Self {
        Self {
            schemas: vec![BULK_RESPONSE_SCHEMA.to_owned()],
            operations,
        }
    }

    /// Validates protocol-level BulkResponse shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, BULK_RESPONSE_SCHEMA, "BulkResponse")?;
        for operation in &self.operations {
            operation.validate()?;
        }
        Ok(())
    }
}

/// SCIM Bulk operation response.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkOperationResponse {
    /// Method.
    pub method: String,
    /// Optional bulk id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bulk_id: Option<String>,
    /// Optional version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Optional location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Status string.
    pub status: String,
    /// Optional response body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<serde_json::Value>,
}

impl BulkOperationResponse {
    /// Validates protocol-level Bulk operation response shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        if self.method.trim().is_empty() {
            return Err(ScimError::invalid_value(
                "BulkResponse operation method must not be empty",
            ));
        }
        validate_status_string(&self.status)?;
        if let Some(version) = &self.version {
            ETag::parse(version)?;
        }
        Ok(())
    }
}
