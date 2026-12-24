//! SCIM PatchRequest.

use crate::v2::{
    error::{
        JsonError, OperationContext, OperationPhase, PatchError, PatchOperationKind, ResourceError,
    },
    resource::schemas::validate_message_schema,
    PatchOp, PatchOperation, PatchPath, ScimError, ScimLimits, PATCH_OP_SCHEMA,
};

/// Standard SCIM PATCH request body.
///
/// The [`serde::Deserialize`] implementation reports semantic path and filter
/// failures through serde's text-only error channel. Use
/// [`PatchRequest::from_json_str`], [`PatchRequest::from_json_slice`], or
/// [`PatchRequest::from_json_value`] when callers need a structured
/// [`ScimError`] with operation context.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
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
        let raw = serde_json::from_str(input).map_err(patch_json_error)?;
        Self::from_raw(raw)
    }

    /// Parses a PatchRequest from JSON bytes without running protocol validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        let raw = serde_json::from_slice(input).map_err(patch_json_error)?;
        Self::from_raw(raw)
    }

    /// Parses a PatchRequest from a JSON value without running protocol validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        let raw = serde_json::from_value(value).map_err(patch_json_error)?;
        Self::from_raw(raw)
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

    fn from_raw(raw: RawPatchRequest) -> Result<Self, ScimError> {
        let operations = raw
            .operations
            .into_iter()
            .enumerate()
            .map(|(index, operation)| parse_raw_operation(index, operation))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            schemas: raw.schemas,
            operations,
        })
    }
}

impl<'de> serde::Deserialize<'de> for PatchRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = SerdePatchRequest::deserialize(deserializer)?;
        Ok(Self {
            schemas: value.schemas,
            operations: value.operations,
        })
    }
}

#[derive(serde::Deserialize)]
struct SerdePatchRequest {
    #[serde(default)]
    schemas: Vec<String>,
    #[serde(rename = "Operations")]
    operations: Vec<PatchOperation>,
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
    value: Option<serde_json::Value>,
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

fn parse_raw_operation(index: usize, raw: RawPatchOperation) -> Result<PatchOperation, ScimError> {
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
        .map(PatchPath::parse)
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
        let approved_path = path.sub_attr.as_ref().map_or_else(
            || path.base.to_string(),
            |sub_attr| format!("{}.{}", path.base, sub_attr),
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
