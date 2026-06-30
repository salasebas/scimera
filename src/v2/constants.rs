//! SCIM 2.0 constants.

/// SCIM 2.0 core User schema URN.
pub const CORE_USER_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:User";

/// SCIM 2.0 core Group schema URN.
pub const CORE_GROUP_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:Group";

/// SCIM 2.0 Enterprise User extension schema URN.
pub const ENTERPRISE_USER_SCHEMA: &str =
    "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User";

/// SCIM Error response schema URN.
pub const ERROR_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:Error";

/// SCIM ListResponse schema URN.
pub const LIST_RESPONSE_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:ListResponse";

/// SCIM SearchRequest schema URN.
pub const SEARCH_REQUEST_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:SearchRequest";

/// SCIM PatchOp schema URN.
pub const PATCH_OP_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:PatchOp";

/// SCIM BulkRequest schema URN.
pub const BULK_REQUEST_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:BulkRequest";

/// SCIM BulkResponse schema URN.
pub const BULK_RESPONSE_SCHEMA: &str = "urn:ietf:params:scim:api:messages:2.0:BulkResponse";

/// SCIM schema resource schema URN.
pub const SCHEMA_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:Schema";

/// SCIM ResourceType schema URN.
pub const RESOURCE_TYPE_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:ResourceType";

/// SCIM ServiceProviderConfig schema URN.
pub const SERVICE_PROVIDER_CONFIG_SCHEMA: &str =
    "urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig";

/// RFC 9967 SCIM security event URI prefix.
pub const SCIM_EVENT_URI_PREFIX: &str = "urn:ietf:params:scim:event";

/// RFC 9967 SCIM feed event URI prefix.
pub const SCIM_EVENT_URI_FEED_PREFIX: &str = "urn:ietf:params:scim:event:feed";

/// RFC 9967 SCIM provisioning event URI prefix.
pub const SCIM_EVENT_URI_PROVISIONING_PREFIX: &str = "urn:ietf:params:scim:event:prov";

/// RFC 9967 SCIM miscellaneous event URI prefix.
pub const SCIM_EVENT_URI_MISC_PREFIX: &str = "urn:ietf:params:scim:event:misc";

/// RFC 9967 feed-add event URI.
pub const SCIM_EVENT_URI_FEED_ADD: &str = "urn:ietf:params:scim:event:feed:add";

/// RFC 9967 feed-remove event URI.
pub const SCIM_EVENT_URI_FEED_REMOVE: &str = "urn:ietf:params:scim:event:feed:remove";

/// RFC 9967 provisioning create notice event URI.
pub const SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE: &str =
    "urn:ietf:params:scim:event:prov:create:notice";

/// RFC 9967 provisioning create full event URI.
pub const SCIM_EVENT_URI_PROVISIONING_CREATE_FULL: &str =
    "urn:ietf:params:scim:event:prov:create:full";

/// RFC 9967 provisioning patch notice event URI.
pub const SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE: &str =
    "urn:ietf:params:scim:event:prov:patch:notice";

/// RFC 9967 provisioning patch full event URI.
pub const SCIM_EVENT_URI_PROVISIONING_PATCH_FULL: &str =
    "urn:ietf:params:scim:event:prov:patch:full";

/// RFC 9967 provisioning PUT notice event URI.
pub const SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE: &str =
    "urn:ietf:params:scim:event:prov:put:notice";

/// RFC 9967 provisioning PUT full event URI.
pub const SCIM_EVENT_URI_PROVISIONING_PUT_FULL: &str = "urn:ietf:params:scim:event:prov:put:full";

/// RFC 9967 provisioning delete event URI.
pub const SCIM_EVENT_URI_PROVISIONING_DELETE: &str = "urn:ietf:params:scim:event:prov:delete";

/// RFC 9967 provisioning activate event URI.
pub const SCIM_EVENT_URI_PROVISIONING_ACTIVATE: &str = "urn:ietf:params:scim:event:prov:activate";

/// RFC 9967 provisioning deactivate event URI.
pub const SCIM_EVENT_URI_PROVISIONING_DEACTIVATE: &str =
    "urn:ietf:params:scim:event:prov:deactivate";

/// RFC 9967 asynchronous request completion event URI.
pub const SCIM_EVENT_URI_MISC_ASYNC_RESPONSE: &str = "urn:ietf:params:scim:event:misc:asyncresp";

/// SCIM JSON content type.
pub const SCIM_JSON_CONTENT_TYPE: &str = "application/scim+json";
