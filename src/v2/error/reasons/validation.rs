//! Schema, resource, mutability, and sensitive-output reasons.

use crate::v2::{schema::ResourceOperation, ScimError};

use super::{JsonValueKind, RedactedJsonError};

/// A SCIM schema or request value failed validation.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SchemaError {
    /// The resource's `schemas` value is invalid.
    #[error(transparent)]
    SchemaSet(#[from] SchemaSetError),
    /// An extension declaration or container is invalid.
    #[error(transparent)]
    Extension(#[from] ExtensionError),
    /// A schema-owned attribute is invalid.
    #[error(transparent)]
    Attribute(#[from] AttributeError),
    /// A schema-owned request field is invalid.
    #[error("invalid schema value at {path}")]
    InvalidValue {
        /// Public attribute or schema path.
        path: String,
    },
    /// A resource has the wrong JSON shape for schema validation.
    #[error("invalid resource shape: expected {expected:?}, got {actual:?}")]
    ResourceShape {
        /// Required JSON value category.
        expected: JsonValueKind,
        /// Observed JSON value category.
        actual: JsonValueKind,
    },
    /// A schema or resource-type definition is incomplete.
    #[error("invalid schema definition field {path}")]
    Definition {
        /// Stable field path.
        path: String,
    },
    /// An operation violates an attribute mutability rule.
    #[error(transparent)]
    Mutability(#[from] MutabilityError),
    /// Output would disclose an attribute forbidden by policy.
    #[error(transparent)]
    Sensitive(#[from] SensitiveError),
    /// A typed resource could not be serialized for validation.
    #[error("failed to serialize {target}: {source}")]
    Serialization {
        /// Stable resource target name.
        target: String,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
    /// Server-owned schema or registry state is inconsistent, or it declares an
    /// attribute that the requested Rust type cannot hold.
    #[error("schema registry fault for {subject}")]
    RegistryFault {
        /// Stable schema or resource-type identifier, or attribute path.
        subject: String,
    },
    /// A server-generated resource failed ordinary schema validation.
    #[error("server resource failed {operation:?} validation")]
    ServerResource {
        /// Output-like operation whose resource failed validation.
        operation: ResourceOperation,
        /// Typed underlying validation failure.
        #[source]
        source: Box<ScimError>,
    },
    /// The validator reached an impossible internal state.
    #[error("schema validator invariant failed: {diagnostic}")]
    Invariant {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
}

/// A resource's `schemas` set is invalid.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SchemaSetError {
    /// The required `schemas` member is absent or empty.
    #[error("resource schemas are missing")]
    Missing,
    /// A `schemas` member is not an array.
    #[error("schemas must be an array, got {actual:?}")]
    WrongType {
        /// Observed JSON value category.
        actual: JsonValueKind,
    },
    /// A schema entry is not a string.
    #[error("schemas entry at index {index} must be a string, got {actual:?}")]
    EntryType {
        /// Zero-based entry position.
        index: usize,
        /// Observed JSON value category.
        actual: JsonValueKind,
    },
    /// A schema identifier is unknown to the registry.
    #[error("unknown schema {schema}")]
    Unknown {
        /// Unknown schema identifier.
        schema: String,
    },
    /// A schema identifier appears more than once.
    #[error("duplicate schema {schema}")]
    Duplicate {
        /// Duplicated schema identifier.
        schema: String,
    },
    /// No top-level resource schema is declared.
    #[error("top-level resource schema is missing")]
    MissingTopLevel,
    /// More than one top-level resource schema is declared.
    #[error("multiple top-level resource schemas are declared: {schemas:?}")]
    AmbiguousTopLevel {
        /// Conflicting schema identifiers.
        schemas: Vec<String>,
    },
    /// A typed resource omits its required core schema.
    #[error("resource schemas must contain {expected}")]
    MissingRequired {
        /// Required core or message schema identifier.
        expected: String,
    },
    /// A message schema set is not exactly the required singleton.
    #[error("{message} must contain exactly schema {expected}")]
    MessageMismatch {
        /// Stable message type name.
        message: String,
        /// Required message schema identifier.
        expected: String,
    },
}

/// A SCIM extension declaration or container is invalid.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ExtensionError {
    /// An extension schema is unknown.
    #[error("unknown extension schema {schema}")]
    Unknown {
        /// Unknown extension schema identifier.
        schema: String,
    },
    /// Extension data exists without declaring its schema.
    #[error("extension data is undeclared for {schema}")]
    UndeclaredData {
        /// Extension schema identifier.
        schema: String,
    },
    /// A declared or required extension object is absent.
    #[error("extension object is missing for {schema}")]
    MissingObject {
        /// Extension schema identifier.
        schema: String,
    },
    /// A top-level resource schema was incorrectly nested as an extension.
    #[error("top-level schema {schema} cannot be an extension object")]
    TopLevelObject {
        /// Top-level schema identifier.
        schema: String,
    },
    /// An extension cannot be applied to the selected resource type.
    #[error("extension {extension_schema} does not apply to {resource_schema}")]
    WrongApplicability {
        /// Selected top-level resource schema.
        resource_schema: String,
        /// Rejected extension schema.
        extension_schema: String,
    },
    /// A required extension schema is not declared.
    #[error("resource {resource_schema} requires extension {extension_schema}")]
    MissingRequiredSchema {
        /// Selected top-level resource schema.
        resource_schema: String,
        /// Required extension schema.
        extension_schema: String,
    },
    /// A standard extension must use its typed container.
    #[error("extension {schema} must use typed field {path}")]
    TypedContainerRequired {
        /// Extension schema identifier.
        schema: String,
        /// Stable typed field path.
        path: String,
    },
    /// An extension requires a specific core schema.
    #[error("extension {extension_schema} requires core schema {core_schema}")]
    MissingCoreSchema {
        /// Extension schema identifier.
        extension_schema: String,
        /// Required core schema identifier.
        core_schema: String,
    },
    /// Typed extension data could not be decoded.
    #[error("failed to decode extension {schema}: {source}")]
    Decode {
        /// Extension schema identifier.
        schema: String,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
}

/// A schema-owned attribute value is invalid.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AttributeError {
    /// A required attribute is absent or null.
    #[error("required attribute {path} is missing")]
    MissingRequired {
        /// Public attribute path.
        path: String,
    },
    /// An attribute is unknown for the selected schemas.
    #[error("unknown attribute {path}")]
    Unknown {
        /// Public attribute path.
        path: String,
    },
    /// An attribute has the wrong JSON value category.
    #[error("attribute {path} expected {expected:?}, got {actual:?}")]
    Type {
        /// Public attribute path.
        path: String,
        /// Required JSON value category.
        expected: JsonValueKind,
        /// Observed JSON value category.
        actual: JsonValueKind,
    },
    /// An attribute has the wrong single/multi-valued cardinality.
    #[error("attribute {path} has invalid cardinality")]
    Cardinality {
        /// Public attribute path.
        path: String,
        /// Whether the schema declares a multi-valued attribute.
        multi_valued: bool,
        /// Observed JSON value category.
        actual: JsonValueKind,
    },
    /// A number is not an integer.
    #[error("attribute {path} must be an integer")]
    Integer {
        /// Public attribute path.
        path: String,
    },
    /// A value is not one of the attribute's canonical values.
    #[error("attribute {path} has a non-canonical value")]
    CanonicalValue {
        /// Public attribute path; the rejected value is intentionally omitted.
        path: String,
    },
    /// A multi-valued attribute contains too many primary values.
    #[error("attribute {path} has {actual} primary values; maximum is {maximum}")]
    PrimaryCardinality {
        /// Public attribute path.
        path: String,
        /// Maximum allowed primary count.
        maximum: usize,
        /// Observed primary count.
        actual: usize,
    },
    /// A date-time attribute failed RFC 3339 parsing.
    #[error("attribute {path} is not a valid date-time: {source}")]
    DateTime {
        /// Public attribute path.
        path: String,
        /// Concrete time parser source.
        #[source]
        source: time::error::Parse,
    },
    /// A binary attribute is not valid base64/base64url.
    #[error("attribute {path} is not valid base64")]
    Base64 {
        /// Public attribute path; the rejected value is intentionally omitted.
        path: String,
    },
    /// An ETag attribute failed parsing.
    #[error("attribute {path} is not a valid ETag")]
    ETag {
        /// Public attribute path; the rejected value is intentionally omitted.
        path: String,
        /// Typed ETag parser failure.
        #[source]
        source: Box<ScimError>,
    },
    /// A domain-specific attribute policy rejected a value.
    #[error("attribute {path} violates {rule}")]
    Policy {
        /// Public attribute path.
        path: String,
        /// Stable policy name without the rejected value.
        rule: String,
    },
}

/// Attribute mutability rule represented in an operation failure.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum MutabilityRule {
    /// The attribute is read-only.
    ReadOnly,
    /// The attribute is immutable.
    Immutable,
}

/// An attribute mutability rule rejected an operation.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MutabilityError {
    /// Compatibility form retained for callers created before operation-aware validation.
    #[error("read-only attribute {path} cannot be changed")]
    ReadOnly {
        /// Public attribute path.
        path: String,
    },
    /// Compatibility form retained for callers created before operation-aware validation.
    #[error("immutable attribute {path} cannot be changed")]
    Immutable {
        /// Public attribute path.
        path: String,
    },
    /// A PATCH operation leaves a required attribute without a value.
    #[error("required attribute {path} cannot be unassigned")]
    Required {
        /// Public attribute path.
        path: String,
    },
    /// A concrete operation violates a mutability rule.
    #[error("attribute {path} violates {rule:?} during {operation:?}")]
    Operation {
        /// Public attribute path.
        path: String,
        /// Enforced mutability rule.
        rule: MutabilityRule,
        /// Request operation that supplied the attribute.
        operation: ResourceOperation,
    },
}

/// Sensitive output rule represented in an operation failure.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum SensitiveRule {
    /// The attribute is write-only.
    WriteOnly,
    /// The attribute has `returned: never`.
    ReturnedNever,
}

/// A sensitive-attribute output policy rejected an operation.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SensitiveError {
    /// Compatibility form retained for callers created before operation-aware validation.
    #[error("sensitive attribute {path} cannot be returned")]
    Output {
        /// Public attribute path.
        path: String,
    },
    /// A concrete output operation violates a sensitive-output rule.
    #[error("attribute {path} violates {rule:?} during {operation:?}")]
    Policy {
        /// Public attribute path.
        path: String,
        /// Enforced output policy.
        rule: SensitiveRule,
        /// Output-like operation that exposed the attribute.
        operation: ResourceOperation,
    },
}

