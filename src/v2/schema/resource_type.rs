//! SCIM ResourceType document.

use crate::v2::{Meta, ResourceKind};

/// SCIM ResourceType document.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceType {
    /// ResourceType schema URN.
    pub schemas: Vec<String>,
    /// Optional resource type id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Resource type name.
    pub name: String,
    /// Endpoint path.
    pub endpoint: String,
    /// Core schema URN.
    pub schema: String,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Resource metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Extension descriptors.
    #[serde(
        default,
        deserialize_with = "super::null_as_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub schema_extensions: Vec<ResourceTypeExtension>,
}

/// ResourceType extension descriptor.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceTypeExtension {
    /// Extension schema URN.
    pub schema: String,
    /// Whether the extension is required.
    pub required: bool,
}

impl ResourceType {
    /// Serializes this ResourceType document to a JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this ResourceType document to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Standard User resource type.
    #[must_use]
    pub fn user() -> Self {
        Self {
            schemas: vec![crate::v2::RESOURCE_TYPE_SCHEMA.to_owned()],
            id: Some("User".to_owned()),
            name: "User".to_owned(),
            endpoint: "/Users".to_owned(),
            schema: crate::v2::CORE_USER_SCHEMA.to_owned(),
            description: Some("User Account".to_owned()),
            meta: Some(Meta::for_kind(ResourceKind::ResourceType)),
            schema_extensions: vec![ResourceTypeExtension {
                schema: crate::v2::ENTERPRISE_USER_SCHEMA.to_owned(),
                required: false,
            }],
        }
    }

    /// Standard Group resource type.
    #[must_use]
    pub fn group() -> Self {
        Self {
            schemas: vec![crate::v2::RESOURCE_TYPE_SCHEMA.to_owned()],
            id: Some("Group".to_owned()),
            name: "Group".to_owned(),
            endpoint: "/Groups".to_owned(),
            schema: crate::v2::CORE_GROUP_SCHEMA.to_owned(),
            description: Some("Group".to_owned()),
            meta: Some(Meta::for_kind(ResourceKind::ResourceType)),
            schema_extensions: Vec::new(),
        }
    }

    /// Sets resource metadata.
    #[must_use]
    pub fn meta(mut self, meta: Meta) -> Self {
        self.meta = Some(meta);
        self
    }
}
