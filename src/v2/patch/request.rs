//! SCIM PatchRequest.

use crate::v2::{
    error::{
        JsonError, OperationContext, OperationPhase, PatchError, PatchOperationKind, ResourceError,
    },
    resource::schemas::validate_message_schema,
    PatchOp, PatchOperation, PatchPath, ScimError, ScimLimits, PATCH_OP_SCHEMA,
};

/// PATCH request message for clients to send.
///
/// A server parses request bodies with [`Scim::patch`](crate::v2::Scim::patch).
/// This type does not implement `Deserialize`, so a framework extractor cannot
/// skip those checks.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct PatchRequest {
    /// PatchOp schema URN.
    pub schemas: Vec<String>,
    /// Operations to apply.
    #[serde(rename = "Operations")]
    pub operations: Vec<PatchOperation>,
}

impl PatchRequest {
    pub(super) fn from_slice(input: &[u8], limits: ScimLimits) -> Result<Self, ScimError> {
        let raw = serde_json::from_slice(input).map_err(patch_json_error)?;
        Self::from_raw(raw, limits)
    }

    pub(super) fn from_document(
        document: serde_json::Value,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        let raw = serde_json::from_value(document).map_err(patch_json_error)?;
        Self::from_raw(raw, limits)
    }

    /// Serializes this PatchRequest to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this PatchRequest to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    pub(super) fn validate(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, PATCH_OP_SCHEMA, "PatchRequest").map_err(
            |source| {
                ScimError::from(PatchError::RequestShape {
                    source: Box::new(source),
                })
            },
        )?;
        if self.operations.is_empty() {
            return Err(PatchError::RequestShape {
                source: Box::new(
                    ResourceError::InvalidValue {
                        path: "Operations".to_owned(),
                    }
                    .into(),
                ),
            }
            .into());
        }
        if self.operations.len() > limits.max_patch_operations {
            return Err(PatchError::LimitExceeded {
                actual: self.operations.len(),
                maximum: limits.max_patch_operations,
            }
            .into());
        }
        for (index, operation) in self.operations.iter().enumerate() {
            validate_operation(index, operation)?;
        }
        Ok(())
    }

    fn from_raw(raw: RawPatchRequest, limits: ScimLimits) -> Result<Self, ScimError> {
        let operations = raw
            .operations
            .into_iter()
            .enumerate()
            .map(|(index, operation)| parse_raw_operation(index, operation, limits))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            schemas: raw.schemas,
            operations,
        })
    }
}

#[derive(serde::Deserialize)]
struct RawPatchRequest {
    #[serde(default)]
    schemas: Vec<String>,
    #[serde(rename = "Operations")]
    operations: Vec<RawPatchOperation>,
}

#[derive(serde::Deserialize)]
struct RawPatchOperation {
    op: String,
    path: Option<String>,
    #[serde(default, deserialize_with = "present_value")]
    value: Option<serde_json::Value>,
}

fn present_value<'de, D>(deserializer: D) -> Result<Option<serde_json::Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
}

fn patch_json_error(source: serde_json::Error) -> ScimError {
    PatchError::RequestShape {
        source: Box::new(
            JsonError::Decode {
                target: "PatchRequest".to_owned(),
                source: source.into(),
            }
            .into(),
        ),
    }
    .into()
}

fn parse_raw_operation(
    index: usize,
    raw: RawPatchOperation,
    limits: ScimLimits,
) -> Result<PatchOperation, ScimError> {
    let op = parse_operation_kind(&raw.op).ok_or_else(|| {
        ScimError::from(PatchError::OperationValidation {
            context: OperationContext::new(index, crate::v2::error::OperationKind::Unknown),
            source: Box::new(
                ResourceError::InvalidValue {
                    path: "Operations.op".to_owned(),
                }
                .into(),
            ),
        })
    })?;
    let context = operation_context(index, op, OperationPhase::PathResolution, None);
    let path = raw
        .path
        .as_deref()
        .map(|path| PatchPath::parse(path, limits))
        .transpose()
        .map_err(|source| wrap_path_source(context, source))?;
    Ok(PatchOperation {
        op,
        path,
        value: raw.value,
    })
}

fn parse_operation_kind(value: &str) -> Option<PatchOp> {
    match value.to_ascii_lowercase().as_str() {
        "add" => Some(PatchOp::Add),
        "replace" => Some(PatchOp::Replace),
        "remove" => Some(PatchOp::Remove),
        _ => None,
    }
}

fn validate_operation(index: usize, operation: &PatchOperation) -> Result<(), ScimError> {
    let context = operation_context(
        index,
        operation.op,
        OperationPhase::RequestValidation,
        operation.path.as_ref(),
    );
    match operation.op {
        PatchOp::Add | PatchOp::Replace => {
            let value = operation
                .value
                .as_ref()
                .ok_or_else(|| operation_validation_error(context.clone(), "Operations.value"))?;
            if operation.path.is_none() && !value.is_object() {
                return Err(operation_validation_error(context, "Operations.value"));
            }
        }
        PatchOp::Remove => {
            if operation.path.is_none() {
                return Err(PatchError::Path {
                    context,
                    source: Box::new(crate::v2::error::PathError::Empty.into()),
                }
                .into());
            }
        }
    }
    Ok(())
}

fn operation_validation_error(context: OperationContext, path: &str) -> ScimError {
    PatchError::OperationValidation {
        context,
        source: Box::new(
            ResourceError::InvalidValue {
                path: path.to_owned(),
            }
            .into(),
        ),
    }
    .into()
}

fn operation_context(
    index: usize,
    op: PatchOp,
    phase: OperationPhase,
    path: Option<&PatchPath>,
) -> OperationContext {
    let mut context = OperationContext::new(index, PatchOperationKind::from(op)).with_phase(phase);
    if let Some(path) = path {
        let approved_path = path.sub_attribute.as_ref().map_or_else(
            || path.base.to_string(),
            |name| format!("{}.{name}", path.base),
        );
        context = context.with_path(approved_path);
    }
    context
}

fn wrap_path_source(context: OperationContext, source: ScimError) -> ScimError {
    if matches!(source, ScimError::Filter(_)) {
        PatchError::Filter {
            context: context.with_phase(OperationPhase::FilterEvaluation),
            source: Box::new(source),
        }
        .into()
    } else {
        PatchError::Path {
            context,
            source: Box::new(source),
        }
        .into()
    }
}
