//! Feature-gated conformance corpus case types.

/// Supported conformance corpus case kinds.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConformanceCaseKind {
    /// Filter parser cases.
    FilterParse,
    /// Filter evaluation cases.
    FilterEvaluate,
    /// PATCH application cases.
    PatchApply,
    /// PATCH path parser cases.
    PatchPathParse,
    /// Strict projection validation cases.
    ProjectionStrict,
    /// Schema validation cases.
    SchemaValidate,
    /// Bulk request planning cases.
    BulkPlan,
    /// Bulk response planning cases.
    BulkResponse,
    /// Vendor compatibility normalization cases.
    VendorNormalize,
    /// Tolerant query ingestion cases.
    TolerantQuery,
}

/// Machine-readable conformance corpus case.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ConformanceCase {
    /// Human-readable case name.
    pub name: String,
    /// Finite case operation kind.
    pub kind: ConformanceCaseKind,
    /// Marks known future conformance targets that the runner should report and skip.
    #[serde(default)]
    pub pending: bool,
    /// Case-specific input payload.
    pub input: serde_json::Value,
    /// Case-specific expectation payload.
    pub expect: serde_json::Value,
}
