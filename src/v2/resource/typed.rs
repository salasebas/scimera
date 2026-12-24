//! Resource representations accepted by [`Scim`].

use std::borrow::Cow;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::v2::{
    resource::json, schema::validation::Validator, Group, ResourceOperation, Scim, ScimError, User,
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
    use super::{Cow, DeserializeOwned, ResourceOperation, ScimError, Validator, Value};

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
    }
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
}

impl Scim {
    /// Parses and validates the body of a create request. Stores nothing.
    ///
    /// Validation is strict: required attributes must be present and every
    /// schema must be registered. A [`serde_json::Value`] is checked attribute
    /// by attribute. [`User`] and [`Group`] drop unknown sub-attributes while
    /// decoding, before validation can see them.
    ///
    /// The body has no byte limit here. Bound it in the transport.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not valid JSON for `T` or breaks a
    /// schema or create-request rule.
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
    /// schema or replace-request rule.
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
        let resource = json::from_json_slice(body)?;
        self.validate(&resource, operation)?;
        Ok(resource)
    }
}
