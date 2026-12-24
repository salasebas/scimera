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
