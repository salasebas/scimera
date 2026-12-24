//! Decoding of documents that were not validated.

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::v2::{
    resource::json, AnyResource, BulkResponse, EnterpriseUser, ErrorResponse, Group, ListResponse,
    ResourceType, Schema, ScimError, ServiceProviderConfig, User,
};

/// A SCIM document that [`decode_unvalidated`] can read. This trait is sealed.
pub trait Document: sealed::Document {}

mod sealed {
    use super::{json, DeserializeOwned, ScimError};

    pub trait Document: Sized {
        fn decode(input: &[u8]) -> Result<Self, ScimError>;
    }

    pub(super) fn decode<T: DeserializeOwned>(input: &[u8]) -> Result<T, ScimError> {
        json::from_json_slice(input)
    }
}

macro_rules! documents {
    ($($document:ty),+ $(,)?) => {
        $(
            impl Document for $document {}

            impl sealed::Document for $document {
                fn decode(input: &[u8]) -> Result<Self, ScimError> {
                    sealed::decode(input)
                }
            }
        )+
    };
}

documents!(
    User,
    Group,
    EnterpriseUser,
    Schema,
    ResourceType,
    ServiceProviderConfig,
    BulkResponse,
    ErrorResponse,
    Value,
);

impl<T: DeserializeOwned> Document for ListResponse<T> {}

impl<T: DeserializeOwned> sealed::Document for ListResponse<T> {
    fn decode(input: &[u8]) -> Result<Self, ScimError> {
        sealed::decode(input)
    }
}

impl Document for AnyResource {}

impl sealed::Document for AnyResource {
    fn decode(input: &[u8]) -> Result<Self, ScimError> {
        json::from_json_slice_with_target::<Value>(input, "AnyResource")?.try_into()
    }
}

/// Decodes a document from a peer or a store. Checks the JSON shape only.
///
/// Use this for responses that a client receives and for stored resources.
/// A server parses request bodies with [`Scim`](crate::v2::Scim), which also
/// validates them.
///
/// ```
/// use scimera::v2::{decode_unvalidated, ListResponse, User};
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let users: ListResponse<User> = decode_unvalidated(
///     r#"{
///         "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
///         "totalResults": 1,
///         "startIndex": 1,
///         "itemsPerPage": 1,
///         "Resources": [{
///             "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
///             "id": "1",
///             "userName": "ada"
///         }]
///     }"#,
/// )?;
/// users.validate()?;
/// assert_eq!(users.resources[0].user_name(), Some("ada"));
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Returns an error when the input is not JSON of the shape of `T`.
/// [`AnyResource`] also reports `schemas` that select no resource type.
pub fn decode_unvalidated<T: Document>(input: impl AsRef<[u8]>) -> Result<T, ScimError> {
    T::decode(input.as_ref())
}