/// A SCIM resource failed request or server-state validation.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ResourceError {
    /// A resource request field is invalid.
    #[error("invalid resource value at {path}")]
    InvalidValue {
        /// Public resource attribute path.
        path: String,
    },
    /// A heterogeneous resource has the wrong JSON shape.
    #[error("resource expected {expected:?}, got {actual:?}")]
    Shape {
        /// Required JSON value category.
        expected: JsonValueKind,
        /// Observed JSON value category.
        actual: JsonValueKind,
    },
    /// Heterogeneous resource dispatch could not choose a resource kind.
    #[error("resource dispatch failed: {reason}")]
    Dispatch {
        /// Stable dispatch reason without resource contents.
        reason: String,
    },
    /// An inbound resource failed typed deserialization.
    #[error("failed to decode resource {target}: {source}")]
    Decode {
        /// Stable resource target name.
        target: String,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
    /// Server-owned resource serialization failed.
    #[error("failed to serialize resource {target}: {source}")]
    Serialization {
        /// Stable resource target name.
        target: String,
        /// Redacted JSON failure without the rejected value.
        #[source]
        source: RedactedJsonError,
    },
    /// An operation violates an attribute mutability rule.
    #[error(transparent)]
    Mutability(#[from] MutabilityError),
    /// Output would disclose an attribute forbidden by policy.
    #[error(transparent)]
    Sensitive(#[from] SensitiveError),
    /// Existing or output resource state is malformed.
    #[error("malformed server resource: {diagnostic}")]
    ServerState {
        /// Diagnostic text intended for logs, not protocol responses.
        diagnostic: String,
    },
}
