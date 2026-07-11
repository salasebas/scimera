//! Framework-neutral request normalization.

use crate::v2::{ListQuery, ScimError, ScimLimits};

/// HTTP methods relevant to SCIM request classification.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ScimHttpMethod {
    /// GET.
    Get,
    /// HEAD.
    Head,
    /// POST.
    Post,
    /// PUT.
    Put,
    /// PATCH.
    Patch,
    /// DELETE.
    Delete,
}

impl ScimHttpMethod {
    const fn requires_body_content_type(self) -> bool {
        matches!(self, Self::Post | Self::Put | Self::Patch)
    }
}

/// Known SCIM resource or discovery endpoint.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ScimResourceEndpoint {
    /// `/Users`.
    Users,
    /// `/Groups`.
    Groups,
    /// `/ResourceTypes`.
    ResourceTypes,
    /// `/Schemas`.
    Schemas,
    /// `/ServiceProviderConfig`.
    ServiceProviderConfig,
    /// `/Me`.
    Me,
    /// Adapter-owned extension endpoint.
    Custom(String),
}

impl ScimResourceEndpoint {
    fn parse(value: &str) -> Self {
        match value {
            "Users" => Self::Users,
            "Groups" => Self::Groups,
            "ResourceTypes" => Self::ResourceTypes,
            "Schemas" => Self::Schemas,
            "ServiceProviderConfig" => Self::ServiceProviderConfig,
            "Me" => Self::Me,
            value => Self::Custom(value.to_owned()),
        }
    }
}

/// Parsed SCIM request target.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ScimRequestTarget {
    /// Collection endpoint such as `/Users`.
    Collection(ScimResourceEndpoint),
    /// Resource endpoint such as `/Users/{id}`.
    Resource {
        /// Resource kind.
        kind: ScimResourceEndpoint,
        /// Raw path segment identifier. Percent-decoding is adapter-owned.
        id: String,
    },
    /// Search endpoint such as `/.search` or `/Users/.search`.
    Search {
        /// Optional resource kind scoped by the search endpoint.
        kind: Option<ScimResourceEndpoint>,
    },
    /// `/Bulk`.
    Bulk,
    /// Discovery endpoint such as `/Schemas`.
    Discovery(ScimResourceEndpoint),
}

/// Normalized SCIM HTTP request data.
#[derive(Debug, Clone, PartialEq)]
pub struct ScimHttpRequest {
    /// Request method.
    pub method: ScimHttpMethod,
    /// Request path without query or fragment.
    pub path: String,
    /// Query string without `?`.
    pub query: Option<String>,
    /// Parsed request target.
    pub target: ScimRequestTarget,
    /// Parsed list query for GET collection requests.
    pub list_query: Option<ListQuery>,
}

impl ScimHttpRequest {
    /// Parses method, path, and optional query string into a normalized request.
    pub fn from_parts(
        method: ScimHttpMethod,
        path: impl Into<String>,
        query: Option<String>,
    ) -> Result<Self, ScimError> {
        Self::from_parts_with_limits(method, path, query, ScimLimits::default())
    }

    /// Parses method, path, and optional query string with explicit input limits.
    pub fn from_parts_with_limits(
        method: ScimHttpMethod,
        path: impl Into<String>,
        query: Option<String>,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        let path = path.into();
        validate_path_and_query(&path, query.as_deref())?;
        let target = parse_target(&path)?;
        let list_query = match (method, &target, query.as_deref()) {
            (ScimHttpMethod::Get, ScimRequestTarget::Collection(_), Some(query)) => {
                Some(parse_list_query(query, limits)?)
            }
            (ScimHttpMethod::Get, ScimRequestTarget::Collection(_), None) => {
                Some(ListQuery::default())
            }
            _ => None,
        };

        Ok(Self {
            method,
            path,
            query,
            target,
            list_query,
        })
    }
}

/// Validates a request `Content-Type` header for methods with JSON bodies.
pub fn validate_request_content_type(
    method: ScimHttpMethod,
    content_type: Option<&str>,
) -> Result<(), ScimError> {
    if !method.requires_body_content_type() {
        if let Some(content_type) = content_type {
            validate_scim_json_content_type(content_type)?;
        }
        return Ok(());
    }
    let content_type = content_type.ok_or_else(|| {
        ScimError::invalid_value("SCIM request body requires Content-Type: application/scim+json")
    })?;
    validate_scim_json_content_type(content_type)
}

