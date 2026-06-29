//! SCIM phone number complex attribute.

/// Phone number value.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneNumber {
    /// Phone number value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Display value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Phone number type.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<String>,
    /// Whether this is primary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}
