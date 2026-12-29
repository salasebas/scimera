//! Resource representations accepted by [`Scim`].

use std::borrow::Cow;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::v2::{
    error::SchemaError, resource::json, schema::validation::Validator, Group, ResourceOperation,
    Scim, ScimError, User,
};

/// A resource that [`Scim`] can validate, patch, match, sort, and project.
///
/// [`User`] and [`Group`] are typed. [`serde_json::Value`] holds any resource
/// that the registry describes, including custom resource types. This trait is
/// sealed.
pub trait Resource: sealed::Resource {}

impl Resource for User {}
impl Resource for Group {}
impl Resource for Value {}

pub(crate) mod sealed {
    use super::{
        lost_member, Cow, DeserializeOwned, ResourceOperation, SchemaError, ScimError, Validator,
        Value,
    };

    pub trait Resource: DeserializeOwned {
        const NAME: &'static str;

        fn document(&self) -> Result<Cow<'_, Value>, serde_json::Error>;

        /// Returns the state that PATCH edits and validation checks. It can hold
        /// values that [`Self::document`] omits, so it must not reach output.
        fn complete_document(&self) -> Result<Value, serde_json::Error> {
            self.document().map(Cow::into_owned)
        }

        fn from_document(document: Value) -> Result<Self, serde_json::Error> {
            serde_json::from_value(document)
        }

        fn validate(
            &self,
            validator: &Validator<'_>,
            operation: ResourceOperation,
        ) -> Result<(), ScimError>;

        /// Converts a `document` that already passed the checks of `operation`.
        ///
        /// `decode` reads the same input as `Self`. A typed resource has rules
        /// of its own, and it cannot hold every attribute that a registry can
        /// declare. Losing one is an error.
        fn from_checked(
            document: Value,
            decode: impl FnOnce() -> Result<Self, ScimError>,
            validator: &Validator<'_>,
            operation: ResourceOperation,
        ) -> Result<Self, ScimError> {
            let resource = decode()?;
            resource.validate(validator, operation)?;
            let kept =
                resource
                    .complete_document()
                    .map_err(|source| SchemaError::Serialization {
                        target: Self::NAME.to_owned(),
                        source: source.into(),
                    })?;
            match lost_member(&document, &kept) {
                Some(subject) => Err(SchemaError::RegistryFault { subject }.into()),
                None => Ok(resource),
            }
        }
    }
}

/// Returns the path of the first assigned member of `input` that `kept` lacks.
fn lost_member(input: &Value, kept: &Value) -> Option<String> {
    match (input, kept) {
        (Value::Object(input), Value::Object(kept)) => {
            input.iter().find_map(|(name, value)| match kept.get(name) {
                Some(kept) => lost_member(value, kept).map(|rest| format!("{name}.{rest}")),
                None if is_unassigned(value) => None,
                None => Some(name.clone()),
            })
        }
        (Value::Array(input), Value::Array(kept)) => input
            .iter()
            .zip(kept)
            .find_map(|(input, kept)| lost_member(input, kept)),
        _ => None,
    }
}

/// RFC 7643 §2.5 treats null and an empty array as no value.
fn is_unassigned(value: &Value) -> bool {
    value.is_null() || value.as_array().is_some_and(Vec::is_empty)
}

impl sealed::Resource for User {
    const NAME: &'static str = "User";

    fn document(&self) -> Result<Cow<'_, Value>, serde_json::Error> {
        serde_json::to_value(self).map(Cow::Owned)
    }

    fn complete_document(&self) -> Result<Value, serde_json::Error> {
        let mut document = serde_json::to_value(self)?;
        if let (Some(password), Some(attributes)) = (&self.password, document.as_object_mut()) {
            let duplicate =
                attributes.insert("password".to_owned(), Value::String(password.clone()));
            if duplicate.is_some() {
                return Err(serde::ser::Error::custom(
                    "User.extensions repeats User.password",
                ));
            }
        }
        Ok(document)
    }

    fn validate(
        &self,
        validator: &Validator<'_>,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        validator.validate_user_for_operation(self, operation)
    }
}

impl sealed::Resource for Group {
    const NAME: &'static str = "Group";

