//! Parsed list and search requests.

use serde_json::Value;

use crate::v2::{
    error::{InternalError, JsonError, JsonValueKind, ProjectionSelector, SearchError},
    filter::evaluate::{evaluate_json, resource_document},
    projection::parser::parse_list,
    search::{
        pagination::Paging,
        sort::{sort_key, sort_keyed, SortKey},
    },
    Filter, InvalidFilter, ListResponse, Pagination, Projection, Resource, Scim, ScimError,
    ScimLimits, SearchRequest, SortOrder, SortSpec, SEARCH_REQUEST_SCHEMA,
};

/// A checked list or search request, bound to the [`Scim`] that parsed it.
///
/// Load the candidates, or push [`Self::filter`], [`Self::sort`], and
/// [`Self::paging`] down to the store. [`Self::page`] then projects the
/// results and builds the response.
///
/// ```
/// use scimera::v2::{Paging, Scim, User};
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let scim = Scim::default();
/// let users = ["ada", "grace", "edsger"].map(|name| User::builder().user_name(name).build());
///
/// let query = scim.query([
///     ("filter", r#"userName co "a""#),
///     ("sortBy", "userName"),
///     ("sortOrder", "descending"),
///     ("count", "1"),
/// ])?;
/// let matches = query.select(users)?;
/// let page = match query.paging(25)? {
///     Paging::Index(page) => page.slice(&matches),
///     _ => &matches,
/// };
/// let response = query.page(page, matches.len())?;
///
/// assert_eq!(response.total_results, Some(2));
/// assert_eq!(response.resources[0]["userName"], "grace");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Query {
    scim: Scim,
    filter: Option<Filter>,
    sort: Option<SortSpec>,
    projection: Projection,
    start_index: Option<usize>,
    count: Option<usize>,
    cursor: Option<String>,
}

impl Query {
    fn new(scim: &Scim, request: SearchRequest, filter: Option<Filter>) -> Result<Self, ScimError> {
        let sort = request.sort_spec()?;
        Ok(Self {
            scim: scim.clone(),
            filter,
            sort,
            projection: Projection::new(
                trimmed(request.attributes),
                trimmed(request.excluded_attributes),
            ),
            start_index: request.start_index,
            count: request.count,
            cursor: request.cursor,
        })
    }

    /// Returns the filter.
    #[must_use]
    pub const fn filter(&self) -> Option<&Filter> {
        self.filter.as_ref()
    }

    /// Returns the sort directive.
    #[must_use]
    pub const fn sort(&self) -> Option<&SortSpec> {
        self.sort.as_ref()
    }

    /// Returns the attribute selectors.
    #[must_use]
    pub const fn projection(&self) -> &Projection {
        &self.projection
    }

