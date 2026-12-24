//! SCIM Group resource.

use indexmap::IndexMap;

use crate::v2::{
    constants::CORE_GROUP_SCHEMA, group::GroupBuilder, group::Member, redaction::RedactedMap,
    ExternalId, Meta, ScimError, ScimId,
};

/// SCIM 2.0 Group resource.
///
/// `Debug` redacts every value in `extensions`.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// Schema URNs active on this resource.
    pub schemas: Vec<String>,
    /// Server-assigned identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ScimId>,
    /// Client-assigned external id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<ExternalId>,
    /// Group display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Members.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Member>,
    /// Resource metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Extension containers and unknown top-level fields.
    #[serde(flatten, default, skip_serializing_if = "IndexMap::is_empty")]
    pub extensions: IndexMap<String, serde_json::Value>,
}

impl std::fmt::Debug for Group {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            schemas,
            id,
            external_id,
            display_name,
            members,
            meta,
            extensions,
        } = self;
        formatter
            .debug_struct("Group")
            .field("schemas", schemas)
            .field("id", id)
            .field("external_id", external_id)
            .field("display_name", display_name)
            .field("members", members)
            .field("meta", meta)
            .field("extensions", &RedactedMap(extensions))
            .finish()
    }
}

impl Default for Group {
    fn default() -> Self {
        Self {
            schemas: vec![CORE_GROUP_SCHEMA.to_owned()],
            id: None,
            external_id: None,
            display_name: None,
            members: Vec::new(),
            meta: None,
            extensions: IndexMap::new(),
        }
    }
}

impl Group {
    /// Starts a Group builder.
    #[must_use]
    pub fn builder() -> GroupBuilder {
        GroupBuilder::default()
    }

    /// Parses a Group from a JSON string without running schema validation.
    pub fn from_json_str(input: &str) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a Group from JSON bytes without running schema validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a Group from a JSON value without running schema validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }

    /// Serializes this Group to a JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this Group to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Returns the group id.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_ref().map(ScimId::as_str)
    }

    /// Returns the externalId attribute.
    #[must_use]
    pub fn external_id(&self) -> Option<&str> {
        self.external_id.as_ref().map(ExternalId::as_str)
    }

    /// Returns the displayName attribute.
    #[must_use]
    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    /// Adds an extension container to this resource.
    pub fn set_extension(
        &mut self,
        urn: impl Into<String>,
        value: serde_json::Value,
    ) -> Result<(), ScimError> {
        let urn = urn.into();
        if !self.schemas.iter().any(|schema| schema == &urn) {
            self.schemas.push(urn.clone());
        }
        self.extensions.insert(urn, value);
        Ok(())
    }

    /// Returns an extension container by schema URN.
    #[must_use]
    pub fn extension(&self, urn: &str) -> Option<&serde_json::Value> {
        self.extensions.get(urn)
    }

    /// Removes an extension container by schema URN.
    pub fn remove_extension(&mut self, urn: &str) -> Option<serde_json::Value> {
        self.schemas.retain(|schema| schema != urn);
        self.extensions.shift_remove(urn)
    }
}
