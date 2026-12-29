//! Projection API.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::v2::{
    error::{ProjectionError, ProjectionSelector},
    projection::{apply, parser},
    schema::validation::Validator,
    Patch, PatchOp, Resource, Scim, ScimError,
};

/// Checked `attributes` and `excludedAttributes` selectors.
///
/// For the response to a write, add what the client wrote with
/// [`Self::for_write`] or [`Self::for_patch`].
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Projection {
    attributes: Vec<String>,
    excluded_attributes: Vec<String>,
    asserted: BTreeSet<Vec<String>>,
}

impl Projection {
    pub(crate) const fn new(attributes: Vec<String>, excluded_attributes: Vec<String>) -> Self {
        Self {
            attributes,
            excluded_attributes,
            asserted: BTreeSet::new(),
        }
    }

    pub(crate) const fn asserted(&self) -> &BTreeSet<Vec<String>> {
        &self.asserted
    }

    /// Records the attributes of a create or replace request.
    ///
    /// This replaces what an earlier call to this method or [`Self::for_patch`]
    /// recorded.
    ///
    /// [RFC 7643 §7](https://www.rfc-editor.org/rfc/rfc7643.html#section-7)
    /// returns a `returned: request` attribute after a write when the client
    /// specified it. Pass the resource that [`Scim::create`] or
    /// [`Scim::replace`] returned. The stored resource would expose every
    /// `returned: request` attribute that it holds. `excludedAttributes` can
    /// still remove these attributes. `returned: never` and `writeOnly`
    /// attributes stay hidden.
    ///
    /// ```
    /// use scimera::v2::{Scim, User};
    ///
    /// # fn main() -> Result<(), scimera::v2::ScimError> {
    /// let scim = Scim::default();
    /// let request: User = scim.create(
    ///     r#"{"schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"], "userName": "ada"}"#,
    /// )?;
    /// let mut stored = request.clone();
    /// stored.id = Some("2819c223".into());
    ///
    /// let projection = scim.projection([("attributes", "id")])?.for_write(&request)?;
    /// let body = scim.project(&stored, &projection)?;
    /// scim.validate_response(&body, &projection)?;
    /// assert_eq!(body["id"], "2819c223");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error when `request` cannot be read as JSON.
    pub fn for_write<T: Resource>(mut self, request: &T) -> Result<Self, ScimError> {
        let document = request
            .document()
            .map_err(|source| ProjectionError::Output {
                source: source.into(),
            })?;
        self.asserted.clear();
        assert_names(&document, &mut Vec::new(), &mut self.asserted);
        Ok(self)
    }

    /// Records the attributes that a PATCH request targets.
    ///
    /// The rules of [`Self::for_write`] apply. Do not pass the patched resource
    /// to [`Self::for_write`].
    #[must_use]
    pub fn for_patch(mut self, patch: &Patch) -> Self {
        self.asserted.clear();
        for operation in patch.operations() {
            let mut location = Vec::new();
            if let Some(path) = &operation.path {
                location.push(path.base().as_str().to_owned());
                location.extend(path.sub_attribute().map(ToOwned::to_owned));
                self.asserted.insert(location.clone());
            }
            if let (PatchOp::Add | PatchOp::Replace, Some(value)) = (operation.op, &operation.value)
            {
                assert_names(value, &mut location, &mut self.asserted);
            }
        }
        self
    }

    /// Returns requested attributes.
    #[must_use]
    pub fn attributes(&self) -> &[String] {
        &self.attributes
    }

    /// Returns excluded attributes.
    #[must_use]
    pub fn excluded_attributes(&self) -> &[String] {
        &self.excluded_attributes
    }
}

fn assert_names(value: &Value, parent: &mut Vec<String>, asserted: &mut BTreeSet<Vec<String>>) {
    match value {
        Value::Object(object) => {
            for (name, value) in object {
                parent.push(name.clone());
                asserted.insert(parent.clone());
                assert_names(value, parent, asserted);
                parent.pop();
            }
        }
        Value::Array(values) => {
            for value in values {
                assert_names(value, parent, asserted);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

impl Scim {
    /// Parses `attributes` and `excludedAttributes` from decoded query pairs.
    ///
    /// Other keys are ignored. Use this for a request that returns one
    /// resource. [`Self::query`] parses these keys for a list request.
    ///
    /// # Errors
    ///
    /// Returns an error when a selector has an invalid path or too many paths,
    /// or when both selectors have values.
    pub fn projection<K, V>(
        &self,
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Projection, ScimError>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut projection = Projection::default();
        for (key, value) in pairs {
            match key.as_ref() {
                "attributes" => {
                    projection.attributes = parser::parse_list(
                        value.as_ref(),
                        ProjectionSelector::Attributes,
                        self.limits(),
                    )?;
                }
                "excludedAttributes" => {
                    projection.excluded_attributes = parser::parse_list(
                        value.as_ref(),
                        ProjectionSelector::ExcludedAttributes,
                        self.limits(),
                    )?;
                }
                _ => {}
            }
        }
        parser::reject_conflicting_selectors(
            &projection.attributes,
            &projection.excluded_attributes,
        )?;
        Ok(projection)
    }

    /// Builds the JSON that a client may see.
    ///
    /// The result omits every `writeOnly` and `returned: never` attribute that
    /// the registry resolves, in any letter case, even when it is requested.
    ///
    /// # Errors
    ///
    /// Returns an error when a selector names an unknown attribute or the
    /// resource does not match its schemas.
    pub fn project<T: Resource>(
        &self,
        resource: &T,
        projection: &Projection,
    ) -> Result<Value, ScimError> {
        let document = resource
            .document()
            .map_err(|source| ProjectionError::Output {
                source: source.into(),
            })?;
        apply::apply_json_with_registry(projection, &document, self.registry())
    }

    /// Checks the exact body that a client will receive.
    ///
    /// Pass the [`Projection`] that built `response`. A required attribute may
    /// be absent only when that projection can remove it. A value fails when it
    /// is `writeOnly`, `returned: never`, or not selected by the projection.
    /// Validation is strict, as in [`Self::validate`].
    ///
    /// For a response without selectors, pass the default projection, and add
    /// [`Projection::for_write`] or [`Projection::for_patch`] after a write.
    ///
    /// # Errors
    ///
    /// Returns an error when a selector names an unknown attribute or
    /// `response` is not a valid result of `projection`.
    pub fn validate_response(
        &self,
        response: &Value,
        projection: &Projection,
    ) -> Result<(), ScimError> {
        let selection = apply::resolve(projection, response, self.registry())?;
        Validator::strict(self.registry()).validate_projected_response(response, &selection)
    }
}
