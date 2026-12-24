//! Projection API.

use crate::v2::{error::ProjectionError, ScimError, ScimLimits};

/// Parsed SCIM projection request.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Projection {
    attributes: Vec<String>,
    excluded_attributes: Vec<String>,
}

impl Projection {
    /// Parses projection query values with default protocol limits.
    pub fn from_query(
        attributes: Option<&str>,
        excluded_attributes: Option<&str>,
    ) -> Result<Self, ScimError> {
        Self::from_query_with_limits(
            attributes,
            excluded_attributes,
            crate::v2::ScimLimits::default(),
        )
    }

    /// Parses projection query values with explicit protocol limits.
    pub fn from_query_with_limits(
        attributes: Option<&str>,
        excluded_attributes: Option<&str>,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        crate::v2::projection::parser::parse_projection(attributes, excluded_attributes, limits)
    }

    /// Parses projection query values with default limits and rejects ambiguous SCIM requests.
    ///
    /// RFC 7644 defines `attributes` and `excludedAttributes` as separate
    /// projection controls. This strict constructor fails closed when both
    /// lists contain values. Use [`Projection::from_query`] when compatibility
    /// behavior with explicit exclusion precedence is desired.
    pub fn from_query_strict(
        attributes: Option<&str>,
        excluded_attributes: Option<&str>,
    ) -> Result<Self, ScimError> {
        Self::from_query_strict_with_limits(
            attributes,
            excluded_attributes,
            crate::v2::ScimLimits::default(),
        )
    }

    /// Parses projection query values with explicit limits and rejects ambiguous SCIM requests.
    pub fn from_query_strict_with_limits(
        attributes: Option<&str>,
        excluded_attributes: Option<&str>,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        let projection = Self::from_query_with_limits(attributes, excluded_attributes, limits)?;
        crate::v2::projection::parser::validate_strict_projection_lists(
            &projection.attributes,
            &projection.excluded_attributes,
        )?;
        Ok(projection)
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

    /// Applies projection to JSON.
    pub fn apply_json(&self, value: &serde_json::Value) -> Result<serde_json::Value, ScimError> {
        crate::v2::projection::apply::apply_json(self, value)
    }

    /// Applies projection to JSON with a schema registry.
    ///
    /// The result omits `writeOnly` and `returned: never` attributes that the
    /// registry resolves, in any letter case, even when `returned` is `always`.
    pub fn apply_json_with_registry(
        &self,
        value: &serde_json::Value,
        registry: &crate::v2::SchemaRegistry,
    ) -> Result<serde_json::Value, ScimError> {
        crate::v2::projection::apply::apply_json_with_registry(self, value, registry)
    }

    /// Applies projection to a User and returns JSON using the standard SCIM registry.
    ///
    /// Use [`Projection::apply_to_user_with_registry`] when projecting custom
    /// extension schemas so `returned` metadata can be enforced.
    pub fn apply_to_user(&self, user: &crate::v2::User) -> Result<serde_json::Value, ScimError> {
        let registry = crate::v2::SchemaRegistry::scim_v2();
        self.apply_to_user_with_registry(user, &registry)
    }

    /// Applies projection to a User with a schema registry.
    pub fn apply_to_user_with_registry(
        &self,
        user: &crate::v2::User,
        registry: &crate::v2::SchemaRegistry,
    ) -> Result<serde_json::Value, ScimError> {
        let value = serde_json::to_value(user).map_err(|source| {
            ScimError::from(ProjectionError::Output {
                source: source.into(),
            })
        })?;
        self.apply_json_with_registry(&value, registry)
    }

    /// Applies projection to a Group and returns JSON using the standard SCIM registry.
    ///
    /// Use [`Projection::apply_to_group_with_registry`] when projecting custom
    /// extension schemas so `returned` metadata can be enforced.
    pub fn apply_to_group(&self, group: &crate::v2::Group) -> Result<serde_json::Value, ScimError> {
        let registry = crate::v2::SchemaRegistry::scim_v2();
        self.apply_to_group_with_registry(group, &registry)
    }

    /// Applies projection to a Group with a schema registry.
    pub fn apply_to_group_with_registry(
        &self,
        group: &crate::v2::Group,
        registry: &crate::v2::SchemaRegistry,
    ) -> Result<serde_json::Value, ScimError> {
        let value = serde_json::to_value(group).map_err(|source| {
            ScimError::from(ProjectionError::Output {
                source: source.into(),
            })
        })?;
        self.apply_json_with_registry(&value, registry)
    }

    pub(crate) fn new(attributes: Vec<String>, excluded_attributes: Vec<String>) -> Self {
        Self {
            attributes,
            excluded_attributes,
        }
    }
}