    /// Returns the requested page. `default_count` applies when the client
    /// selects a page without a `count`.
    ///
    /// # Errors
    ///
    /// Returns an error when `default_count` applies and exceeds
    /// [`ScimLimits::max_search_results`].
    pub fn paging(&self, default_count: usize) -> Result<Paging<'_>, ScimError> {
        let maximum = self.scim.limits().max_search_results;
        let count = self.count.unwrap_or(default_count);
        if let Some(cursor) = self.cursor.as_deref() {
            let count = Pagination::with_max_count(1, count, maximum)?.count();
            return Ok(Paging::Cursor { cursor, count });
        }
        if self.start_index.is_none() && self.count.is_none() {
            return Ok(Paging::Unspecified);
        }
        Pagination::with_max_count(self.start_index.unwrap_or(1), count, maximum).map(Paging::Index)
    }

    /// Rejects a request that uses both `attributes` and `excludedAttributes`.
    ///
    /// [`Scim::search`] always rejects it. [`Scim::query`] accepts it and lets
    /// exclusions win, unless the caller adds this check.
    ///
    /// # Errors
    ///
    /// Returns an error when both selectors have values.
    pub fn deny_conflicting_selectors(self) -> Result<Self, ScimError> {
        Ok(Self {
            projection: self.projection.deny_conflicting_selectors()?,
            ..self
        })
    }

    /// Keeps the resources that match the filter, in the requested order.
    ///
    /// This does not apply the page. Skip it when the store already filtered
    /// and sorted.
    ///
    /// # Errors
    ///
    /// Returns an error when the filter or the sort path does not fit the
    /// schema of a resource.
    pub fn select<T: Resource>(
        &self,
        resources: impl IntoIterator<Item = T>,
    ) -> Result<Vec<T>, ScimError> {
        if self.filter.is_none() && self.sort.is_none() {
            return Ok(resources.into_iter().collect());
        }
        let registry = Some(self.scim.registry());
        let mut selected = Vec::new();
        for resource in resources {
            let document = resource_document(&resource)?;
            if let Some(filter) = &self.filter {
                if !evaluate_json(filter, &document, registry)? {
                    continue;
                }
            }
            let key = match &self.sort {
                Some(sort) => sort_key(&document, sort, registry)?,
                None => SortKey::Missing,
            };
            drop(document);
            selected.push((key, resource));
        }
        match &self.sort {
            Some(sort) => sort_keyed(selected, sort),
            None => Ok(selected.into_iter().map(|(_, resource)| resource).collect()),
        }
    }

    /// Projects one index page and builds its response.
    ///
    /// `total_results` counts every match, not only this page.
    ///
    /// # Errors
    ///
    /// Returns an error when projection fails, when the page is larger than
    /// `total_results`, when a requested page exceeds
    /// [`ScimLimits::max_search_results`], or when the client asked for cursor
    /// pagination.
    pub fn page<T: Resource>(
        &self,
        page: &[T],
        total_results: usize,
    ) -> Result<ListResponse<Value>, ScimError> {
        if self.cursor.is_some() {
            return Err(InternalError::Invariant {
                diagnostic: "index page built for a cursor request".to_owned(),
            }
            .into());
        }
        if self.start_index.is_some() {
            self.check_page_size(page.len())?;
        }
        ListResponse::index_page(
            self.project_all(page)?,
            total_results,
            self.start_index.unwrap_or(1),
        )
    }

    /// Projects one cursor page and builds its response.
    ///
    /// # Errors
    ///
    /// Returns an error when projection fails, when a cursor has characters
    /// outside the URI unreserved set, or when the page exceeds
    /// [`ScimLimits::max_search_results`] or the known total.
    pub fn cursor_page<T: Resource>(
        &self,
        page: &[T],
        cursors: PageCursors,
    ) -> Result<ListResponse<Value>, ScimError> {
        self.check_page_size(page.len())?;
        ListResponse::cursor_page(self.project_all(page)?, cursors)
    }

    fn check_page_size(&self, actual: usize) -> Result<(), ScimError> {
        let maximum = self.scim.limits().max_search_results;
        if actual > maximum {
            return Err(SearchError::OutputInvariant {
                diagnostic: format!("page has {actual} resources, the maximum is {maximum}"),
            }
            .into());
        }
        Ok(())
    }

    fn project_all<T: Resource>(&self, page: &[T]) -> Result<Vec<Value>, ScimError> {
        page.iter()
            .map(|resource| self.scim.project(resource, &self.projection))
            .collect()
    }
}

/// Continuation tokens and total for [`Query::cursor_page`].
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct PageCursors {
    /// Token for the next page. `None` on the last page.
    pub next: Option<String>,
    /// Token for the previous page, when the service supports it.
    pub previous: Option<String>,
    /// Number of matches, when the service knows it.
    pub total_results: Option<usize>,
}

/// A list or search request whose filter may be malformed.
///
/// Some clients send filters that this parser rejects. The adapter decides
/// what to do with one, and must not treat it as "match everything" by
/// accident: [`Self::into_strict`] rejects it and
/// [`Self::discard_invalid_filter`] says that the filter is dropped.
#[derive(Debug)]
pub struct TolerantQuery {
    query: Query,
    invalid_filter: Option<InvalidFilter>,
}

impl TolerantQuery {
    /// Returns the malformed filter.
    #[must_use]
    pub const fn invalid_filter(&self) -> Option<&InvalidFilter> {
        self.invalid_filter.as_ref()
    }

