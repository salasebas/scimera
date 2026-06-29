//! SCIM uniqueness characteristic.

/// SCIM uniqueness metadata.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Uniqueness {
    /// No uniqueness constraint.
    None,
    /// Unique within the server.
    Server,
    /// Globally unique.
    Global,
}
