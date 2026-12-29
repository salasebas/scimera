//! SCIM BulkRequest.

use serde::de::Error as _;

use super::received::{RawOperation, Rejected};
use crate::v2::{
    error::{BulkError, JsonError, OperationContext, OperationPhase, PathError, SchemaError},
    resource::schemas::validate_message_schema,
    BulkMethod, BulkOperation, ETag, SchemaRegistry, Scim, ScimError, ScimLimits,
    BULK_REQUEST_SCHEMA,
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

pub(super) struct ReceivedRequest {
    pub(super) fail_on_errors: Option<usize>,
    pub(super) operations: Vec<Result<BulkOperation, Rejected>>,
}

impl ReceivedRequest {
    pub(super) fn from_slice(input: &[u8], scim: &Scim) -> Result<Self, ScimError> {
        check_payload_size(input, scim.limits())?;
        let raw = RawBulkRequest::decode(input).map_err(decode_error)?;
        if raw.schemas.is_none() {
            return Err(decode_error(serde_json::Error::missing_field("schemas")));
        }
        Self::from_raw(raw, scim)
    }

    pub(super) fn from_slice_tolerant(input: &[u8], scim: &Scim) -> Result<Self, ScimError> {
        check_payload_size(input, scim.limits())?;
        let raw = RawBulkRequest::decode(input).map_err(decode_error)?;
        Self::from_raw(raw, scim)
    }

    fn from_raw(raw: RawBulkRequest, scim: &Scim) -> Result<Self, ScimError> {
        raw.validate(scim.limits())?;
        let mut operations = Vec::with_capacity(raw.operations.len());
        for (index, raw) in raw.operations.into_iter().enumerate() {
            let method = raw.method().to_owned();
            let bulk_id = raw.text("bulkId").map(str::to_owned);
            let path = raw.text("path").unwrap_or_default().to_owned();
            let checked = raw
                .decode(operation_context(index, &method))
                .and_then(|operation| {
                    validate_operation(index, &operation, scim.registry())?;
                    Ok(operation)
                });
            operations.push(checked.map_err(|error| Rejected {
                method,
                bulk_id,
                path,
                error,
            }));
        }
        Ok(Self {
            fail_on_errors: raw.fail_on_errors,
            operations,
        })
    }
}

#[derive(serde::Deserialize)]
#[serde(rename = "BulkRequest", rename_all = "camelCase")]
struct RawBulkRequest {
    #[serde(default, deserialize_with = "non_null")]
    schemas: Option<Vec<String>>,
    fail_on_errors: Option<usize>,
    #[serde(rename = "Operations")]
    operations: Vec<RawOperation>,
}

impl RawBulkRequest {
    fn decode(input: &[u8]) -> serde_json::Result<Self> {
        let text = std::str::from_utf8(input).map_err(serde_json::Error::custom)?;
        let raw = serde_json::from_str(text)?;
        if !text.trim_start().starts_with('{') {
            return Err(serde_json::Error::custom("BulkRequest is not an object"));
        }
        Ok(raw)
    }

    fn validate(&self, limits: ScimLimits) -> Result<(), ScimError> {
        if let Some(schemas) = &self.schemas {
            validate_message_schema(schemas, BULK_REQUEST_SCHEMA, "BulkRequest")?;
        }
        if self.operations.is_empty() {
            return Err(invalid_field("Operations"));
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
            let Some(bulk_id) = operation.text("bulkId").filter(|id| !id.trim().is_empty()) else {
                continue;
            };
            if let Some(first_index) = bulk_ids.insert(bulk_id, index) {
                return Err(BulkError::DuplicateBulkId {
                    first_index,
                    context: operation_context(index, operation.method()),
                }
                .into());
            }
        }
        Ok(())
    }
}

fn non_null<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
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

fn validate_operation(
    index: usize,
    operation: &BulkOperation,
    registry: &SchemaRegistry,
) -> Result<(), ScimError> {
    let context = || operation_context(index, operation.method.as_str());
    validate_bulk_path(operation.method, &operation.path, registry).map_err(|source| {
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

fn validate_bulk_path(
    method: BulkMethod,
    path: &str,
    registry: &SchemaRegistry,
) -> Result<(), ScimError> {
    let trimmed_path = path.trim();
    if trimmed_path.is_empty() {
        return Err(path_error("empty operation path"));
    }
    if path != trimmed_path {
        return Err(path_error("operation path has surrounding whitespace"));
    }
    let path = path
        .strip_prefix('/')
        .ok_or_else(|| path_error("operation path is not service-root relative"))?;
    if path.contains('?') || path.contains('#') {
        return Err(path_error("operation path contains query or fragment"));
    }
    if path
        .split('/')
        .any(|segment| matches!(segment, "" | "." | ".." | ".search"))
    {
        return Err(path_error("operation path contains an invalid segment"));
    }
    let endpoint = match method {
        BulkMethod::Post => path,
        BulkMethod::Put | BulkMethod::Patch | BulkMethod::Delete => {
            super::references::resource_key(path)?.0
        }
    };
    if matches!(
        endpoint.split('/').next(),
        Some("Schemas" | "ResourceTypes" | "ServiceProviderConfig" | "Bulk" | "Me")
    ) || !registry
        .resource_types()
        .any(|ty| ty.endpoint.strip_prefix('/').unwrap_or(&ty.endpoint) == endpoint)
    {
        return Err(path_error(
            "operation path does not target a registered resource type",
        ));
    }
    Ok(())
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
    if operation.method != BulkMethod::Delete && operation.data.is_none() {
        return Err(invalid_field("Operations.data"));
    }
    Ok(())
}

fn validate_version(operation: &BulkOperation) -> Result<(), ScimError> {
    operation.version.as_deref().map(ETag::parse).transpose()?;
    Ok(())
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

fn operation_context(index: usize, method: &str) -> OperationContext {
    OperationContext::new(index, method).with_phase(OperationPhase::RequestValidation)
}
