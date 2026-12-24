//! SCIM PATCH operation types.

use crate::v2::redaction::Redacted;

/// PATCH operation kind.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum PatchOp {
    /// Add operation.
    Add,
    /// Replace operation.
    Replace,
    /// Remove operation.
    Remove,
}

impl From<PatchOp> for crate::v2::error::PatchOperationKind {
    fn from(value: PatchOp) -> Self {
        match value {
            PatchOp::Add => Self::Add,
            PatchOp::Replace => Self::Replace,
            PatchOp::Remove => Self::Remove,
        }
    }
}

impl PatchOp {
    /// Returns the wire string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Replace => "replace",
            Self::Remove => "remove",
        }
    }
}

impl std::fmt::Display for PatchOp {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for PatchOp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        match value.to_ascii_lowercase().as_str() {
            "add" => Ok(Self::Add),
            "replace" => Ok(Self::Replace),
            "remove" => Ok(Self::Remove),
            _ => Err(serde::de::Error::custom(format!(
                "unsupported PATCH operation: {value}"
            ))),
        }
    }
}

impl serde::Serialize for PatchOp {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// SCIM PATCH operation.
///
/// `Debug` redacts `value`, which can hold a password.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PatchOperation {
    /// Operation kind.
    pub op: PatchOp,
    /// Optional path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<crate::v2::PatchPath>,
    /// Optional value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
}

impl std::fmt::Debug for PatchOperation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { op, path, value } = self;
        formatter
            .debug_struct("PatchOperation")
            .field("op", op)
            .field("path", path)
            .field("value", &value.as_ref().map(|_| Redacted))
            .finish()
    }
}
