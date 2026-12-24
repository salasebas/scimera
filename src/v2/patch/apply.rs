//! Parsed PATCH requests.

use serde_json::Value;

use crate::v2::{
    error::{JsonError, PatchError, ResourceError},
    schema::validation::Validator,
    PatchOperation, PatchRequest, Resource, SchemaRegistry, Scim, ScimError,
};

use super::json_applier;

/// A checked PATCH request, bound to the [`Scim`] that parsed it.
///
/// Get one from [`Scim::patch`] or
/// [`BulkStep::patch`](crate::v2::BulkStep::patch).
#[derive(Debug, Clone)]
pub struct Patch {
    scim: Scim,
    operations: Vec<PatchOperation>,
}

impl Patch {
    /// Returns the operations in request order, for authorization and logs.
    ///
    /// The value of an operation can hold a password. `Debug` redacts it.
    #[must_use]
    pub fn operations(&self) -> &[PatchOperation] {
        &self.operations
    }

    /// Applies every operation to `resource`, or none.
    ///
    /// The result is checked against the schema registry before `resource`
    /// changes. A failed call leaves `resource` as it was, so the same patch
    /// can be applied again to a newer revision after a write conflict.
    ///
    /// A [`User`](crate::v2::User) never serializes its password, so a
    /// successful call clears `user.password`. Read a password change from
    /// [`Self::operations`] or patch a [`serde_json::Value`].
    ///
    /// ```
    /// use scimera::v2::{Scim, User};
    ///
    /// # fn main() -> Result<(), scimera::v2::ScimError> {
    /// let scim = Scim::default();
    /// let mut user = User::builder().user_name("ada").active(true).build();
    /// let patch = scim.patch(
    ///     r#"{
    ///         "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
    ///         "Operations": [
    ///             {"op": "replace", "path": "active", "value": false},
    ///             {"op": "replace", "path": "id", "value": "other"}
    ///         ]
    ///     }"#,
    /// )?;
    ///
    /// assert!(patch.apply(&mut user).is_err());
    /// assert_eq!(user.active, Some(true));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when an operation targets a missing or protected
    /// attribute, or when the result is not a valid resource.
    pub fn apply<T: Resource>(&self, resource: &mut T) -> Result<(), ScimError> {
        let mut document = resource
            .document()
            .map_err(|source| PatchError::TypedEncode {
                source: Box::new(
                    JsonError::Encode {
                        target: T::NAME.to_owned(),
                        source: source.into(),
                    }
                    .into(),
                ),
            })?
            .into_owned();
        apply_document(&mut document, &self.operations, Some(self.scim.registry()))?;
        *resource = T::from_document(document).map_err(|source| PatchError::ResultValidation {
            source: Box::new(
                ResourceError::Decode {
                    target: T::NAME.to_owned(),
                    source: source.into(),
                }
                .into(),
            ),
        })?;
        Ok(())
    }
}

/// Applies `operations` to `document`, which holds partial changes on error.
pub(crate) fn apply_document(
    document: &mut Value,
    operations: &[PatchOperation],
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    json_applier::apply_operations(document, operations, registry)?;
    if let Some(registry) = registry {
        Validator::tolerant(registry)
            .validate_resource(document)
            .map_err(|source| PatchError::ResultValidation {
                source: Box::new(source),
            })?;
    }
    Ok(())
}

impl Scim {
    /// Parses and checks a PATCH request body.
    ///
    /// The filter limits also bound filters inside operation paths. The body
    /// has no byte limit here. Bound it in the transport.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not a valid PatchOp message or
    /// exceeds a configured limit.
    pub fn patch(&self, body: impl AsRef<[u8]>) -> Result<Patch, ScimError> {
        self.checked_patch(PatchRequest::from_slice(body.as_ref(), self.limits())?)
    }

    pub(crate) fn patch_document(&self, document: Value) -> Result<Patch, ScimError> {
        self.checked_patch(PatchRequest::from_document(document, self.limits())?)
    }

    fn checked_patch(&self, request: PatchRequest) -> Result<Patch, ScimError> {
        request.validate(self.limits())?;
        Ok(Patch {
            scim: self.clone(),
            operations: request.operations,
        })
    }
}
