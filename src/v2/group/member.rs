//! SCIM Group member complex attribute.

use crate::v2::ScimId;

/// Member reference in a Group resource.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    /// Member resource id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<ScimId>,
    /// Member reference URI.
    #[serde(rename = "$ref", skip_serializing_if = "Option::is_none")]
    pub ref_: Option<String>,
    /// Display value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Member type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
}
