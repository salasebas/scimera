//! SCIM BulkRequest.

use crate::v2::{
    error::{BulkError, JsonError, OperationContext, OperationPhase, PathError, SchemaError},
    resource::schemas::validate_message_schema,
    BulkMethod, BulkOperation, ETag, ScimError, ScimLimits, BULK_REQUEST_SCHEMA,
};

/// Standard SCIM BulkRequest body.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkRequest {
    /// BulkRequest schema URN.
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
            return Err(SchemaError::InvalidValue {
                path: "Operations".to_owned(),
            }
            .into());
        }
        if self.operations.len() > limits.max_bulk_operations {
            return Err(BulkError::OperationLimit {
                actual: self.operations.len(),
                maximum: limits.max_bulk_operations,
            }
            .into());
        }
        let mut bulk_ids = std::collections::BTreeMap::new();
        for (index, operation) in self.operations.iter().enumerate() {
            validate_operation(index, operation)?;
            if let Some(bulk_id) = &operation.bulk_id {
                if let Some(first_index) = bulk_ids.insert(bulk_id.as_str(), index) {
                    return Err(BulkError::DuplicateBulkId {
                        first_index,
                        context: operation_context(
                            index,
                            operation.method,
                            OperationPhase::RequestValidation,
                        ),
                    }
                    .into());
                }
            }
        }
        Ok(())
    }

    /// Parses a BulkRequest from a JSON string using [`ScimLimits::default`].
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        Self::from_json_str_with_limits(input, ScimLimits::default())
    }

    /// Parses a BulkRequest from JSON bytes using [`ScimLimits::default`].
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        Self::from_json_slice_with_limits(input, ScimLimits::default())
    }

    /// Parses a BulkRequest from a JSON value.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        decode_value(value)
    }

    /// Serializes this BulkRequest to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        serde_json::to_string(self).map_err(|source| {
            JsonError::Encode {
                target: "BulkRequest".to_owned(),
                source: source.into(),
            }
            .into()
        })
    }

    /// Serializes this BulkRequest to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        serde_json::to_value(self).map_err(|source| {
            JsonError::Encode {
                target: "BulkRequest".to_owned(),
                source: source.into(),
            }
            .into()
        })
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
            return Err(BulkError::PayloadLimit {
                actual: input.len(),
                maximum: limits.max_bulk_payload_size,
            }
            .into());
        }
        serde_json::from_slice(input).map_err(decode_error)
    }

    /// Parses a BulkRequest JSON string after enforcing the configured payload size limit.
    pub fn from_json_str_with_limits(input: &str, limits: ScimLimits) -> Result<Self, ScimError> {
        Self::from_json_slice_with_limits(input.as_bytes(), limits)
    }

    /// Parses a BulkRequest from a JSON value, filling an absent `schemas` field.
    pub fn from_json_value_tolerant(mut value: serde_json::Value) -> Result<Self, ScimError> {
        fill_missing_bulk_request_schemas(&mut value);
        decode_value(value)
    }

    /// Parses a BulkRequest with default limits, filling an absent `schemas` field.
    pub fn from_json_str_tolerant(input: &str) -> Result<Self, ScimError> {
        Self::from_json_str_tolerant_with_limits(input, ScimLimits::default())
    }

    /// Parses BulkRequest bytes with default limits, filling an absent `schemas` field.
    pub fn from_json_slice_tolerant(input: &[u8]) -> Result<Self, ScimError> {
        Self::from_json_slice_tolerant_with_limits(input, ScimLimits::default())
    }

    /// Parses a tolerant BulkRequest JSON string after enforcing the payload size limit.
    pub fn from_json_str_tolerant_with_limits(
        input: &str,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        Self::from_json_slice_tolerant_with_limits(input.as_bytes(), limits)
    }

    /// Parses tolerant BulkRequest JSON bytes after enforcing the payload size limit.
    pub fn from_json_slice_tolerant_with_limits(
        input: &[u8],
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        if input.len() > limits.max_bulk_payload_size {
            return Err(BulkError::PayloadLimit {
                actual: input.len(),
                maximum: limits.max_bulk_payload_size,
            }
            .into());
        }
        let value = serde_json::from_slice(input).map_err(decode_error)?;
        Self::from_json_value_tolerant(value)
    }
}

