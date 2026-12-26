//! PATCH and Bulk operation failure reasons.

use crate::v2::ScimError;

/// Identifies the PATCH operation carried by an [`OperationContext`].
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum PatchOperationKind {
    /// Adds a value to the target resource.
    Add,
    /// Replaces a value in the target resource.
    Replace,
    /// Removes a value from the target resource.
    Remove,
}

/// Identifies the Bulk method carried by an [`OperationContext`].
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum BulkOperationMethod {
    /// Creates a resource.
    Post,
    /// Replaces a resource.
    Put,
    /// Applies a PATCH request to a resource.
    Patch,
    /// Deletes a resource.
    Delete,
}

/// Identifies the operation kind or method without retaining untrusted input.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum OperationKind {
    /// A PATCH operation.
    Patch(PatchOperationKind),
    /// A Bulk request method.
    Bulk(BulkOperationMethod),
    /// The kind or method was absent or could not be recognized.
    Unknown,
}

impl From<PatchOperationKind> for OperationKind {
    fn from(value: PatchOperationKind) -> Self {
        Self::Patch(value)
    }
}

impl From<BulkOperationMethod> for OperationKind {
    fn from(value: BulkOperationMethod) -> Self {
        Self::Bulk(value)
    }
}

impl From<&str> for OperationKind {
    fn from(value: &str) -> Self {
        match value {
            "add" => Self::Patch(PatchOperationKind::Add),
            "replace" => Self::Patch(PatchOperationKind::Replace),
            "remove" => Self::Patch(PatchOperationKind::Remove),
            "POST" | "post" => Self::Bulk(BulkOperationMethod::Post),
            "PUT" | "put" => Self::Bulk(BulkOperationMethod::Put),
            "PATCH" | "patch" => Self::Bulk(BulkOperationMethod::Patch),
            "DELETE" | "delete" => Self::Bulk(BulkOperationMethod::Delete),
            _ => Self::Unknown,
        }
    }
}

impl From<String> for OperationKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

/// Identifies the processing phase in which an operation failed.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum OperationPhase {
    /// The operation's request shape or fields are being validated.
    RequestValidation,
    /// The operation path is being parsed or resolved.
    PathResolution,
    /// A value-path filter is being parsed or evaluated.
    FilterEvaluation,
    /// The operation is being applied to a working resource.
    Apply,
    /// The complete operation result is being validated.
    ResultValidation,
    /// A typed target is being encoded for operation processing.
    TypedEncode,
    /// An operation result is being decoded into a typed target.
    TypedDecode,
    /// Bulk dependencies or execution order are being planned.
    Planning,
    /// Adapter-produced Bulk output is being validated.
    ResponseValidation,
}

/// Identifies an operation within a multi-operation request.
#[derive(Debug, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub struct OperationContext {
    /// Zero-based operation index.
    pub index: usize,
    /// Structured operation kind or method.
    pub operation: OperationKind,
    /// Optional normalized path approved for diagnostics.
    ///
    /// Raw filters, Bulk IDs, resource data, and other request payloads must not
    /// be stored here.
    pub path: Option<String>,
    /// Processing phase in which the operation failed.
    pub phase: OperationPhase,
}

impl OperationContext {
    /// Creates request-validation context for a zero-based operation index.
    ///
    /// String inputs are accepted temporarily for compatibility and are mapped
    /// to a known operation enum without retaining an unknown input value.
    #[must_use]
    pub fn new(index: usize, operation: impl Into<OperationKind>) -> Self {
        Self {
            index,
            operation: operation.into(),
            path: None,
            phase: OperationPhase::RequestValidation,
        }
    }

    /// Records the processing phase for this context.
    #[must_use]
    pub fn with_phase(mut self, phase: OperationPhase) -> Self {
        self.phase = phase;
        self
    }

