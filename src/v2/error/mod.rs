//! SCIM error types and ErrorResponse serialization.

pub mod error_response;
pub mod scim_error;
pub mod scim_type;
pub mod status;

pub use error_response::ErrorResponse;
pub use scim_error::ScimError;
pub use scim_type::ScimType;
pub use status::ScimStatus;
