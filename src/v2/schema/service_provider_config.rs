//! SCIM ServiceProviderConfig document.

use crate::v2::{search::PaginationMethod, Meta, ScimLimits};

/// SCIM ServiceProviderConfig document.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceProviderConfig {
    /// Config schema URN.
    pub schemas: Vec<String>,
    /// Human-readable documentation URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation_uri: Option<String>,
    /// PATCH support.
    pub patch: Supported,
    /// Bulk support.
    pub bulk: BulkConfig,
    /// Filter support.
    pub filter: FilterConfig,
    /// Change password support.
    pub change_password: Supported,
    /// Sort support.
    pub sort: Supported,
    /// ETag support.
    pub etag: Supported,
    /// RFC 9865 pagination capability advertisement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationConfig>,
    /// RFC 9967 SCIM security event capability advertisement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_events: Option<SecurityEventsConfig>,
    /// Authentication schemes.
    #[serde(default)]
    pub authentication_schemes: Vec<AuthenticationScheme>,
    /// Resource metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
}

/// Boolean support flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Supported {
    /// Whether the capability is supported.
    pub supported: bool,
}

impl Supported {
    /// Creates an enabled support flag.
    #[must_use]
    pub const fn enabled() -> Self {
        Self { supported: true }
    }

    /// Creates a disabled support flag.
    #[must_use]
    pub const fn disabled() -> Self {
        Self { supported: false }
    }
}

/// Bulk capability config.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkConfig {
    /// Whether bulk is supported.
    pub supported: bool,
    /// Max operations.
    pub max_operations: usize,
    /// Max payload size in bytes.
    pub max_payload_size: usize,
}

impl BulkConfig {
    /// Creates a disabled bulk capability config.
    #[must_use]
    pub const fn disabled() -> Self {
        Self {
            supported: false,
            max_operations: 0,
            max_payload_size: 0,
        }
    }

    /// Creates an enabled bulk capability config.
    #[must_use]
    pub const fn enabled(max_operations: usize, max_payload_size: usize) -> Self {
        Self {
            supported: true,
            max_operations,
            max_payload_size,
        }
    }

    /// Creates a bulk config from protocol limits.
    #[must_use]
    pub const fn from_limits(limits: ScimLimits) -> Self {
        Self::enabled(limits.max_bulk_operations, limits.max_bulk_payload_size)
    }
}

/// Filter capability config.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterConfig {
    /// Whether filtering is supported.
    pub supported: bool,
    /// Max filter results.
    pub max_results: usize,
}

impl FilterConfig {
    /// Creates a disabled filter capability config.
    #[must_use]
    pub const fn disabled() -> Self {
        Self {
            supported: false,
            max_results: 0,
        }
    }

    /// Creates an enabled filter capability config.
    #[must_use]
    pub const fn enabled(max_results: usize) -> Self {
        Self {
            supported: true,
            max_results,
        }
    }
}

/// RFC 9865 pagination capability config.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationConfig {
    /// Whether cursor pagination is supported.
    pub cursor: bool,
    /// Whether index pagination is supported.
    pub index: bool,
    /// Default pagination method when a request supplies neither `startIndex` nor `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_pagination_method: Option<PaginationMethod>,
    /// Default page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_page_size: Option<usize>,
    /// Maximum page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_page_size: Option<usize>,
    /// Cursor lifetime in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor_timeout: Option<usize>,
}

impl PaginationConfig {
    /// Creates a cursor-only pagination capability config.
    #[must_use]
    pub const fn cursor_only() -> Self {
        Self {
            cursor: true,
            index: false,
            default_pagination_method: Some(PaginationMethod::Cursor),
            default_page_size: None,
            max_page_size: None,
            cursor_timeout: None,
        }
    }

    /// Creates an index-only compatibility config.
    #[must_use]
    pub const fn index_only() -> Self {
        Self {
            cursor: false,
            index: true,
            default_pagination_method: Some(PaginationMethod::Index),
            default_page_size: None,
            max_page_size: None,
            cursor_timeout: None,
        }
    }

    /// Creates a config that supports both methods with index as the default.
    #[must_use]
    pub const fn cursor_and_index() -> Self {
        Self {
            cursor: true,
            index: true,
            default_pagination_method: Some(PaginationMethod::Index),
            default_page_size: None,
            max_page_size: None,
            cursor_timeout: None,
        }
    }

    /// Sets the default pagination method.
    #[must_use]
    pub const fn default_pagination_method(mut self, value: PaginationMethod) -> Self {
        self.default_pagination_method = Some(value);
        self
    }

    /// Sets the default page size.
    #[must_use]
    pub const fn default_page_size(mut self, value: usize) -> Self {
        self.default_page_size = Some(value);
        self
    }

