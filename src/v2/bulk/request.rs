//! SCIM BulkRequest.

use crate::v2::{
    resource::schemas::validate_message_schema, BulkMethod, BulkOperation, ETag, ScimError,
    ScimLimits, BULK_REQUEST_SCHEMA,
};

/// Standard SCIM BulkRequest body.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkRequest {
    /// BulkRequest schema URN.
    #[serde(default = "default_bulk_request_schemas")]
    pub schemas: Vec<String>,
    /// Fail after this many errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on_errors: Option<usize>,
    /// Bulk operations.
    #[serde(rename = "Operations")]
    pub operations: Vec<BulkOperation>,
}

impl BulkRequest {
    /// Validates protocol-level BulkRequest invariants with default limits.
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_with_limits(ScimLimits::default())
    }

    /// Validates protocol-level BulkRequest invariants with explicit limits.
    pub fn validate_with_limits(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, BULK_REQUEST_SCHEMA, "BulkRequest")?;
        if self.operations.is_empty() {
            return Err(ScimError::invalid_value(
                "BulkRequest Operations must not be empty",
            ));
        }
        if self.operations.len() > limits.max_bulk_operations {
            return Err(ScimError::too_many("bulk operation limit exceeded"));
        }
        let mut bulk_ids = std::collections::BTreeSet::new();
        for operation in &self.operations {
            validate_operation(operation)?;
            if let Some(bulk_id) = &operation.bulk_id {
                if !bulk_ids.insert(bulk_id.as_str()) {
                    return Err(ScimError::invalid_value(format!(
                        "BulkRequest operation bulkId must be unique: {bulk_id}"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Parses a BulkRequest JSON byte slice after enforcing the configured payload size limit.
    ///
    /// This helper is framework-neutral: callers can pass the raw request body bytes
    /// before handing the parsed request to [`crate::v2::BulkPlanner`].
    pub fn from_json_slice_with_limits(
        input: &[u8],
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        if input.len() > limits.max_bulk_payload_size {
            return Err(ScimError::too_many("bulk payload size limit exceeded"));
        }
        serde_json::from_slice(input).map_err(|error| {
            ScimError::invalid_syntax(format!("invalid BulkRequest JSON: {error}"))
        })
    }

    /// Parses a BulkRequest JSON string after enforcing the configured payload size limit.
    pub fn from_json_str_with_limits(input: &str, limits: ScimLimits) -> Result<Self, ScimError> {
        Self::from_json_slice_with_limits(input.as_bytes(), limits)
    }
}

fn default_bulk_request_schemas() -> Vec<String> {
    vec![BULK_REQUEST_SCHEMA.to_owned()]
}

fn validate_operation(operation: &BulkOperation) -> Result<(), ScimError> {
    let path = operation.path.as_str();
    let trimmed_path = path.trim();
    if trimmed_path.is_empty() {
        return Err(ScimError::invalid_path(
            "BulkRequest operation path must not be empty",
        ));
    }
    if path != trimmed_path {
        return Err(ScimError::invalid_path(
            "BulkRequest operation path must not include leading or trailing whitespace",
        ));
    }
    validate_bulk_path(operation.method, path)?;
    validate_bulk_id(operation)?;
    validate_bulk_data(operation)?;
    validate_version(operation)?;
    Ok(())
}

fn validate_bulk_path(method: BulkMethod, path: &str) -> Result<(), ScimError> {
    if !path.starts_with('/') {
        return Err(ScimError::invalid_path(
            "BulkRequest operation path must be relative to the SCIM service root",
        ));
    }
    if path.contains('?') || path.contains('#') {
        return Err(ScimError::invalid_path(
            "BulkRequest operation path must not include query or fragment components",
        ));
    }
    let segments = path
        .strip_prefix('/')
        .unwrap_or_default()
        .split('/')
        .collect::<Vec<_>>();
    if segments
        .iter()
        .any(|segment| matches!(*segment, "" | "." | ".."))
    {
        return Err(ScimError::invalid_path(
            "BulkRequest operation path must not include empty or dot segments",
        ));
    }
    match (method, segments.as_slice()) {
        (BulkMethod::Post, [endpoint]) if is_bulk_collection_endpoint(endpoint) => Ok(()),
        (BulkMethod::Post, _) => Err(ScimError::invalid_path(
            "BulkRequest POST path must target a standard SCIM resource collection endpoint",
        )),
        (BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, [endpoint, id])
            if is_bulk_collection_endpoint(endpoint) && is_bulk_resource_id(id) =>
        {
            Ok(())
        }
        (BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, _) => {
            Err(ScimError::invalid_path(
                "BulkRequest PUT, PATCH, and DELETE paths must target a standard SCIM resource",
            ))
        }
    }
}

fn is_bulk_collection_endpoint(endpoint: &str) -> bool {
    matches!(endpoint, "Users" | "Groups" | "Schemas" | "ResourceTypes")
}

fn is_bulk_resource_id(id: &str) -> bool {
    id != ".search"
}

fn validate_bulk_id(operation: &BulkOperation) -> Result<(), ScimError> {
    match (operation.method, operation.bulk_id.as_deref()) {
        (BulkMethod::Post, Some(bulk_id)) if !bulk_id.trim().is_empty() => Ok(()),
        (BulkMethod::Post, _) => Err(ScimError::invalid_value(
            "BulkRequest POST operation requires bulkId",
        )),
        (_, Some(bulk_id)) if bulk_id.trim().is_empty() => Err(ScimError::invalid_value(
            "BulkRequest operation bulkId must not be empty",
        )),
        _ => Ok(()),
    }
}

fn validate_bulk_data(operation: &BulkOperation) -> Result<(), ScimError> {
    match operation.method {
        BulkMethod::Post | BulkMethod::Put | BulkMethod::Patch if operation.data.is_some() => {
            Ok(())
        }
        BulkMethod::Post | BulkMethod::Put | BulkMethod::Patch => Err(ScimError::invalid_value(
            "BulkRequest POST, PUT, and PATCH operations require data",
        )),
        BulkMethod::Delete if operation.data.is_none() => Ok(()),
        BulkMethod::Delete => Err(ScimError::invalid_value(
            "BulkRequest DELETE operation must not include data",
        )),
    }
}

fn validate_version(operation: &BulkOperation) -> Result<(), ScimError> {
    match (operation.method, operation.version.as_deref()) {
        (BulkMethod::Post, Some(_)) => Err(ScimError::invalid_value(
            "BulkRequest POST operation must not include version",
        )),
        (BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, Some(version)) => {
            ETag::parse(version)?;
            Ok(())
        }
        (BulkMethod::Post | BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, None) => {
            Ok(())
        }
    }
}
