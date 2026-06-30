//! HTTP-neutral helpers behind the `http` feature.

pub mod async_request;
pub mod conditional;
pub mod content_type;
pub mod request;
pub mod response;

pub use async_request::{
    bulk_async_transaction_id, ScimAsyncAcceptedResponse, ScimAsyncPreference,
    PREFERENCE_APPLIED_HEADER, PREFER_HEADER, RESPOND_ASYNC_PREFERENCE, SET_TXN_HEADER,
};
pub use conditional::{evaluate_conditional_headers, ConditionalRequestDecision};
pub use content_type::scim_json_content_type;
pub use request::{
    validate_request_content_type, validate_scim_accept, validate_scim_json_content_type,
    ScimHttpMethod, ScimHttpRequest, ScimRequestTarget, ScimResourceEndpoint,
};
pub use response::ScimHttpResponse;