/// Validates an `application/scim+json` content type.
pub fn validate_scim_json_content_type(value: &str) -> Result<(), ScimError> {
    let mut parts = value.split(';');
    let media_type = parts.next().unwrap_or_default().trim();
    if !media_type.eq_ignore_ascii_case(crate::v2::SCIM_JSON_CONTENT_TYPE) {
        return Err(ScimError::invalid_value(format!(
            "unsupported SCIM Content-Type: {value}"
        )));
    }
    for parameter in parts {
        let parameter = parameter.trim();
        if parameter.is_empty() {
            continue;
        }
        let Some((name, value)) = parameter.split_once('=') else {
            return Err(ScimError::invalid_value(format!(
                "unsupported SCIM Content-Type parameter: {parameter}"
            )));
        };
        if !name.trim().eq_ignore_ascii_case("charset")
            || !value.trim().eq_ignore_ascii_case("utf-8")
        {
            return Err(ScimError::invalid_value(format!(
                "unsupported SCIM Content-Type parameter: {parameter}"
            )));
        }
    }
    Ok(())
}

/// Validates that an Accept header allows a SCIM JSON response.
pub fn validate_scim_accept(value: &str) -> Result<(), ScimError> {
    if value
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .try_fold(false, |accepted, value| {
            accept_item_allows_scim_json(value).map(|item_accepted| accepted || item_accepted)
        })?
    {
        return Ok(());
    }
    Err(ScimError::invalid_value(format!(
        "unsupported SCIM Accept header: {value}"
    )))
}

fn accept_item_allows_scim_json(value: &str) -> Result<bool, ScimError> {
    let mut parts = value.split(';');
    let media_type = parts.next().unwrap_or_default().trim();
    let mut q = 1.0_f32;

    for parameter in parts {
        let parameter = parameter.trim();
        if parameter.is_empty() {
            continue;
        }
        let Some((name, value)) = parameter.split_once('=') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("q") {
            q = parse_accept_q(value.trim())?;
        }
    }

    Ok(q > 0.0 && media_type_allows_scim_json(media_type))
}

fn parse_accept_q(value: &str) -> Result<f32, ScimError> {
    let q = value
        .parse::<f32>()
        .map_err(|_| ScimError::invalid_value(format!("invalid Accept q value: {value}")))?;
    if (0.0..=1.0).contains(&q) {
        Ok(q)
    } else {
        Err(ScimError::invalid_value(format!(
            "invalid Accept q value: {value}"
        )))
    }
}

fn media_type_allows_scim_json(media_type: &str) -> bool {
    media_type.eq_ignore_ascii_case(crate::v2::SCIM_JSON_CONTENT_TYPE)
        || media_type.eq_ignore_ascii_case("application/json")
        || media_type.eq_ignore_ascii_case("application/*")
        || media_type == "*/*"
}

fn validate_path_and_query(path: &str, query: Option<&str>) -> Result<(), ScimError> {
    if !path.starts_with('/') {
        return Err(ScimError::invalid_path("SCIM path must start with `/`"));
    }
    if path.contains('#') {
        return Err(ScimError::invalid_path(
            "SCIM path must not include a fragment",
        ));
    }
    if path.contains('?') {
        return Err(ScimError::invalid_path(
            "SCIM query must be supplied separately from the path",
        ));
    }
    if query.is_some_and(|query| query.contains('#')) {
        return Err(ScimError::invalid_value(
            "SCIM query must not include a fragment",
        ));
    }
    Ok(())
}

fn parse_target(path: &str) -> Result<ScimRequestTarget, ScimError> {
    let components = path
        .strip_prefix('/')
        .unwrap_or_default()
        .split('/')
        .collect::<Vec<_>>();
    if components.is_empty() || components.iter().any(|component| component.is_empty()) {
        return Err(ScimError::invalid_path("SCIM path is empty"));
    }

    match components.as_slice() {
        [".search"] => Ok(ScimRequestTarget::Search { kind: None }),
        ["Bulk"] => Ok(ScimRequestTarget::Bulk),
        ["ServiceProviderConfig"] => Ok(ScimRequestTarget::Discovery(
            ScimResourceEndpoint::ServiceProviderConfig,
        )),
        ["Schemas"] => Ok(ScimRequestTarget::Discovery(ScimResourceEndpoint::Schemas)),
        ["ResourceTypes"] => Ok(ScimRequestTarget::Discovery(
            ScimResourceEndpoint::ResourceTypes,
        )),
        [kind, ".search"] => Ok(ScimRequestTarget::Search {
            kind: Some(ScimResourceEndpoint::parse(kind)),
        }),
        [kind] => Ok(ScimRequestTarget::Collection(ScimResourceEndpoint::parse(
            kind,
        ))),
        [kind, id] => Ok(ScimRequestTarget::Resource {
            kind: ScimResourceEndpoint::parse(kind),
            id: (*id).to_owned(),
        }),
        _ => Err(ScimError::invalid_path("unsupported SCIM path shape")),
    }
}

fn parse_list_query(query: &str, limits: ScimLimits) -> Result<ListQuery, ScimError> {
    let pairs = query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")));
    ListQuery::from_pairs_with_limits(pairs, limits)
}
