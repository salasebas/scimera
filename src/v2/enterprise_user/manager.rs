//! EnterpriseUser manager complex attribute.

/// EnterpriseUser manager reference.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manager {
    /// Manager resource id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Reference URI.
    #[serde(rename = "$ref", skip_serializing_if = "Option::is_none")]
    pub ref_: Option<String>,
    /// Display value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}
