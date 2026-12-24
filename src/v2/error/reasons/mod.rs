//! Structured reasons carried by [`crate::v2::ScimError`].

mod boundaries;
mod internal;
mod operations;
mod parser_request;
mod protocol;
mod redacted_json;
mod service;
mod validation;

pub use boundaries::{
    ETagError, JsonBoundary, JsonError, JsonOperation, SecurityEventError, SecurityEventPayloadKind,
};
#[cfg(feature = "http")]
pub use boundaries::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase};
pub use internal::InternalError;
pub use operations::{
    BulkError, BulkOperationMethod, OperationContext, OperationKind, OperationPhase, PatchError,
    PatchOperationKind,
};
pub use parser_request::{
    FilterError, JsonValueKind, PathBoundary, PathError, ProjectionError, ProjectionSelector,
    SearchError,
};
pub use protocol::ProtocolError;
pub use redacted_json::RedactedJsonError;
pub use service::{ServiceError, UniquenessScope};
pub use validation::{
    AttributeError, ExtensionError, MutabilityError, MutabilityRule, ResourceError, SchemaError,
    SchemaSetError, SensitiveError, SensitiveRule,
};