    /// Records normalized path metadata approved for internal diagnostics.
    #[must_use]
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

/// A PATCH request or apply operation failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PatchError {
    /// The PATCH request document has an invalid protocol shape.
    #[error("invalid PATCH request shape")]
    RequestShape {
        /// The structured request failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A concrete PATCH operation has an invalid request shape or field.
    #[error("PATCH operation validation failed for {context:?}")]
    OperationValidation {
        /// The operation that failed.
        context: OperationContext,
        /// The structured validation failure.
        #[source]
        source: Box<ScimError>,
    },
    /// An operation path is invalid.
    #[error("PATCH path failure for {context:?}")]
    Path {
        /// The operation that failed.
        context: OperationContext,
        /// The structured path failure.
        #[source]
        source: Box<ScimError>,
    },
    /// An operation value-path filter is invalid.
    #[error("PATCH filter failure for {context:?}")]
    Filter {
        /// The operation that failed.
        context: OperationContext,
        /// The structured filter failure.
        #[source]
        source: Box<ScimError>,
    },
    /// An operation violates an attribute mutability rule.
    #[error("PATCH mutability failure for {context:?}")]
    Mutability {
        /// The operation that failed.
        context: OperationContext,
        /// The structured mutability failure.
        #[source]
        source: Box<ScimError>,
    },
    /// No resource value matches the PATCH target.
    #[error("PATCH target is absent for {context:?}")]
    NoTarget {
        /// The operation that failed.
        context: OperationContext,
    },
    /// The request exceeds the configured operation bound.
    #[error("PATCH operation limit exceeded: actual {actual}, maximum {maximum}")]
    LimitExceeded {
        /// Observed operation count.
        actual: usize,
        /// Configured maximum.
        maximum: usize,
    },
    /// Applying a request operation failed.
    #[error("PATCH apply failure for {context:?}")]
    Apply {
        /// The operation that failed.
        context: OperationContext,
        /// The structured operation failure.
        #[source]
        source: Box<ScimError>,
    },
    /// The resource produced by the complete PATCH request is invalid.
    #[error("PATCH result validation failed")]
    ResultValidation {
        /// The structured validation failure.
        #[source]
        source: Box<ScimError>,
    },
    /// Encoding a typed target for PATCH processing failed.
    #[error("PATCH typed-target encode failed")]
    TypedEncode {
        /// The structured output failure.
        #[source]
        source: Box<ScimError>,
    },
    /// Decoding a PATCH result into a typed target failed.
    #[error("PATCH typed-target decode failed")]
    TypedDecode {
        /// The structured output failure.
        #[source]
        source: Box<ScimError>,
    },
    /// The existing PATCH target is malformed server-owned state.
    #[error("PATCH existing-target validation failed")]
    ExistingTarget {
        /// The operation that observed the existing-state fault.
        context: OperationContext,
        /// The structured existing-state failure.
        #[source]
        source: Box<ScimError>,
    },
    /// PATCH processing reached an impossible state.
    #[error("PATCH invariant failed")]
    Invariant {
        /// The operation that reached the impossible state.
        context: OperationContext,
        /// The structured invariant diagnostic.
        #[source]
        source: Box<ScimError>,
    },
    /// Temporary compatibility variant for an invalid operation value.
    #[doc(hidden)]
    #[error("invalid PATCH operation {context:?}")]
    InvalidValue {
        /// The operation that failed.
        context: OperationContext,
    },
    /// Temporary compatibility wrapper for a request-operation failure.
    #[doc(hidden)]
    #[error("PATCH operation {context:?} failed")]
    Operation {
        /// The operation that failed.
        context: OperationContext,
        /// The typed nested failure.
        #[source]
        source: Box<ScimError>,
    },
    /// Temporary compatibility wrapper for malformed existing state.
    #[doc(hidden)]
    #[error("PATCH existing-resource failure for {context:?}")]
    ExistingResource {
        /// The operation that observed the fault.
        context: OperationContext,
        /// The nested diagnostic failure.
        #[source]
        source: Box<ScimError>,
    },
}

/// A Bulk request, planner, or response operation failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BulkError {
    /// The Bulk request document is syntactically invalid.
    #[error("invalid Bulk request syntax")]
    Syntax {
        /// The structured syntax failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A Bulk operation is invalid.
    #[error("Bulk operation validation failed for {context:?}")]
    OperationValidation {
        /// The operation that failed.
        context: OperationContext,
        /// The structured validation failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A Bulk operation path violates its method-specific rule.
    #[error("Bulk path rule failed for {context:?}")]
    PathRule {
        /// The operation that failed.
        context: OperationContext,
        /// The structured path failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A Bulk operation data field violates its method-specific rule.
    #[error("Bulk data rule failed for {context:?}")]
    DataRule {
        /// The operation that failed.
        context: OperationContext,
        /// The structured request failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A Bulk operation version field violates its method-specific rule.
    #[error("Bulk version rule failed for {context:?}")]
    VersionRule {
        /// The operation that failed.
        context: OperationContext,
        /// The structured request failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A Bulk operation bulkId field violates its method-specific rule.
    #[error("Bulk ID rule failed for {context:?}")]
    BulkIdRule {
        /// The operation that failed.
        context: OperationContext,
        /// The structured request failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A Bulk ID duplicates an earlier operation's ID.
    #[error("Bulk operation {context:?} duplicates the ID from operation {first_index}")]
    DuplicateBulkId {
        /// Zero-based index of the first operation carrying the ID.
        first_index: usize,
        /// The later operation carrying the duplicate ID.
        context: OperationContext,
    },
    /// A Bulk operation references an unknown Bulk ID.
    #[error("Bulk operation references an unknown ID at {context:?}")]
    UnknownBulkId {
        /// The operation containing the unresolved reference.
        context: OperationContext,
    },
    /// The adapter could not resolve a declared reference.
    #[error("unresolved Bulk reference at operation {index}")]
    UnresolvedReference {
        /// Zero-based request index of the referring operation.
        index: usize,
    },
    /// The adapter could not resolve a circular dependency.
    #[error("Bulk dependency cycle involves operation indices {indices:?}")]
    DependencyCycle {
        /// Zero-based operation indices participating in the cycle.
        indices: Vec<usize>,
    },
    /// The operation count exceeds the configured bound.
    #[error("Bulk operation limit exceeded: actual {actual}, maximum {maximum}")]
    OperationLimit {
        /// Observed operation count.
        actual: usize,
        /// Configured maximum.
        maximum: usize,
    },
    /// The payload size exceeds the configured bound.
    #[error("Bulk payload limit exceeded: actual {actual}, maximum {maximum}")]
    PayloadLimit {
        /// Observed payload size in bytes.
        actual: usize,
        /// Configured maximum in bytes.
        maximum: usize,
    },
    /// Adapter-produced response validation failed.
    #[error("Bulk response validation failed for {context:?}")]
    ResponseValidation {
        /// The response operation that failed.
        context: OperationContext,
        /// The nested diagnostic failure.
        #[source]
        source: Box<ScimError>,
    },
    /// Bulk planning or execution reached an impossible state.
    #[error("Bulk invariant failed")]
    Invariant {
        /// The structured invariant diagnostic.
        #[source]
        source: Box<ScimError>,
    },
    /// Temporary compatibility variant for an invalid operation value.
    #[doc(hidden)]
    #[error("invalid Bulk operation {context:?}")]
    InvalidValue {
        /// The operation that failed.
        context: OperationContext,
    },
    /// Temporary compatibility wrapper for a request-operation failure.
    #[doc(hidden)]
    #[error("Bulk operation {context:?} failed")]
    Operation {
        /// The operation that failed.
        context: OperationContext,
        /// The typed nested failure.
        #[source]
        source: Box<ScimError>,
    },
}
