//! SCIM Bulk operation.

use crate::v2::redaction::Redacted;

/// Bulk operation method.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum BulkMethod {
    /// POST.
    Post,
    /// PUT.
    Put,
    /// PATCH.
    Patch,
    /// DELETE.
    Delete,
}

impl BulkMethod {
    /// Returns the method string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }

    pub(super) fn from_name(name: &str) -> Option<Self> {
        [Self::Post, Self::Put, Self::Patch, Self::Delete]
            .into_iter()
            .find(|method| name.eq_ignore_ascii_case(method.as_str()))
    }
}

impl<'de> serde::Deserialize<'de> for BulkMethod {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_name(&value)
            .ok_or_else(|| serde::de::Error::custom(format!("unsupported bulk method: {value}")))
    }
}

impl serde::Serialize for BulkMethod {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// SCIM Bulk operation.
///
/// `Debug` redacts `data`, which can hold a password.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkOperation {
    /// Operation method.
    pub method: BulkMethod,
    /// Optional bulk id for dependency references.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bulk_id: Option<String>,
    /// Optional ETag version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Operation path.
    pub path: String,
    /// Operation data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl std::fmt::Debug for BulkOperation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            method,
            bulk_id,
            version,
            path,
            data,
        } = self;
        formatter
            .debug_struct("BulkOperation")
            .field("method", method)
            .field("bulk_id", bulk_id)
            .field("version", version)
            .field("path", path)
            .field("data", &data.as_ref().map(|_| Redacted))
            .finish()
    }
}
