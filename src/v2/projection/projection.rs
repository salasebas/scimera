//! Projection API.

use serde_json::Value;

use crate::v2::{
    error::{ProjectionError, ProjectionSelector},
    projection::{apply, parser},
    Resource, Scim, ScimError,
};

/// Checked `attributes` and `excludedAttributes` selectors.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Projection {
    attributes: Vec<String>,
    excluded_attributes: Vec<String>,
}

impl Projection {
    pub(crate) const fn new(attributes: Vec<String>, excluded_attributes: Vec<String>) -> Self {
        Self {
            attributes,
            excluded_attributes,
        }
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

    /// Rejects a request that uses both selectors.
    ///
    /// Without this check, exclusions win over requested attributes.
    ///
    /// # Errors
    ///
    /// Returns an error when both selectors have values.
    pub fn deny_conflicting_selectors(self) -> Result<Self, ScimError> {
        parser::validate_strict_projection_lists(&self.attributes, &self.excluded_attributes)?;
        Ok(self)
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
    /// Returns an error when a selector has an invalid path or too many paths.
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
}
