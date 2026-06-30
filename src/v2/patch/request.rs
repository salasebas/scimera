//! SCIM PatchRequest.

use crate::v2::{
    resource::schemas::validate_message_schema, PatchOp, PatchOperation, ScimError, ScimLimits,
    PATCH_OP_SCHEMA,
};

/// Standard SCIM PATCH request body.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PatchRequest {
    /// PatchOp schema URN.
    #[serde(default)]
    pub schemas: Vec<String>,
    /// Operations to apply.
    #[serde(rename = "Operations")]
    pub operations: Vec<PatchOperation>,
}

impl PatchRequest {
    /// Parses a PatchRequest from a JSON string without running protocol validation.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a PatchRequest from JSON bytes without running protocol validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a PatchRequest from a JSON value without running protocol validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }

    /// Serializes this PatchRequest to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this PatchRequest to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Validates protocol-level PATCH message invariants with default limits.
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_with_limits(ScimLimits::default())
    }

    /// Validates protocol-level PATCH message invariants with explicit limits.
    pub fn validate_with_limits(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, PATCH_OP_SCHEMA, "PatchRequest")?;
        if self.operations.is_empty() {
            return Err(ScimError::invalid_value(
                "PatchRequest Operations must not be empty",
            ));
        }
        if self.operations.len() > limits.max_patch_operations {
            return Err(ScimError::too_many("PATCH operation limit exceeded"));
        }
        for operation in &self.operations {
            validate_operation(operation)?;
        }
        Ok(())
    }
}

fn validate_operation(operation: &PatchOperation) -> Result<(), ScimError> {
    match operation.op {
        PatchOp::Add | PatchOp::Replace => {
            let value = operation.value.as_ref().ok_or_else(|| {
                ScimError::invalid_value(format!("{} operation requires value", operation.op))
            })?;
            if operation.path.is_none() && !value.is_object() {
                return Err(ScimError::invalid_value(format!(
                    "{} operation without path requires an object value",
                    operation.op
                )));
            }
        }
        PatchOp::Remove => {
            if operation.path.is_none() {
                return Err(ScimError::invalid_path("remove operation requires path"));
            }
        }
    }
    Ok(())
}