    /// Returns the request, or the malformed filter as an error.
    ///
    /// # Errors
    ///
    /// Returns the malformed filter. It converts into an `invalidFilter`
    /// [`ScimError`].
    pub fn into_strict(self) -> Result<Query, InvalidFilter> {
        match self.invalid_filter {
            Some(invalid) => Err(invalid),
            None => Ok(self.query),
        }
    }

    /// Drops a malformed filter. The query then matches every resource.
    #[must_use]
    pub fn discard_invalid_filter(self) -> Query {
        self.query
    }
}

impl Scim {
    /// Parses the decoded query pairs of a list request.
    ///
    /// Unknown keys are ignored and the last value of a repeated key wins.
    ///
    /// # Errors
    ///
    /// Returns an error when a parameter is malformed or exceeds a limit.
    pub fn query<K, V>(&self, pairs: impl IntoIterator<Item = (K, V)>) -> Result<Query, ScimError>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let (request, filter) = parse_pairs(pairs, self.limits(), |raw| self.filter(raw))?;
        Query::new(self, request, filter)
    }

    /// Parses the body of a `.search` request.
    ///
    /// The body has no byte limit here. Bound it in the transport.
    ///
    /// # Errors
    ///
    /// Returns an error when the body is not a valid SearchRequest message or
    /// exceeds a limit.
    pub fn search(&self, body: impl AsRef<[u8]>) -> Result<Query, ScimError> {
        let (request, filter) = parse_body(body.as_ref(), self.limits(), |raw| self.filter(raw))?;
        Query::new(self, request, filter)
    }

    /// Parses query pairs like [`Self::query`] and keeps a malformed filter as
    /// data.
    ///
    /// # Errors
    ///
    /// Returns an error when any other parameter is malformed or exceeds a
    /// limit.
    pub fn query_tolerant<K, V>(
        &self,
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> Result<TolerantQuery, ScimError>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let (request, filter) = parse_pairs(pairs, self.limits(), |raw| {
            Ok(InvalidFilter::parse(raw, self.limits()))
        })?;
        self.tolerant_query(request, filter)
    }

    /// Parses a `.search` body like [`Self::search`] and keeps a malformed
    /// filter as data.
    ///
    /// # Errors
    ///
    /// Returns an error when any other field is malformed or exceeds a limit.
    pub fn search_tolerant(&self, body: impl AsRef<[u8]>) -> Result<TolerantQuery, ScimError> {
        let (request, filter) = parse_body(body.as_ref(), self.limits(), |raw| {
            Ok(InvalidFilter::parse(raw, self.limits()))
        })?;
        self.tolerant_query(request, filter)
    }

    fn tolerant_query(
        &self,
        request: SearchRequest,
        filter: Option<Result<Filter, InvalidFilter>>,
    ) -> Result<TolerantQuery, ScimError> {
        let (filter, invalid_filter) = match filter {
            None => (None, None),
            Some(Ok(filter)) => (Some(filter), None),
            Some(Err(invalid)) => (None, Some(invalid)),
        };
        Ok(TolerantQuery {
            query: Query::new(self, request, filter)?,
            invalid_filter,
        })
    }
}

fn parse_pairs<K, V, F>(
    pairs: impl IntoIterator<Item = (K, V)>,
    limits: ScimLimits,
    parse_filter: impl Fn(&str) -> Result<F, ScimError>,
) -> Result<(SearchRequest, Option<F>), ScimError>
where
    K: AsRef<str>,
    V: AsRef<str>,
{
    let mut request = SearchRequest::default();
    let mut filter = None;
    for (key, value) in pairs {
        let value = value.as_ref();
        match key.as_ref() {
            "attributes" => {
                request.attributes = parse_list(value, ProjectionSelector::Attributes, limits)?;
            }
            "excludedAttributes" => {
                request.excluded_attributes =
                    parse_list(value, ProjectionSelector::ExcludedAttributes, limits)?;
            }
            "filter" => filter = Some(parse_filter(value)?),
            "sortBy" => request.sort_by = Some(value.to_owned()),
            "sortOrder" => request.sort_order = Some(parse_sort_order(value)?),
            "startIndex" => request.start_index = Some(parse_start_index(value)?),
            "count" => request.count = Some(parse_count(value)?),
            "cursor" => request.cursor = Some(value.to_owned()),
            _ => {}
        }
    }
    start_at_first_result(&mut request);
    request.validate_page_and_sort(limits)?;
    Ok((request, filter))
}

