//! SCIM photo complex attribute.

/// Photo reference.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Photo {
    /// Photo URI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Display value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Photo type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Whether this is primary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}
