//! Parser and request-query failure reasons.

use super::RedactedJsonError;

/// The request boundary that owns an attribute path.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum PathBoundary {
    /// A path parsed through the standalone [`crate::v2::ScimPath`] API.
    Standalone,
    /// A path embedded in a SCIM filter.
    Filter,
    /// A path embedded in an `attributes` projection selector.
    Attributes,
    /// A path embedded in an `excludedAttributes` projection selector.
    ExcludedAttributes,
    /// A path supplied as `sortBy`.
    Sort,
}

/// A stable JSON value category used in semantic errors.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum JsonValueKind {
    /// JSON null.
    Null,
    /// JSON boolean.
    Boolean,
    /// JSON number.
    Number,
    /// JSON string.
    String,
    /// JSON array.
    Array,
    /// JSON object.
    Object,
}

impl JsonValueKind {
    /// Classifies a JSON value without retaining or displaying its contents.
    #[must_use]
    pub const fn of(value: &serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => Self::Null,
            serde_json::Value::Bool(_) => Self::Boolean,
            serde_json::Value::Number(_) => Self::Number,
            serde_json::Value::String(_) => Self::String,
            serde_json::Value::Array(_) => Self::Array,
            serde_json::Value::Object(_) => Self::Object,
        }
    }
}

/// Projection request field that owns a path.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProjectionSelector {
    /// The `attributes` field.
    Attributes,
    /// The `excludedAttributes` field.
    ExcludedAttributes,
}

impl ProjectionSelector {
    /// Returns the SCIM wire field name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Attributes => "attributes",
            Self::ExcludedAttributes => "excludedAttributes",
        }
    }
}

/// A SCIM filter cannot be parsed or evaluated as a request.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FilterError {
    /// The filter grammar is malformed.
    #[error("malformed filter at byte {position}: {diagnostic}")]
    Malformed {
        /// Byte offset nearest to the failure.
        position: usize,
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// The lexer rejected a token without retaining its value.
    #[error("invalid filter token at byte {position}: {token_kind}")]
    Lexical {
        /// Byte offset nearest to the failure.
        position: usize,
        /// Stable token category, never the rejected token text.
        token_kind: &'static str,
        /// Redacted JSON lexer failure, when applicable.
        #[source]
        source: Option<RedactedJsonError>,
    },
    /// The grammar expected a stable token category.
    #[error("filter grammar error at token {position}: expected {expected}")]
    Grammar {
        /// Token index nearest to the failure.
        position: usize,
        /// Stable grammar expectation without rejected input.
        expected: &'static str,
    },
    /// A configured parser bound was exceeded.
    #[error("filter limit exceeded: actual {actual}, maximum {maximum}")]
    LimitExceeded {
        /// Observed size or depth.
        actual: usize,
        /// Configured maximum.
        maximum: usize,
    },
    /// The input exceeded the configured byte-length bound.
    #[error("filter length exceeded: actual {actual}, maximum {maximum}")]
    LengthLimit {
        /// Observed byte length.
        actual: usize,
        /// Configured maximum byte length.
        maximum: usize,
    },
    /// The filter exceeded the configured nesting-depth bound.
    #[error("filter depth exceeded: actual {actual}, maximum {maximum}")]
    DepthLimit {
        /// Depth at which parsing stopped.
        actual: usize,
        /// Configured maximum depth.
        maximum: usize,
    },
    /// A path nested in a filter is invalid.
    #[error("invalid filter path")]
    Path {
        /// The structured path failure.
        #[source]
        source: PathError,
    },
    /// A comparison operator is unsupported.
    #[error("unsupported filter operator at token {position}")]
    UnsupportedOperator {
        /// Token index of the unsupported operator.
        position: usize,
    },
    /// A schema-aware evaluation cannot resolve an approved path.
    #[error("unknown filter attribute {path}")]
    UnknownAttribute {
        /// Parsed attribute path; no rejected literal is retained.
        path: String,
    },
    /// A filter literal is incompatible with schema metadata.
    #[error("filter literal type mismatch for {path}: expected {expected}, got {actual:?}")]
    LiteralTypeMismatch {
        /// Parsed attribute path.
        path: String,
        /// Stable expected schema type.
        expected: &'static str,
        /// Actual JSON category, never the rejected literal.
        actual: JsonValueKind,
    },
    /// A filter operator or value-path requires a different schema type.
    #[error("filter attribute type mismatch for {path}: expected {expected}, got {actual}")]
    AttributeTypeMismatch {
        /// Parsed attribute path.
        path: String,
        /// Stable expected schema type or capability.
        expected: &'static str,
        /// Stable actual schema type.
        actual: &'static str,
    },
    /// A filter-owned date-time literal is malformed.
    #[error("invalid filter dateTime for {path}: {source}")]
    DateTime {
        /// Parsed attribute path.
        path: String,
        /// Concrete date-time parser source.
        #[source]
        source: time::error::Parse,
    },
    /// A server-owned resource date-time value is malformed.
    #[error("invalid resource dateTime for {path}: {source}")]
    ResourceDateTime {
        /// Parsed attribute path.
        path: String,
        /// Concrete date-time parser source.
        #[source]
        source: time::error::Parse,
    },
    /// Filter evaluation encountered malformed server-owned resource state.
    #[error("filter resource evaluation fault: {diagnostic}")]
    ResourceFault {
        /// Diagnostic text intended for logs, never protocol responses.
        diagnostic: String,
    },
    /// A typed resource could not be serialized for evaluation.
    #[error("filter resource serialization failed: {source}")]
    Output {
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
}

/// A standalone SCIM attribute or PATCH path is invalid.
#[derive(Debug, Clone, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PathError {
    /// The path is empty.
    #[error("path is empty")]
    Empty,
    /// The path grammar is malformed.
    #[error("malformed path: {diagnostic}")]
    Malformed {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// A component is empty or violates the SCIM attribute-name grammar.
    #[error("malformed path component {index} at {boundary:?} boundary")]
    MalformedComponent {
        /// Request boundary that owns the path.
        boundary: PathBoundary,
        /// Zero-based component index.
        index: usize,
    },
    /// The path contains more nested components than supported.
    #[error(
        "unsupported path nesting at {boundary:?} boundary: actual {actual}, maximum {maximum}"
    )]
    UnsupportedNesting {
        /// Request boundary that owns the path.
        boundary: PathBoundary,
        /// Observed component count.
        actual: usize,
        /// Maximum supported component count.
        maximum: usize,
    },
    /// A schema prefix does not include an attribute component.
    #[error("schema prefix is missing an attribute at {boundary:?} boundary")]
    SchemaPrefix {
        /// Request boundary that owns the path.
        boundary: PathBoundary,
    },
    /// A value-path sub-attribute uses an unsupported form.
    #[error("unsupported value-path sub-attribute at {boundary:?} boundary")]
    UnsupportedSubAttribute {
        /// Request boundary that owns the path.
        boundary: PathBoundary,
    },
}

