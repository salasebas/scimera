//! Shared resource helpers.

use crate::v2::{
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA,
    SERVICE_PROVIDER_CONFIG_SCHEMA,
};

/// SCIM date-time type.
pub type ScimDateTime = time::OffsetDateTime;

/// Built-in SCIM resource kinds defined by RFC 7643 and RFC 7644.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceKind {
    /// SCIM User resources.
    User,
    /// SCIM Group resources.
    Group,
    /// SCIM ServiceProviderConfig resource.
    ServiceProviderConfig,
    /// SCIM ResourceType resources.
    ResourceType,
    /// SCIM Schema resources.
    Schema,
}

impl ResourceKind {
    /// Returns the core schema URN for this resource kind.
    #[must_use]
    pub const fn schema_urn(self) -> &'static str {
        match self {
            Self::User => CORE_USER_SCHEMA,
            Self::Group => CORE_GROUP_SCHEMA,
            Self::ServiceProviderConfig => SERVICE_PROVIDER_CONFIG_SCHEMA,
            Self::ResourceType => RESOURCE_TYPE_SCHEMA,
            Self::Schema => SCHEMA_SCHEMA,
        }
    }

    /// Returns the standard collection endpoint for this resource kind.
    #[must_use]
    pub const fn endpoint(self) -> &'static str {
        match self {
            Self::User => "/Users",
            Self::Group => "/Groups",
            Self::ServiceProviderConfig => "/ServiceProviderConfig",
            Self::ResourceType => "/ResourceTypes",
            Self::Schema => "/Schemas",
        }
    }

    /// Returns the standard SCIM resource type name.
    #[must_use]
    pub const fn resource_type(self) -> &'static str {
        match self {
            Self::User => "User",
            Self::Group => "Group",
            Self::ServiceProviderConfig => "ServiceProviderConfig",
            Self::ResourceType => "ResourceType",
            Self::Schema => "Schema",
        }
    }
}

/// Name of a SCIM ResourceType.
#[derive(
    Debug, Clone, Eq, PartialEq, Hash, Ord, PartialOrd, serde::Deserialize, serde::Serialize,
)]
#[serde(transparent)]
pub struct ResourceTypeName(String);

impl ResourceTypeName {
    /// Creates a resource type name.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Returns the inner string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for ResourceTypeName {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for ResourceTypeName {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl std::fmt::Display for ResourceTypeName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}