#[derive(serde::Deserialize)]
#[serde(rename = "SearchRequest", rename_all = "camelCase")]
struct RawSearchRequest {
    #[serde(default = "default_schemas")]
    schemas: Vec<String>,
    #[serde(default)]
    attributes: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    excluded_attributes: Vec<String>,
    filter: Option<String>,
    sort_by: Option<String>,
    sort_order: Option<String>,
    start_index: Option<Value>,
    count: Option<Value>,
    cursor: Option<String>,
}

fn default_schemas() -> Vec<String> {
    vec![SEARCH_REQUEST_SCHEMA.to_owned()]
}

fn parse_body<F>(
    body: &[u8],
    limits: ScimLimits,
    parse_filter: impl Fn(&str) -> Result<F, ScimError>,
) -> Result<(SearchRequest, Option<F>), ScimError> {
    let raw: RawSearchRequest =
        serde_json::from_slice(body).map_err(|source| JsonError::Decode {
            target: "SearchRequest".to_owned(),
            source: source.into(),
        })?;
    let filter = raw.filter.as_deref().map(parse_filter).transpose()?;
    let sort_order = raw
        .sort_order
        .as_deref()
        .map(parse_sort_order)
        .transpose()?;
    let start_index = raw
        .start_index
        .as_ref()
        .map(|value| json_integer(value, "startIndex").and_then(Pagination::normalize_start_index))
        .transpose()?;
    let count = raw
        .count
        .as_ref()
        .map(|value| json_integer(value, "count").and_then(Pagination::normalize_count))
        .transpose()?;
    let mut request = SearchRequest {
        schemas: raw.schemas,
        attributes: raw.attributes,
        excluded_attributes: raw.excluded_attributes,
        filter: None,
        sort_by: raw.sort_by,
        sort_order,
        start_index,
        count,
        cursor: raw.cursor,
    };
    start_at_first_result(&mut request);
    request.validate_with_limits(limits)?;
    Ok((request, filter))
}

fn start_at_first_result(request: &mut SearchRequest) {
    if request.count.is_some() && request.cursor.is_none() {
        request.start_index.get_or_insert(1);
    }
}

fn trimmed(paths: Vec<String>) -> Vec<String> {
    paths.iter().map(|path| path.trim().to_owned()).collect()
}

fn parse_sort_order(value: &str) -> Result<SortOrder, ScimError> {
    match value {
        "ascending" => Ok(SortOrder::Ascending),
        "descending" => Ok(SortOrder::Descending),
        _ => Err(SearchError::FieldParse {
            field: "sortOrder",
            expected: "ascending or descending",
            actual: None,
        }
        .into()),
    }
}

fn parse_start_index(value: &str) -> Result<usize, ScimError> {
    Pagination::normalize_start_index(parse_i128(value, "startIndex")?)
}

fn parse_count(value: &str) -> Result<usize, ScimError> {
    Pagination::normalize_count(parse_i128(value, "count")?)
}

fn parse_i128(value: &str, field: &str) -> Result<i128, ScimError> {
    value.parse().map_err(|_| {
        SearchError::FieldParse {
            field: match field {
                "startIndex" => "startIndex",
                "count" => "count",
                _ => "pagination",
            },
            expected: "integer",
            actual: None,
        }
        .into()
    })
}

fn json_integer(value: &serde_json::Value, field: &'static str) -> Result<i128, ScimError> {
    let serde_json::Value::Number(number) = value else {
        return Err(SearchError::FieldParse {
            field,
            expected: "integer",
            actual: Some(JsonValueKind::of(value)),
        }
        .into());
    };
    if let Some(value) = number.as_i64() {
        return Ok(i128::from(value));
    }
    if let Some(value) = number.as_u64() {
        return Ok(i128::from(value));
    }
    Err(SearchError::FieldParse {
        field,
        expected: "integer",
        actual: Some(JsonValueKind::Number),
    }
    .into())
}
