//! SCIM mutability characteristic.

/// SCIM mutability metadata.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mutability {
    /// Read-only.
    ReadOnly,
    /// Read-write.
    ReadWrite,
    /// Immutable after creation.
    Immutable,
    /// Write-only.
    WriteOnly,
}
