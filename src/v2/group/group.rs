//! SCIM Group resource.

use indexmap::IndexMap;

use crate::v2::{constants::CORE_GROUP_SCHEMA, group::GroupBuilder, group::Member, Meta};

/// SCIM 2.0 Group resource.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// Schema URNs active on this resource.
    pub schemas: Vec<String>,
    /// Server-assigned identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Client-assigned external id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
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

    /// Returns the group id.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns the displayName attribute.
    #[must_use]
    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }
}
