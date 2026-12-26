//! HTTP-neutral helpers behind the `http` feature.

mod async_request;
mod conditional;
mod media;
mod request;

pub use async_request::{
    bulk_async_transaction_id, ScimAsyncAcceptedResponse, ScimAsyncPreference,
};
pub use conditional::{
    ConditionalHeaders, ConditionalRequestDecision, CurrentResource, IfMatchPolicy,
};
pub use media::{negotiate_scim_media_type, validate_request_content_type, BodyPresence};
pub use request::{ScimHttpMethod, ScimHttpRequest, ScimRequestTarget, ScimResourceEndpoint};
