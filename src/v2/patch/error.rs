//! PATCH error helpers.

use crate::v2::{
    error::{
        FilterError, InternalError, MutabilityError, MutabilityRule, OperationContext,
        OperationPhase, PatchError, PatchOperationKind, PathError, ResourceError, SchemaError,
    },
    PatchOp, PatchPath,
};

pub use crate::v2::ScimError;

pub(crate) fn operation_context(
    index: usize,
    op: PatchOp,
    phase: OperationPhase,
    path: Option<&PatchPath>,
) -> OperationContext {
    let mut context = OperationContext::new(index, PatchOperationKind::from(op)).with_phase(phase);
    if let Some(path) = path {
        context = context.with_path(approved_path_metadata(path));
    }
    context
}

pub(crate) fn resource_value_failure(path: impl Into<String>) -> ScimError {
    ResourceError::InvalidValue { path: path.into() }.into()
}

pub(crate) fn path_failure(diagnostic: impl Into<String>) -> ScimError {
    PathError::Malformed {
        diagnostic: diagnostic.into(),
    }
    .into()
}

pub(crate) fn malformed_target(diagnostic: impl Into<String>) -> ScimError {
    ResourceError::ServerState {
        diagnostic: diagnostic.into(),
    }
    .into()
}

pub(crate) fn invariant(diagnostic: impl Into<String>) -> ScimError {
    InternalError::Invariant {
        diagnostic: diagnostic.into(),
    }
    .into()
}

pub(crate) fn mutability_failure(path: impl Into<String>, rule: MutabilityRule) -> ScimError {
    let path = path.into();
    let reason = match rule {
        MutabilityRule::ReadOnly => MutabilityError::ReadOnly { path },
        MutabilityRule::Immutable => MutabilityError::Immutable { path },
    };
    SchemaError::Mutability(reason).into()
}

pub(crate) fn target_absent(context: &OperationContext) -> ScimError {
    PatchError::NoTarget {
        context: context.clone(),
    }
    .into()
}

pub(crate) fn wrap_operation(context: OperationContext, source: ScimError) -> ScimError {
    match &source {
        ScimError::Patch(PatchError::NoTarget { .. }) => source,
        ScimError::Filter(
            FilterError::ResourceDateTime { .. } | FilterError::ResourceFault { .. },
        ) => PatchError::ExistingTarget {
            context,
            source: Box::new(source),
        }
        .into(),
        ScimError::Path(_) => PatchError::Path {
            context: context.with_phase(OperationPhase::PathResolution),
            source: Box::new(source),
        }
        .into(),
        ScimError::Filter(_) => PatchError::Filter {
            context: context.with_phase(OperationPhase::FilterEvaluation),
            source: Box::new(source),
        }
        .into(),
        ScimError::Schema(SchemaError::Mutability(_))
        | ScimError::Resource(ResourceError::Mutability(_)) => PatchError::Mutability {
            context,
            source: Box::new(source),
        }
        .into(),
        ScimError::Resource(ResourceError::ServerState { .. }) => PatchError::ExistingTarget {
            context,
            source: Box::new(source),
        }
        .into(),
        ScimError::Internal(_) => PatchError::Invariant {
            context,
            source: Box::new(source),
        }
        .into(),
        _ => PatchError::Apply {
            context,
            source: Box::new(source),
        }
        .into(),
    }
}

pub(crate) fn approved_path_metadata(path: &PatchPath) -> String {
    path.sub_attribute.as_ref().map_or_else(
        || path.base.to_string(),
        |sub_attr| format!("{}.{}", path.base, sub_attr),
    )
}
