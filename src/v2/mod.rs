//! SCIM 2.0 protocol engine.

pub mod bulk;
pub mod compat;
pub mod constants;
pub mod enterprise_user;
pub mod error;
pub mod etag;
pub mod extension;
pub mod filter;
pub mod group;
#[cfg(feature = "http")]
pub mod http;
pub mod patch;
pub mod projection;
mod redaction;
pub mod resource;
pub mod schema;
pub mod search;
pub mod security_event;
#[cfg(feature = "testkit")]
pub mod testkit;
pub mod user;

pub use bulk::{
    BulkDependency, BulkMethod, BulkOperation, BulkOperationResponse, BulkPlan, BulkPlanner,
    BulkRequest, BulkResponse,
};
pub use compat::{normalize_resource_for_profile, CompatibilityProfile, ScimConfig};
pub use constants::{
    BULK_REQUEST_SCHEMA, BULK_RESPONSE_SCHEMA, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA, ERROR_SCHEMA, LIST_RESPONSE_SCHEMA, PATCH_OP_SCHEMA,
    RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA, SCIM_EVENT_URI_FEED_ADD, SCIM_EVENT_URI_FEED_PREFIX,
    SCIM_EVENT_URI_FEED_REMOVE, SCIM_EVENT_URI_MISC_ASYNC_RESPONSE, SCIM_EVENT_URI_MISC_PREFIX,
    SCIM_EVENT_URI_PREFIX, SCIM_EVENT_URI_PROVISIONING_ACTIVATE,
    SCIM_EVENT_URI_PROVISIONING_CREATE_FULL, SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE,
    SCIM_EVENT_URI_PROVISIONING_DEACTIVATE, SCIM_EVENT_URI_PROVISIONING_DELETE,
    SCIM_EVENT_URI_PROVISIONING_PATCH_FULL, SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE,
    SCIM_EVENT_URI_PROVISIONING_PREFIX, SCIM_EVENT_URI_PROVISIONING_PUT_FULL,
    SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE, SCIM_JSON_CONTENT_TYPE, SEARCH_REQUEST_SCHEMA,
    SERVICE_PROVIDER_CONFIG_SCHEMA,
};
pub use error::{ErrorResponse, ScimError, ScimStatus, ScimType};
pub use etag::{ETag, ETagStrength};
pub use extension::{DynamicExtension, ExtensionRegistry};
pub use filter::{
    CompareOp, Filter, InvalidFilter, LogicalOperands, MappedQueryFilter, MaybeFilter, QueryExpr,
    QueryFieldMapping, QueryOperator, QueryValueTransform, ScimPath, ScimValue,
};
pub use group::Group;
pub use patch::{PatchApplier, PatchOp, PatchOperation, PatchPath, PatchRequest};
pub use projection::Projection;
pub use resource::{
    AnyResource, ExternalId, Meta, ResourceKind, ResourceTypeName, SchemaUrn, ScimDateTime, ScimId,
};
#[cfg(feature = "json-schema")]
pub use schema::{json_schema_for_schema, JSON_SCHEMA_DIALECT};
pub use schema::{
    AttributeType, AuthenticationScheme, BulkConfig, FilterConfig, PaginationConfig,
    ResourceOperation, ResourceType, ResourceTypeExtension, Schema, SchemaAttribute,
    SchemaRegistry, SecurityEventsAsyncRequest, SecurityEventsConfig, ServiceProviderConfig,
    ServiceProviderConfigBuilder, Supported, ValidationMode,
};
pub use search::{
    sort_json_values, sort_json_values_with_registry, ListQuery, ListResponse, PageRequest,
    Pagination, PaginationMethod, SearchRequest, SortOrder, SortSpec, TolerantListQuery,
    TolerantSearchRequest,
};
pub use security_event::{
    EmptyEventPayload, ProvisioningEventPayload, ScimSubjectId, SecurityEventAudience,
    SecurityEventClaims, SecurityEventMap, SecurityEventPayload,
};
#[cfg(feature = "testkit")]
pub use testkit::{ConformanceCase, ConformanceCaseKind};
pub use user::{
    canonical_email_identity, is_usable_email_address, validate_email_identity,
    validate_email_values, EnterpriseUser, User,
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
    /// Maximum list/search results in one page. A larger requested `count` is
    /// reduced to this value.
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
