//! SCIM returned characteristic.

/// SCIM returned metadata.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Returned {
    /// Always returned.
    Always,
    /// Never returned.
    Never,
    /// Returned by default.
    Default,
    /// Returned on request.
    Request,
}
