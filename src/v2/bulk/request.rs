//! SCIM BulkRequest.

use crate::v2::{
    error::{BulkError, JsonError, OperationContext, OperationPhase, PathError, SchemaError},
    resource::schemas::validate_message_schema,
    BulkMethod, BulkOperation, ETag, ScimError, ScimLimits, BULK_REQUEST_SCHEMA,
};

/// Bulk request message for clients to send.
///
/// A server parses request bodies with [`Scim::bulk`](crate::v2::Scim::bulk).
/// This type does not implement `Deserialize`, so a framework extractor cannot
/// skip those checks.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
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
    pub(super) fn from_slice(input: &[u8], limits: ScimLimits) -> Result<Self, ScimError> {
        check_payload_size(input, limits)?;
        let raw: RawBulkRequest = serde_json::from_slice(input).map_err(decode_error)?;
        Self::from_raw(raw, limits)
    }

    pub(super) fn from_slice_tolerant(input: &[u8], limits: ScimLimits) -> Result<Self, ScimError> {
        check_payload_size(input, limits)?;
        let mut document: serde_json::Value =
            serde_json::from_slice(input).map_err(decode_error)?;
        if let Some(object) = document.as_object_mut() {
            object
                .entry("schemas")
                .or_insert_with(|| serde_json::json!([BULK_REQUEST_SCHEMA]));
        }
        let raw: RawBulkRequest = serde_json::from_value(document).map_err(decode_error)?;
        Self::from_raw(raw, limits)
    }

    fn from_raw(raw: RawBulkRequest, limits: ScimLimits) -> Result<Self, ScimError> {
        let request = Self {
            schemas: raw.schemas,
            fail_on_errors: raw.fail_on_errors,
            operations: raw.operations,
        };
        request.validate(limits)?;
        Ok(request)
    }

    fn validate(&self, limits: ScimLimits) -> Result<(), ScimError> {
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
}

#[derive(serde::Deserialize)]
#[serde(rename = "BulkRequest", rename_all = "camelCase")]
struct RawBulkRequest {
    schemas: Vec<String>,
    fail_on_errors: Option<usize>,
    #[serde(rename = "Operations")]
    operations: Vec<BulkOperation>,
}

fn check_payload_size(input: &[u8], limits: ScimLimits) -> Result<(), ScimError> {
    if input.len() > limits.max_bulk_payload_size {
        return Err(BulkError::PayloadLimit {
            actual: input.len(),
            maximum: limits.max_bulk_payload_size,
        }
        .into());
    }
    Ok(())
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