/// A projection selector is invalid or exceeds a configured bound.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ProjectionError {
    /// A selector value is invalid.
    #[error("invalid projection selector {selector}")]
    InvalidSelector {
        /// The request field that owns the selector.
        selector: String,
    },
    /// A selector contains an invalid attribute path.
    #[error("invalid projection path at {} item {index}", selector.as_str())]
    Path {
        /// Request field that owns the path.
        selector: ProjectionSelector,
        /// Zero-based list item index.
        index: usize,
        /// Structured path failure.
        #[source]
        source: PathError,
    },
    /// Both mutually-exclusive projection selectors contain values.
    #[error("conflicting projection selectors")]
    ConflictingSelectors,
    /// The projection contains too many paths.
    #[error("projection path limit exceeded: actual {actual}, maximum {maximum}")]
    LimitExceeded {
        /// Observed path count.
        actual: usize,
        /// Configured maximum.
        maximum: usize,
    },
    /// Projection could not resolve a parsed attribute path.
    #[error("unknown projection attribute {path}")]
    UnknownAttribute {
        /// Parsed path.
        path: String,
    },
    /// Projection target or parent is not an object.
    #[error("projection target has invalid JSON kind {actual:?}")]
    InvalidResourceType {
        /// Actual resource category.
        actual: JsonValueKind,
    },
    /// Projection failed because server-owned resource state is malformed.
    #[error("projection resource fault: {diagnostic}")]
    ResourceFault {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// Registry-aware projection lacks required server metadata.
    #[error("projection registry fault: {diagnostic}")]
    RegistryFault {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// A typed resource could not be serialized for projection.
    #[error("projection resource serialization failed: {source}")]
    Output {
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
}

/// A search, pagination, cursor, or sorting request is invalid.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SearchError {
    /// A request field has an invalid value.
    #[error("invalid search field {field}")]
    InvalidValue {
        /// The field that failed validation.
        field: String,
    },
    /// A request field could not be parsed into its documented type.
    #[error("invalid search field {field}; expected {expected}, got {actual:?}")]
    FieldParse {
        /// Stable wire field name.
        field: &'static str,
        /// Stable expected type description.
        expected: &'static str,
        /// Actual JSON category when parsing a body; omitted for query strings.
        actual: Option<JsonValueKind>,
    },
    /// A one-based start index is invalid or cannot fit the platform size.
    #[error("invalid search startIndex")]
    InvalidStartIndex,
    /// A cursor is malformed.
    #[error("invalid search cursor")]
    InvalidCursor,
    /// A cursor is no longer valid.
    #[error("expired search cursor")]
    ExpiredCursor,
    /// A requested result count is invalid.
    #[error("invalid search count {actual}; maximum {maximum}")]
    InvalidCount {
        /// The rejected count after safe integer conversion.
        actual: usize,
        /// Configured maximum.
        maximum: usize,
    },
    /// A sort path is invalid.
    #[error("invalid sort path")]
    SortPath {
        /// Structured path reason.
        #[source]
        source: PathError,
    },
    /// A parsed sort path is not present in the active schemas.
    #[error("unknown sort attribute {path}")]
    UnknownSortAttribute {
        /// Parsed sort path.
        path: String,
    },
    /// A resource value is incompatible with the schema's sortable type.
    #[error("invalid sort value kind for {path}: expected {expected}, got {actual:?}")]
    SortValueType {
        /// Parsed and registry-approved sort path.
        path: String,
        /// Stable expected schema type.
        expected: &'static str,
        /// Actual resource JSON category.
        actual: JsonValueKind,
    },
    /// A server-owned date-time sort value is malformed.
    #[error("invalid resource dateTime for sort path {path}: {source}")]
    ResourceDateTime {
        /// Parsed sort path.
        path: String,
        /// Concrete date-time parser source.
        #[source]
        source: time::error::Parse,
    },
    /// Registry-aware sorting lacks required server resource schemas.
    #[error("search resource is missing schemas")]
    MissingResourceSchemas,
    /// Sorting encountered malformed server-owned resource or registry state.
    #[error("search resource fault: {diagnostic}")]
    ResourceFault {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
    /// Search output violates an internal invariant.
    #[error("search output invariant failed: {diagnostic}")]
    OutputInvariant {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
}
