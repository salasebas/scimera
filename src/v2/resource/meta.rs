//! SCIM `meta` attribute.

use crate::v2::{ResourceKind, ScimDateTime};

/// Common SCIM metadata attached to resources.
#[derive(Debug, Clone, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    /// Resource type name, such as `User` or `Group`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_type: Option<String>,
    /// Resource creation time.
    #[serde(default, with = "time::serde::rfc3339::option")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<ScimDateTime>,
    /// Last modification time.
    #[serde(default, with = "time::serde::rfc3339::option")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<ScimDateTime>,
    /// Canonical resource location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Resource entity tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl Meta {
    /// Creates metadata for a User resource.
    #[must_use]
    pub fn user() -> Self {
        Self::for_kind(ResourceKind::User)
    }

    /// Creates metadata for a Group resource.
    #[must_use]
    pub fn group() -> Self {
        Self::for_kind(ResourceKind::Group)
    }

    /// Creates metadata for a resource kind.
    #[must_use]
    pub fn for_kind(kind: ResourceKind) -> Self {
        Self {
            resource_type: Some(kind.resource_type().to_owned()),
            ..Self::default()
        }
    }

    /// Sets creation time.
    #[must_use]
    pub fn created(mut self, created: ScimDateTime) -> Self {
        self.created = Some(created);
        self
    }

    /// Sets last modification time.
    #[must_use]
    pub fn last_modified(mut self, last_modified: ScimDateTime) -> Self {
        self.last_modified = Some(last_modified);
        self
    }

    /// Sets canonical location.
    #[must_use]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Sets resource version.
    #[must_use]
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }
}