    /// Sets the maximum page size.
    #[must_use]
    pub const fn max_page_size(mut self, value: usize) -> Self {
        self.max_page_size = Some(value);
        self
    }

    /// Sets the cursor lifetime in seconds.
    #[must_use]
    pub const fn cursor_timeout(mut self, value: usize) -> Self {
        self.cursor_timeout = Some(value);
        self
    }
}

/// RFC 9967 SCIM security event async request support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SecurityEventsAsyncRequest {
    /// The service provider does not support asynchronous SCIM requests.
    None,
    /// The service provider supports long-running asynchronous HTTP requests.
    Long,
    /// The service provider supports asynchronous requests when requested by the client.
    Request,
}

impl SecurityEventsAsyncRequest {
    /// Returns the RFC 9967 wire string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Long => "long",
            Self::Request => "request",
        }
    }
}

impl std::fmt::Display for SecurityEventsAsyncRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl<'de> serde::Deserialize<'de> for SecurityEventsAsyncRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        match value.to_ascii_lowercase().as_str() {
            "none" => Ok(Self::None),
            "long" => Ok(Self::Long),
            "request" => Ok(Self::Request),
            _ => Err(serde::de::Error::custom(format!(
                "unsupported RFC 9967 asyncRequest value: {value}"
            ))),
        }
    }
}

/// RFC 9967 SCIM security event capability config.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityEventsConfig {
    /// Async request support mode.
    pub async_request: SecurityEventsAsyncRequest,
    /// SET Event URIs the service provider can generate.
    pub event_uris: Vec<String>,
}

impl SecurityEventsConfig {
    /// Creates a security events capability config.
    #[must_use]
    pub fn new(async_request: SecurityEventsAsyncRequest) -> Self {
        Self {
            async_request,
            event_uris: Vec::new(),
        }
    }

    /// Adds a supported SET Event URI.
    #[must_use]
    pub fn event_uri(mut self, value: impl Into<String>) -> Self {
        self.event_uris.push(value.into());
        self
    }

    /// Adds supported SET Event URIs.
    #[must_use]
    pub fn event_uris<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.event_uris.extend(values.into_iter().map(Into::into));
        self
    }
}

/// Authentication scheme descriptor.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationScheme {
    /// Scheme type.
    #[serde(rename = "type")]
    pub type_: String,
    /// Scheme name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Specification URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec_uri: Option<String>,
    /// Documentation URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation_uri: Option<String>,
    /// Whether this is the primary authentication scheme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
}

impl AuthenticationScheme {
    /// Creates an authentication scheme.
    #[must_use]
    pub fn new(
        type_: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            type_: type_.into(),
            name: name.into(),
            description: description.into(),
            spec_uri: None,
            documentation_uri: None,
            primary: None,
        }
    }

    /// Creates the common OAuth bearer token scheme descriptor.
    #[must_use]
    pub fn oauth_bearer() -> Self {
        Self::new(
            "oauthbearertoken",
            "OAuth Bearer Token",
            "Authentication scheme using the OAuth Bearer Token standard.",
        )
        .spec_uri("http://www.rfc-editor.org/info/rfc6750")
    }

    /// Sets specification URL.
    #[must_use]
    pub fn spec_uri(mut self, value: impl Into<String>) -> Self {
        self.spec_uri = Some(value.into());
        self
    }

    /// Sets documentation URL.
    #[must_use]
    pub fn documentation_uri(mut self, value: impl Into<String>) -> Self {
        self.documentation_uri = Some(value.into());
        self
    }

    /// Marks this scheme as primary or non-primary.
    #[must_use]
    pub const fn primary(mut self, value: bool) -> Self {
        self.primary = Some(value);
        self
    }
}

/// Builder for [`ServiceProviderConfig`].
#[derive(Debug, Clone)]
pub struct ServiceProviderConfigBuilder {
    config: ServiceProviderConfig,
}

impl ServiceProviderConfigBuilder {
    /// Sets documentation URI.
    #[must_use]
    pub fn documentation_uri(mut self, value: impl Into<String>) -> Self {
        self.config.documentation_uri = Some(value.into());
        self
    }

    /// Sets PATCH support.
    #[must_use]
    pub const fn patch_supported(mut self) -> Self {
        self.config.patch = Supported::enabled();
        self
    }

    /// Sets PATCH as unsupported.
    #[must_use]
    pub const fn patch_unsupported(mut self) -> Self {
        self.config.patch = Supported::disabled();
        self
    }

    /// Sets Bulk support and limits.
    #[must_use]
    pub const fn bulk_supported(mut self, max_operations: usize, max_payload_size: usize) -> Self {
        self.config.bulk = BulkConfig::enabled(max_operations, max_payload_size);
        self
    }