fn default_bulk_request_schemas() -> Vec<String> {
    vec![BULK_REQUEST_SCHEMA.to_owned()]
}

fn fill_missing_bulk_request_schemas(value: &mut serde_json::Value) {
    if let Some(object) = value.as_object_mut() {
        object
            .entry("schemas")
            .or_insert_with(|| serde_json::json!(default_bulk_request_schemas()));
    }
}

fn validate_operation(index: usize, operation: &BulkOperation) -> Result<(), ScimError> {
    let context = || operation_context(index, operation.method, OperationPhase::RequestValidation);
    validate_bulk_path(operation.method, &operation.path).map_err(|source| {
        BulkError::PathRule {
            context: context(),
            source: Box::new(source),
        }
    })?;
    validate_bulk_id(operation).map_err(|source| BulkError::BulkIdRule {
        context: context(),
        source: Box::new(source),
    })?;
    validate_bulk_data(operation).map_err(|source| BulkError::DataRule {
        context: context(),
        source: Box::new(source),
    })?;
    validate_version(operation).map_err(|source| BulkError::VersionRule {
        context: context(),
        source: Box::new(source),
    })?;
    Ok(())
}

fn validate_bulk_path(method: BulkMethod, path: &str) -> Result<(), ScimError> {
    let trimmed_path = path.trim();
    if trimmed_path.is_empty() {
        return Err(path_error("empty operation path"));
    }
    if path != trimmed_path {
        return Err(path_error("operation path has surrounding whitespace"));
    }
    if !path.starts_with('/') {
        return Err(path_error("operation path is not service-root relative"));
    }
    if path.contains('?') || path.contains('#') {
        return Err(path_error("operation path contains query or fragment"));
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
        return Err(path_error("operation path contains an invalid segment"));
    }
    match (method, segments.as_slice()) {
        (BulkMethod::Post, [endpoint]) if is_bulk_collection_endpoint(endpoint) => Ok(()),
        (BulkMethod::Post, _) => Err(path_error("POST path does not target a collection")),
        (BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, [endpoint, id])
            if is_bulk_collection_endpoint(endpoint) && is_bulk_resource_id(id) =>
        {
            Ok(())
        }
        (BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, _) => {
            Err(path_error("operation path does not target a resource"))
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
        (BulkMethod::Post, _) => Err(invalid_field("Operations.bulkId")),
        (_, Some(bulk_id)) if bulk_id.trim().is_empty() => Err(invalid_field("Operations.bulkId")),
        _ => Ok(()),
    }
}

fn validate_bulk_data(operation: &BulkOperation) -> Result<(), ScimError> {
    match operation.method {
        BulkMethod::Post | BulkMethod::Put | BulkMethod::Patch if operation.data.is_some() => {
            Ok(())
        }
        BulkMethod::Post | BulkMethod::Put | BulkMethod::Patch => {
            Err(invalid_field("Operations.data"))
        }
        BulkMethod::Delete if operation.data.is_none() => Ok(()),
        BulkMethod::Delete => Err(invalid_field("Operations.data")),
    }
}

fn validate_version(operation: &BulkOperation) -> Result<(), ScimError> {
    match (operation.method, operation.version.as_deref()) {
        (BulkMethod::Post, Some(_)) => Err(invalid_field("Operations.version")),
        (BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, Some(version)) => {
            ETag::parse(version)?;
            Ok(())
        }
        (BulkMethod::Post | BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete, None) => {
            Ok(())
        }
    }
}

fn decode_value(value: serde_json::Value) -> Result<BulkRequest, ScimError> {
    serde_json::from_value(value).map_err(decode_error)
}

fn decode_error(source: serde_json::Error) -> ScimError {
    BulkError::Syntax {
        source: Box::new(
            JsonError::Decode {
                target: "BulkRequest".to_owned(),
                source: source.into(),
            }
            .into(),
        ),
    }
    .into()
}

fn invalid_field(path: &str) -> ScimError {
    SchemaError::InvalidValue {
        path: path.to_owned(),
    }
    .into()
}

fn path_error(diagnostic: &'static str) -> ScimError {
    PathError::Malformed {
        diagnostic: diagnostic.to_owned(),
    }
    .into()
}

fn operation_context(index: usize, method: BulkMethod, phase: OperationPhase) -> OperationContext {
    OperationContext::new(index, method.as_str()).with_phase(phase)
}
