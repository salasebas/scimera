//! HTTP-neutral helpers behind the `http` feature.

pub mod conditional;
pub mod content_type;
pub mod request;
pub mod response;

pub use conditional::{evaluate_conditional_headers, ConditionalRequestDecision};
pub use content_type::scim_json_content_type;
pub use request::{
    validate_request_content_type, validate_scim_accept, validate_scim_json_content_type,
    ScimHttpMethod, ScimHttpRequest, ScimRequestTarget, ScimResourceEndpoint,
};
pub use response::ScimHttpResponse;