    /// Sets Bulk as unsupported.
    #[must_use]
    pub const fn bulk_unsupported(mut self) -> Self {
        self.config.bulk = BulkConfig::disabled();
        self
    }

    /// Sets Bulk limits from protocol limits.
    #[must_use]
    pub const fn bulk_from_limits(mut self, limits: ScimLimits) -> Self {
        self.config.bulk = BulkConfig::from_limits(limits);
        self
    }

    /// Sets filter maximum result count from protocol limits.
    #[must_use]
    pub const fn filter_from_limits(mut self, limits: ScimLimits) -> Self {
        self.config.filter = FilterConfig::enabled(limits.max_search_results);
        self
    }

    /// Sets filter support and maximum result count.
    #[must_use]
    pub const fn filter_supported(mut self, max_results: usize) -> Self {
        self.config.filter = FilterConfig::enabled(max_results);
        self
    }

    /// Sets filter as unsupported.
    #[must_use]
    pub const fn filter_unsupported(mut self) -> Self {
        self.config.filter = FilterConfig::disabled();
        self
    }

    /// Sets change password support.
    #[must_use]
    pub const fn change_password_supported(mut self) -> Self {
        self.config.change_password = Supported::enabled();
        self
    }

    /// Sets change password as unsupported.
    #[must_use]
    pub const fn change_password_unsupported(mut self) -> Self {
        self.config.change_password = Supported::disabled();
        self
    }

    /// Sets sort support.
    #[must_use]
    pub const fn sort_supported(mut self) -> Self {
        self.config.sort = Supported::enabled();
        self
    }

    /// Sets sort as unsupported.
    #[must_use]
    pub const fn sort_unsupported(mut self) -> Self {
        self.config.sort = Supported::disabled();
        self
    }

    /// Sets ETag support.
    #[must_use]
    pub const fn etag_supported(mut self) -> Self {
        self.config.etag = Supported::enabled();
        self
    }

    /// Sets ETag as unsupported.
    #[must_use]
    pub const fn etag_unsupported(mut self) -> Self {
        self.config.etag = Supported::disabled();
        self
    }

    /// Sets RFC 9865 pagination capability advertisement.
    #[must_use]
    pub const fn pagination(mut self, pagination: PaginationConfig) -> Self {
        self.config.pagination = Some(pagination);
        self
    }

    /// Sets RFC 9967 SCIM security event capability advertisement.
    #[must_use]
    pub fn security_events(mut self, security_events: SecurityEventsConfig) -> Self {
        self.config.security_events = Some(security_events);
        self
    }

    /// Adds an authentication scheme.
    #[must_use]
    pub fn authentication_scheme(mut self, scheme: AuthenticationScheme) -> Self {
        self.config.authentication_schemes.push(scheme);
        self
    }

    /// Sets metadata.
    #[must_use]
    pub fn meta(mut self, meta: Meta) -> Self {
        self.config.meta = Some(meta);
        self
    }

    /// Builds the config.
    #[must_use]
    pub fn build(self) -> ServiceProviderConfig {
        self.config
    }
}

impl Default for ServiceProviderConfig {
    fn default() -> Self {
        let limits = crate::v2::ScimLimits::default();
        Self {
            schemas: vec![crate::v2::SERVICE_PROVIDER_CONFIG_SCHEMA.to_owned()],
            documentation_uri: None,
            patch: Supported::enabled(),
            bulk: BulkConfig::from_limits(limits),
            filter: FilterConfig::enabled(limits.max_search_results),
            change_password: Supported::disabled(),
            sort: Supported::enabled(),
            etag: Supported::enabled(),
            pagination: None,
            security_events: None,
            authentication_schemes: Vec::new(),
            meta: None,
        }
    }
}

impl ServiceProviderConfig {
    /// Starts a ServiceProviderConfig builder with default capabilities.
    #[must_use]
    pub fn builder() -> ServiceProviderConfigBuilder {
        ServiceProviderConfigBuilder {
            config: Self::default(),
        }
    }

    /// Parses a ServiceProviderConfig from a JSON string without running validation.
    pub fn from_json_str(input: &str) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a ServiceProviderConfig from JSON bytes without running validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a ServiceProviderConfig from a JSON value without running validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }

    /// Serializes this ServiceProviderConfig to a JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this ServiceProviderConfig to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Creates a default config whose Bulk and filter limits come from protocol limits.
    #[must_use]
    pub fn from_limits(limits: ScimLimits) -> Self {
        Self::builder()
            .bulk_from_limits(limits)
            .filter_from_limits(limits)
            .build()
    }
}
