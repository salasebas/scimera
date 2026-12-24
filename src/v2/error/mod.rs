//! SCIM error types and ErrorResponse serialization.

pub mod error_response;
pub mod reasons;
pub mod scim_error;
pub mod scim_type;
pub mod status;

pub use error_response::ErrorResponse;
pub use reasons::{
    AttributeError, BulkError, BulkOperationMethod, ETagError, ExtensionError, FilterError,
    InternalError, JsonBoundary, JsonError, JsonOperation, JsonValueKind, MutabilityError,
    MutabilityRule, OperationContext, OperationKind, OperationPhase, PatchError,
    PatchOperationKind, PathBoundary, PathError, ProjectionError, ProjectionSelector,
    ProtocolError, RedactedJsonError, ResourceError, SchemaError, SchemaSetError, SearchError,
    SecurityEventError, SecurityEventPayloadKind, SensitiveError, SensitiveRule, ServiceError,
    UniquenessScope,
};
#[cfg(feature = "http")]
pub use reasons::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase};
pub use scim_error::ScimError;
pub use scim_type::ScimType;
pub use status::ScimStatus;
