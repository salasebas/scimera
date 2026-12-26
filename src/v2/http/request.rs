//! Framework-neutral request normalization.

use crate::v2::{
    error::{HttpError, HttpField, HttpOrigin, HttpPhase, PathError},
    redaction::Redacted,
    Query, Scim, ScimError,
};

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

/// Known SCIM resource or discovery endpoint.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
#[non_exhaustive]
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
#[non_exhaustive]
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
///
/// `Debug` redacts `query`, which can hold filter literals.
#[derive(Clone)]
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
    pub list_query: Option<Query>,
}

impl std::fmt::Debug for ScimHttpRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            method,
            path,
            query,
            target,
            list_query,
        } = self;
        formatter
            .debug_struct("ScimHttpRequest")
            .field("method", method)
            .field("path", path)
            .field("query", &query.as_ref().map(|_| Redacted))
            .field("target", target)
            .field("list_query", list_query)
            .finish()
    }
}

impl Scim {
    /// Classifies a request and parses the query of a collection `GET`.
    ///
    /// The query is split into raw pairs. This does not percent-decode them.
    ///
    /// # Errors
    ///
    /// Returns an error when the path has no SCIM shape or the query is
    /// malformed or exceeds a limit.
    pub fn http_request(
        &self,
        method: ScimHttpMethod,
        path: &str,
        query: Option<&str>,
    ) -> Result<ScimHttpRequest, ScimError> {
        validate_path_and_query(path, query)?;
        let target = parse_target(path)?;
        let list_query = match (method, &target) {
            (ScimHttpMethod::Get, ScimRequestTarget::Collection(_)) => {
                Some(self.query(raw_pairs(query.unwrap_or_default()))?)
            }
            _ => None,
        };
        Ok(ScimHttpRequest {
            method,
            path: path.to_owned(),
            query: query.map(ToOwned::to_owned),
            target,
            list_query,
        })
    }
}

fn validate_path_and_query(path: &str, query: Option<&str>) -> Result<(), ScimError> {
    if !path.starts_with('/') {
        return Err(PathError::Malformed {
            diagnostic: "SCIM path must start with `/`".to_owned(),
        }
        .into());
    }
    if path.contains('#') {
        return Err(PathError::Malformed {
            diagnostic: "SCIM path must not include a fragment".to_owned(),
        }
        .into());
    }
    if path.contains('?') {
        return Err(PathError::Malformed {
            diagnostic: "SCIM query must be supplied separately from the path".to_owned(),
        }
        .into());
    }
    if query.is_some_and(|query| query.contains('#')) {
        return Err(HttpError::InvalidField {
            field: HttpField::Query,
            phase: HttpPhase::Validate,
            origin: HttpOrigin::Request,
        }
        .into());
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
        return Err(PathError::Empty.into());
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
        _ => Err(PathError::Malformed {
            diagnostic: "unsupported SCIM path shape".to_owned(),
        }
        .into()),
    }
}

fn raw_pairs(query: &str) -> impl Iterator<Item = (&str, &str)> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
}
