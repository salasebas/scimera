//! SCIM BulkResponse.

use crate::v2::{
    error::{
        error_response::validate_status_string, BulkError, OperationContext, OperationPhase,
        SchemaError,
    },
    redaction::Redacted,
    resource::schemas::validate_message_schema,
    ETag, ScimError, BULK_RESPONSE_SCHEMA,
};

/// Standard SCIM BulkResponse body.
///
/// A server gets one from [`Bulk::finish`](crate::v2::Bulk::finish).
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

    /// Serializes this BulkResponse to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this BulkResponse to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Validates protocol-level BulkResponse shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, BULK_RESPONSE_SCHEMA, "BulkResponse").map_err(
            |source| BulkError::Invariant {
                source: Box::new(source),
            },
        )?;
        for (index, operation) in self.operations.iter().enumerate() {
            operation.validate_at(index)?;
        }
        Ok(())
    }
}

/// SCIM Bulk operation response.
///
/// `Debug` redacts `response`, which can hold resource data.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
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

impl std::fmt::Debug for BulkOperationResponse {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            method,
            bulk_id,
            version,
            location,
            status,
            response,
        } = self;
        formatter
            .debug_struct("BulkOperationResponse")
            .field("method", method)
            .field("bulk_id", bulk_id)
            .field("version", version)
            .field("location", location)
            .field("status", status)
            .field("response", &response.as_ref().map(|_| Redacted))
            .finish()
    }
}

impl BulkOperationResponse {
    /// Validates protocol-level Bulk operation response shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_at(0)
    }

    pub(crate) fn validate_at(&self, index: usize) -> Result<(), ScimError> {
        let context = || {
            OperationContext::new(index, self.method.as_str())
                .with_phase(OperationPhase::ResponseValidation)
        };
        validate_method(&self.method).map_err(|source| BulkError::ResponseValidation {
            context: context(),
            source: Box::new(source),
        })?;
        validate_status_string(&self.status).map_err(|source| BulkError::ResponseValidation {
            context: context(),
            source: Box::new(source),
        })?;
        if let Some(version) = &self.version {
            ETag::parse(version).map_err(|source| BulkError::ResponseValidation {
                context: context(),
                source: Box::new(source),
            })?;
        }
        Ok(())
    }
}

fn validate_method(method: &str) -> Result<(), ScimError> {
    if matches!(method, "POST" | "PUT" | "PATCH" | "DELETE") {
        Ok(())
    } else {
        Err(SchemaError::InvalidValue {
            path: "BulkResponse.Operations.method".to_owned(),
        }
        .into())
    }
}
