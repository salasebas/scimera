//! HTTP-neutral helpers behind the `http` feature.

mod async_request;
mod conditional;
mod request;

pub use async_request::{
    bulk_async_transaction_id, ScimAsyncAcceptedResponse, ScimAsyncPreference,
};
pub use conditional::{
    ConditionalHeaders, ConditionalRequestDecision, CurrentResource, IfMatchPolicy,
};
pub use request::{
    validate_request_content_type, validate_scim_accept, ScimHttpMethod, ScimHttpRequest,
    ScimRequestTarget, ScimResourceEndpoint,
};
