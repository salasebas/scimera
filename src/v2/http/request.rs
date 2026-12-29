//! Framework-neutral request normalization.

use iri_string::percent_encode::decode::{decode_whatwg_bytes, DecodedFragment};

use crate::v2::{
    error::{HttpError, HttpField, HttpOrigin, HttpPhase},
    redaction::Redacted,
    Projection, Query, Scim, ScimError,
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
    /// Endpoint of another resource type in the registry, without the leading
    /// `/`.
    Custom(String),
}

/// Parsed SCIM request target.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum ScimRequestTarget {
    /// The service root. A query against it covers every resource type.
    Root,
    /// `/Me`, an alias for the one resource of the authenticated subject.
    Me,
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
    /// Request path relative to the service root.
    pub path: String,
    /// Raw query string without `?`, as the client sent it.
    pub query: Option<String>,
    /// Parsed request target.
    pub target: ScimRequestTarget,
    /// Parsed query of a GET on the root or a collection.
    pub list_query: Option<Query>,
    /// Parsed `attributes` and `excludedAttributes` of a request that returns
    /// one resource.
    pub projection: Option<Projection>,
}

impl std::fmt::Debug for ScimHttpRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            method,
            path,
            query,
            target,
            list_query,
            projection,
        } = self;
        formatter
            .debug_struct("ScimHttpRequest")
            .field("method", method)
            .field("path", path)
            .field("query", &query.as_ref().map(|_| Redacted))
            .field("target", target)
            .field("list_query", list_query)
            .field("projection", projection)
            .finish()
    }
}

impl Scim {
    /// Classifies a request and parses its query.
    ///
    /// `path` is relative to the service root. Strip a prefix such as `/v2`
    /// first. An empty path and `/` both name the root.
    ///
    /// `query` is the raw string from the URL. Do not decode it. This splits it
    /// at `&` and `=`, then percent-decodes each part once. `+` becomes a space,
    /// so a literal plus arrives as `%2B`.
    ///
    /// ```
    /// use scimera::v2::{
    ///     http::{ScimHttpMethod, ScimRequestTarget},
    ///     Scim,
    /// };
    ///
    /// # fn main() -> Result<(), scimera::v2::ScimError> {
    /// let scim = Scim::default();
    /// let raw = Some("attributes=userName%2Cemails");
    ///
    /// let request = scim.http_request(ScimHttpMethod::Get, "/Me", raw)?;
    /// assert_eq!(request.target, ScimRequestTarget::Me);
    /// let projection = request.projection.unwrap_or_default();
    /// assert_eq!(projection.attributes(), ["userName", "emails"]);
    ///
    /// let unknown = scim.http_request(ScimHttpMethod::Get, "/v2/Users", None);
    /// assert!(unknown.is_err_and(|error| error.status().as_u16() == 404));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns 404 when the path has no SCIM shape or names an endpoint that is
    /// not in the registry. Returns 400 when `path` contains `?` or `#`, and
    /// when the query has an invalid escape, is not UTF-8, repeats a known
    /// parameter, or fails [`Self::query`] or [`Self::projection`].
    pub fn http_request(
        &self,
        method: ScimHttpMethod,
        path: &str,
        query: Option<&str>,
    ) -> Result<ScimHttpRequest, ScimError> {
        use ScimHttpMethod::{Get, Patch, Post, Put};
        use ScimRequestTarget::{Collection, Discovery, Me, Resource, Root};

        if path.contains(['?', '#']) {
            return Err(invalid_field(HttpField::Path));
        }
        if query.is_some_and(|query| query.contains('#')) {
            return Err(invalid_field(HttpField::Query));
        }
        let target = self
            .request_target(path)
            .ok_or_else(|| ScimError::not_found("endpoint"))?;
        let parameters = decode_query(query.unwrap_or_default())?;
        let (list_query, projection) = match (method, &target) {
            (Get, Root | Collection(_)) => (Some(self.query(parameters)?), None),
            (Get | Post | Put | Patch, Me)
            | (Get | Put | Patch, Resource { .. })
            | (Get, Discovery(ScimResourceEndpoint::ServiceProviderConfig))
            | (Post, Collection(_)) => (None, Some(self.projection(parameters)?)),
            _ => (None, None),
        };
        Ok(ScimHttpRequest {
            method,
            path: path.to_owned(),
            query: query.map(ToOwned::to_owned),
            target,
            list_query,
            projection,
        })
    }

    fn request_target(&self, path: &str) -> Option<ScimRequestTarget> {
        Some(match path {
            "" | "/" => ScimRequestTarget::Root,
            "/Me" => ScimRequestTarget::Me,
            "/Bulk" => ScimRequestTarget::Bulk,
            "/.search" => ScimRequestTarget::Search { kind: None },
            "/ServiceProviderConfig" => {
                ScimRequestTarget::Discovery(ScimResourceEndpoint::ServiceProviderConfig)
            }
            "/ResourceTypes" => ScimRequestTarget::Discovery(ScimResourceEndpoint::ResourceTypes),
            "/Schemas" => ScimRequestTarget::Discovery(ScimResourceEndpoint::Schemas),
            _ => {
                if let Some(kind) = self.resource_endpoint(path) {
                    return Some(ScimRequestTarget::Collection(kind));
                }
                let (endpoint, id) = path.rsplit_once('/')?;
                let kind = self.resource_endpoint(endpoint)?;
                match id {
                    "" => return None,
                    ".search" => ScimRequestTarget::Search { kind: Some(kind) },
                    id => ScimRequestTarget::Resource {
                        kind,
                        id: id.to_owned(),
                    },
                }
            }
        })
    }

    fn resource_endpoint(&self, path: &str) -> Option<ScimResourceEndpoint> {
        let name = path.strip_prefix('/')?;
        match name {
            "ResourceTypes" => return Some(ScimResourceEndpoint::ResourceTypes),
            "Schemas" => return Some(ScimResourceEndpoint::Schemas),
            _ => {}
        }
        self.registry()
            .resource_types()
            .any(|ty| ty.endpoint.strip_prefix('/').unwrap_or(&ty.endpoint) == name)
            .then(|| match name {
                "Users" => ScimResourceEndpoint::Users,
                "Groups" => ScimResourceEndpoint::Groups,
                _ => ScimResourceEndpoint::Custom(name.to_owned()),
            })
    }
}

fn invalid_field(field: HttpField) -> ScimError {
    HttpError::InvalidField {
        field,
        phase: HttpPhase::Validate,
        origin: HttpOrigin::Request,
    }
    .into()
}

fn decode_query(query: &str) -> Result<Vec<(String, String)>, ScimError> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            Ok((decode(name)?, decode(value)?))
        })
        .collect()
}

fn decode(part: &str) -> Result<String, ScimError> {
    let part = part.replace('+', " ");
    let decoded = decode_whatwg_bytes(part.as_bytes());
    if decoded
        .bytes_fragments()
        .any(|fragment| matches!(fragment, DecodedFragment::StrayPercent))
    {
        return Err(invalid_field(HttpField::Query));
    }
    decoded
        .into_string()
        .map_err(|_| invalid_field(HttpField::Query))
}