    fn document(&self) -> Result<Cow<'_, Value>, serde_json::Error> {
        serde_json::to_value(self).map(Cow::Owned)
    }

    fn validate(
        &self,
        validator: &Validator<'_>,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        validator.validate_group_for_operation(self, operation)
    }
}

impl sealed::Resource for Value {
    const NAME: &'static str = "Resource";

    fn document(&self) -> Result<Cow<'_, Value>, serde_json::Error> {
        Ok(Cow::Borrowed(self))
    }

    fn from_document(document: Value) -> Result<Self, serde_json::Error> {
        Ok(document)
    }

    fn validate(
        &self,
        validator: &Validator<'_>,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        validator.validate_resource_for_operation(self, operation)
    }

    fn from_checked(
        document: Value,
        _decode: impl FnOnce() -> Result<Self, ScimError>,
        _validator: &Validator<'_>,
        _operation: ResourceOperation,
    ) -> Result<Self, ScimError> {
        Ok(document)
    }
}

impl Scim {
    /// Parses and validates the body of a create request. Stores nothing.
    ///
    /// Validation is strict: required attributes must be present, and every
    /// schema, attribute, and sub-attribute must be registered. The complete
    /// body is checked before it becomes a `T`, so [`User`], [`Group`], and
    /// [`serde_json::Value`] reject the same unknown attributes. Use
    /// [`decode_unvalidated`](crate::v2::decode_unvalidated) for a document
    /// from a peer.
    ///
    /// The body has no byte limit here. Bound it in the transport.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not valid JSON for `T` or breaks a
    /// schema or create-request rule. Returns a server error when the registry
    /// declares an attribute that [`User`] or [`Group`] cannot hold. Read such
    /// a resource as a [`serde_json::Value`].
    pub fn create<T: Resource>(&self, body: impl AsRef<[u8]>) -> Result<T, ScimError> {
        self.receive(body.as_ref(), ResourceOperation::CreateRequest)
    }

    /// Parses and validates the body of a replace request. Stores nothing.
    ///
    /// The same rules as [`Self::create`] apply.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not valid JSON for `T` or breaks a
    /// schema or replace-request rule, and the same server error as
    /// [`Self::create`].
    pub fn replace<T: Resource>(&self, body: impl AsRef<[u8]>) -> Result<T, ScimError> {
        self.receive(body.as_ref(), ResourceOperation::ReplaceRequest)
    }

    /// Validates a resource that did not arrive through [`Self::create`] or
    /// [`Self::replace`], such as a response or a normalized vendor payload.
    ///
    /// # Errors
    ///
    /// Returns an error when the resource breaks a schema rule or a rule of
    /// `operation`.
    pub fn validate<T: Resource>(
        &self,
        resource: &T,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        resource.validate(&Validator::strict(self.registry()), operation)
    }

    /// Validates a resource and accepts common deviations in vendor payloads.
    ///
    /// Compared with [`Self::validate`], this accepts missing required
    /// attributes, unknown attributes, and declared extensions without an object.
    /// It still checks data types, canonical values, and every sub-attribute
    /// rule.
    ///
    /// # Errors
    ///
    /// Returns an error when the resource breaks a remaining schema rule or a
    /// rule of `operation`.
    pub fn validate_tolerant<T: Resource>(
        &self,
        resource: &T,
        operation: ResourceOperation,
    ) -> Result<(), ScimError> {
        resource.validate(&Validator::tolerant(self.registry()), operation)
    }

    fn receive<T: Resource>(
        &self,
        body: &[u8],
        operation: ResourceOperation,
    ) -> Result<T, ScimError> {
        let document = json::from_json_slice_with_target(body, std::any::type_name::<T>())?;
        self.receive_document(document, operation, || json::from_json_slice(body))
    }

    /// Checks the complete `document` before `decode` can drop part of it.
    pub(crate) fn receive_document<T: Resource>(
        &self,
        document: Value,
        operation: ResourceOperation,
        decode: impl FnOnce() -> Result<T, ScimError>,
    ) -> Result<T, ScimError> {
        self.validate(&document, operation)?;
        let validator = Validator::strict(self.registry());
        T::from_checked(document, decode, &validator, operation)
    }
}
