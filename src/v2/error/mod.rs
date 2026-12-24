//! SCIM error types and ErrorResponse serialization.

pub(crate) mod error_response;
pub(crate) mod reasons;
pub(crate) mod scim_error;
pub(crate) mod scim_type;
pub(crate) mod status;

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
