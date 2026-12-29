//! Parsed PATCH requests.

use serde_json::Value;

use crate::v2::{
    error::{ExtensionError, JsonError, PatchError, ResourceError, SchemaError},
    schema::validation::Validator,
    PatchOperation, PatchRequest, Resource, SchemaRegistry, Scim, ScimError,
};

use super::{error::resource_value_failure, json_applier};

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
    /// A [`User`](crate::v2::User) keeps its `password` unless an operation
    /// changes it. Check the resource you store with
    /// [`ResourceOperation::PatchResult`](crate::v2::ResourceOperation::PatchResult)
    /// and the one you return with
    /// [`ResourceOperation::Response`](crate::v2::ResourceOperation::Response).
    ///
    /// An `add` skips values that a multi-valued attribute already contains, so
    /// repeating it leaves `resource` equal. Compare the resource before and
    /// after to decide whether `meta.lastModified` changes.
    /// A remove that matches no records leaves the resource unchanged and
    /// lets the next operation run.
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
    /// Returns an error when an operation clears a required attribute, changes
    /// a protected attribute, lacks a target, or leaves an invalid resource.
    pub fn apply<T: Resource>(&self, resource: &mut T) -> Result<(), ScimError> {
        let mut document =
            resource
                .complete_document()
                .map_err(|source| PatchError::TypedEncode {
                    source: Box::new(
                        JsonError::Encode {
                            target: T::NAME.to_owned(),
                            source: source.into(),
                        }
                        .into(),
                    ),
                })?;
        apply_document(&mut document, &self.operations, Some(self.scim.registry()))
            .map_err(|error| self.blame_request(error, resource))?;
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

    fn blame_request<T: Resource>(&self, error: ScimError, stored: &T) -> ScimError {
        match error {
            ScimError::Patch(PatchError::ExistingTarget { context, .. })
                if !self.faults_on_stored_data(context.index, stored) =>
            {
                PatchError::ResultValidation {
                    source: Box::new(resource_value_failure("Operations.value")),
                }
                .into()
            }
            error => error,
        }
    }

    fn faults_on_stored_data<T: Resource>(&self, index: usize, stored: &T) -> bool {
        let (Some(operation), Ok(mut document)) =
            (self.operations.get(index), stored.complete_document())
        else {
            return true;
        };
        let registry = self.scim.registry();
        if Validator::tolerant(registry)
            .validate_resource(&document)
            .is_err()
        {
            return true;
        }
        matches!(
            json_applier::apply_operations(
                &mut document,
                std::slice::from_ref(operation),
                Some(registry),
            ),
            Err(ScimError::Patch(PatchError::ExistingTarget { .. }))
        )
    }
}

/// Applies `operations` to `document`, which holds partial changes on error.
pub(crate) fn apply_document(
    document: &mut Value,
    operations: &[PatchOperation],
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let already_missing = schemas_without_data(document);
    json_applier::apply_operations(document, operations, registry)?;
    if let Some(registry) = registry {
        Validator::tolerant(registry)
            .validate_resource(document)
            .and_then(|()| ensure_new_extensions_have_data(document, &already_missing))
            .map_err(|source| PatchError::ResultValidation {
                source: Box::new(source),
            })?;
    }
    Ok(())
}

fn schemas_without_data(document: &Value) -> Vec<String> {
    schemas(document)
        .iter()
        .filter_map(Value::as_str)
        .filter(|schema| document.get(schema).is_none())
        .map(ToOwned::to_owned)
        .collect()
}

fn ensure_new_extensions_have_data(
    document: &Value,
    already_missing: &[String],
) -> Result<(), ScimError> {
    let missing = schemas_without_data(document)
        .into_iter()
        .find(|schema| !already_missing.contains(schema));
    match missing {
        Some(schema) => Err(SchemaError::from(ExtensionError::MissingObject { schema }).into()),
        None => Ok(()),
    }
}

fn schemas(document: &Value) -> &[Value] {
    document
        .get("schemas")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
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
