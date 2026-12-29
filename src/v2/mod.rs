//! SCIM 2.0 protocol engine.
//!
//! [`Scim`] holds the schemas and limits. Parse each request with it:
//!
//! | Request | Call | Result |
//! |---|---|---|
//! | `POST /Users` | [`Scim::create`] | a checked resource |
//! | `PUT /Users/{id}` | [`Scim::replace`] | a checked resource |
//! | `PATCH /Users/{id}` | [`Scim::patch`] | a [`Patch`] to apply |
//! | `GET /Users` | [`Scim::query`] | a [`Query`] |
//! | `POST /.search` | [`Scim::search`] | a [`Query`] |
//! | `POST /Bulk` | [`Scim::bulk`] | a [`Bulk`] to execute |
//!
//! [`ScimError::to_error_response`] turns any failure into a response body.

mod bulk;
mod comparison;
mod compat;
mod constants;
mod enterprise_user;
pub mod error;
mod etag;
mod filter;
mod group;
#[cfg(feature = "http")]
pub mod http;
mod patch;
mod projection;
mod redaction;
mod resource;
mod schema;
pub mod schema_free;
mod scim;
mod search;
pub mod security_event;
mod string_preparation;
#[cfg(feature = "testkit")]
pub mod testkit;
mod user;

pub use bulk::{
    Bulk, BulkFailure, BulkMethod, BulkOperation, BulkOperationResponse, BulkRequest, BulkResponse,
    BulkStep, BulkSuccess,
};
pub use compat::CompatibilityProfile;
pub use constants::{
    BULK_REQUEST_SCHEMA, BULK_RESPONSE_SCHEMA, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA, ERROR_SCHEMA, LIST_RESPONSE_SCHEMA, PATCH_OP_SCHEMA,
    RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA, SCIM_JSON_CONTENT_TYPE, SEARCH_REQUEST_SCHEMA,
    SERVICE_PROVIDER_CONFIG_SCHEMA,
};
pub use enterprise_user::{EnterpriseUser, EnterpriseUserBuilder, Manager};
pub use error::{
    error_response::ErrorResponse, scim_error::ScimError, scim_type::ScimType, status::ScimStatus,
};
pub use etag::{ETag, ETagStrength};
pub use filter::{
    CompareOp, Filter, InvalidFilter, LogicalOperands, MappedQueryFilter, QueryFieldMapping,
    ScimPath, ScimValue,
};
pub use group::{Group, GroupBuilder, Member};
pub use patch::{Patch, PatchOp, PatchOperation, PatchPath, PatchRequest};
pub use projection::Projection;
pub use resource::{
    decode_unvalidated, AnyResource, Document, ExternalId, Meta, Resource, ResourceKind,
    ScimDateTime, ScimId,
};
#[cfg(feature = "json-schema")]
pub use schema::{json_schema_for_schema, JSON_SCHEMA_DIALECT};
pub use schema::{
    AttributeType, AuthenticationScheme, BulkConfig, FilterConfig, Mutability, PaginationConfig,
    ResourceOperation, ResourceType, ResourceTypeExtension, Returned, Schema, SchemaAttribute,
    SchemaAttributeBuilder, SchemaBuilder, SchemaRegistry, SecurityEventsAsyncRequest,
    SecurityEventsConfig, ServiceProviderConfig, ServiceProviderConfigBuilder, Supported,
    Uniqueness,
};
pub use scim::Scim;
pub use search::{
    ListResponse, PageCursors, PageRequest, Pagination, PaginationMethod, Query, SearchRequest,
    SortOrder, SortSpec, TolerantQuery,
};
pub use string_preparation::{PreparedPassword, PreparedUserName};
pub use user::{
    canonical_email_identity, is_usable_email_address, validate_email_values, Address, Email,
    Entitlement, GroupMembership, Im, Name, PhoneNumber, Photo, Role, User, UserBuilder,
    X509Certificate,
};

/// Limits used to keep untrusted SCIM inputs bounded.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct ScimLimits {
    /// Maximum filter nesting depth. A comparison or presence test is one
    /// level, and each enclosing group, `not`, or value path adds one. The
    /// number of terms in an `and` or `or` chain does not count.
    pub max_filter_depth: usize,
    /// Maximum filter input length in bytes. This also bounds the number of
    /// terms, which has no separate limit.
    pub max_filter_length: usize,
    /// Maximum list/search results a request may ask for in one page.
    pub max_search_results: usize,
    /// Maximum operations allowed in one PATCH request.
    pub max_patch_operations: usize,
    /// Maximum operations allowed in one Bulk request.
    pub max_bulk_operations: usize,
    /// Maximum Bulk request payload size in bytes.
    pub max_bulk_payload_size: usize,
    /// Maximum comma-separated projection paths.
    pub max_projection_paths: usize,
}

impl Default for ScimLimits {
    fn default() -> Self {
        Self {
            max_filter_depth: 32,
            max_filter_length: 8 * 1024,
            max_search_results: 200,
            max_patch_operations: 100,
            max_bulk_operations: 1_000,
            max_bulk_payload_size: 1_048_576,
            max_projection_paths: 256,
        }
    }
}
