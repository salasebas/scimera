//! SCIM SearchRequest.

use serde::Deserialize;

use crate::v2::{
    error::{JsonError, JsonValueKind, ProjectionSelector, SearchError},
    resource::schemas::validate_message_schema,
    search::pagination::PageFields,
    Filter, InvalidFilter, MaybeFilter, PageRequest, Pagination, PaginationMethod, Projection,
    ScimError, ScimLimits, SortOrder, SortSpec, SEARCH_REQUEST_SCHEMA,
};

/// Standard SCIM SearchRequest body.
///
/// The [`serde::Deserialize`] implementation reports semantic failures through
/// serde's text-only error channel. Use [`SearchRequest::from_json_str`],
/// [`SearchRequest::from_json_slice`], or [`SearchRequest::from_json_value`]
/// when callers need a structured [`ScimError`].
///
/// Parsing accepts a body without `schemas` and fills in the SearchRequest URN,
/// because the `/.search` route already identifies the operation. A wrong,
/// extra, or empty `schemas` fails validation.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    /// SearchRequest schema URN.
    #[serde(default = "default_search_request_schemas")]
    pub schemas: Vec<String>,
    /// Requested attributes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<String>,
    /// Excluded attributes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded_attributes: Vec<String>,
    /// Parsed SCIM filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
    /// Sort path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Sort order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<SortOrder>,
    /// One-based start index.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_index: Option<usize>,
    /// Requested count, before the provider's maximum applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// Opaque RFC 9865 cursor, unchecked until `page` resolves it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl SearchRequest {
    /// Parses and validates a SearchRequest from a JSON string while preserving semantic errors.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        let raw = serde_json::from_str(input).map_err(search_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    /// Parses and validates SearchRequest JSON bytes while preserving semantic errors.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        let raw = serde_json::from_slice(input).map_err(search_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    /// Parses and validates a SearchRequest JSON value while preserving semantic errors.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        let raw = serde_json::from_value(value).map_err(search_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    fn from_raw(raw: RawSearchRequest, limits: ScimLimits) -> Result<Self, ScimError> {
        let filter = raw
            .filter
            .as_deref()
            .map(|value| Filter::parse_with_limits(value, limits))
            .transpose()?;
        let sort_order = raw
            .sort_order
            .as_deref()
            .map(parse_sort_order)
            .transpose()?;
        let start_index = raw
            .start_index
            .as_ref()
            .map(|value| {
                json_integer(value, "startIndex").and_then(Pagination::normalize_start_index)
            })
            .transpose()?;
        let count = raw
            .count
            .as_ref()
            .map(|value| json_integer(value, "count").and_then(Pagination::normalize_count))
            .transpose()?;
        let request = Self {
            schemas: raw.schemas,
            attributes: raw.attributes,
            excluded_attributes: raw.excluded_attributes,
            filter,
            sort_by: raw.sort_by,
            sort_order,
            start_index,
            count,
            cursor: raw.cursor,
        };
        request.validate_with_limits(limits)?;
        Ok(request)
    }

    /// Serializes this SearchRequest to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this SearchRequest to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Validates protocol-level SearchRequest invariants.
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_with_limits(ScimLimits::default())
    }

    /// Validates protocol-level SearchRequest invariants with explicit limits.
    pub fn validate_with_limits(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, SEARCH_REQUEST_SCHEMA, "SearchRequest")?;
        crate::v2::projection::parser::validate_projection_list(
            &self.attributes,
            ProjectionSelector::Attributes,
            limits,
        )?;
        crate::v2::projection::parser::validate_projection_list(
            &self.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )?;
        crate::v2::projection::parser::reject_conflicting_selectors(
            &self.attributes,
            &self.excluded_attributes,
        )?;
        self.sort_spec()?;
        Ok(())
    }

    /// Returns the page for a provider that supports only `startIndex`.
    ///
    /// Ignores `cursor`. A missing `count` becomes `default_count`, and the
    /// result never exceeds [`ScimLimits::max_search_results`].
    #[must_use]
    pub fn index_page(&self, default_count: usize, limits: ScimLimits) -> Pagination {
        self.page_fields().index_page(default_count, limits)
    }

    /// Returns the page for a provider that supports cursors.
    ///
    /// `default_method` applies when the request has neither `startIndex` nor
    /// `cursor`. A missing `count` becomes `default_count`, and the result never
    /// exceeds [`ScimLimits::max_search_results`]. To check that `count` stays
    /// the same between cursor pages, compare the `count` field. It holds the
    /// requested value before this reduction, with a negative value read as `0`.
    ///
    /// # Errors
    ///
    /// Returns `invalidCursor` when `cursor` has characters that RFC 9865 does
    /// not allow, or when it comes with `startIndex`.
    pub fn page(
        &self,
        default_method: PaginationMethod,
        default_count: usize,
        limits: ScimLimits,
    ) -> Result<PageRequest<'_>, ScimError> {
        self.page_fields()
            .page(default_method, default_count, limits)
    }

    /// Rejects a `count` above the maximum page size.
    ///
    /// Call this before [`Self::index_page`] or [`Self::page`] to refuse such a
    /// request. Without it, those methods reduce `count` to the maximum.
    ///
    /// # Errors
    ///
    /// Returns `invalidCount` when `count` exceeds
    /// [`ScimLimits::max_search_results`].
    pub fn reject_excess_count(&self, limits: ScimLimits) -> Result<(), ScimError> {
        self.page_fields().reject_excess_count(limits)
    }

    fn page_fields(&self) -> PageFields<'_> {
        PageFields {
            start_index: self.start_index,
            count: self.count,
            cursor: self.cursor.as_deref(),
        }
    }

    /// Returns a projection built from SearchRequest attributes.
    pub fn projection(&self) -> Result<Projection, ScimError> {
        self.projection_with_limits(ScimLimits::default())
    }

    /// Returns a projection built from SearchRequest attributes using explicit limits.
    pub fn projection_with_limits(&self, limits: ScimLimits) -> Result<Projection, ScimError> {
        projection_from_lists(&self.attributes, &self.excluded_attributes, limits)
    }

    /// Returns a parsed sort directive when `sortBy` is present.
    pub fn sort_spec(&self) -> Result<Option<SortSpec>, ScimError> {
        SortSpec::from_options(self.sort_by.as_deref(), self.sort_order)
    }
}

impl Default for SearchRequest {
    fn default() -> Self {
        Self {
            schemas: default_search_request_schemas(),
            attributes: Vec::new(),
            excluded_attributes: Vec::new(),
            filter: None,
            sort_by: None,
            sort_order: None,
            start_index: None,
            count: None,
            cursor: None,
        }
    }
}

impl<'de> serde::Deserialize<'de> for SearchRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = SerdeSearchRequest::deserialize(deserializer)?;
        Ok(Self {
            schemas: raw.schemas,
            attributes: raw.attributes,
            excluded_attributes: raw.excluded_attributes,
            filter: raw.filter,
            sort_by: raw.sort_by,
            sort_order: raw.sort_order,
            start_index: raw.start_index,
            count: raw.count,
            cursor: raw.cursor,
        })
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SerdeSearchRequest {
    #[serde(default = "default_search_request_schemas")]
    schemas: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    attributes: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    excluded_attributes: Vec<String>,
    filter: Option<Filter>,
    sort_by: Option<String>,
    sort_order: Option<SortOrder>,
    #[serde(default, deserialize_with = "deserialize_start_index")]
    start_index: Option<usize>,
    #[serde(default, deserialize_with = "deserialize_count")]
    count: Option<usize>,
    cursor: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSearchRequest {
    #[serde(default = "default_search_request_schemas")]
    schemas: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    attributes: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    excluded_attributes: Vec<String>,
    filter: Option<String>,
    sort_by: Option<String>,
    sort_order: Option<String>,
    start_index: Option<serde_json::Value>,
    count: Option<serde_json::Value>,
    cursor: Option<String>,
}

/// SearchRequest variant that captures malformed filters.
#[derive(Debug)]
pub struct TolerantSearchRequest {
    /// SearchRequest schema URN.
    pub schemas: Vec<String>,
    /// Requested attributes.
    pub attributes: Vec<String>,
    /// Excluded attributes.
    pub excluded_attributes: Vec<String>,
    /// Parsed or captured SCIM filter.
    pub filter: Option<MaybeFilter>,
    /// Sort path.
    pub sort_by: Option<String>,
    /// Sort order.
    pub sort_order: Option<SortOrder>,
    /// One-based start index.
    pub start_index: Option<usize>,
    /// Requested count, before the provider's maximum applies.
    pub count: Option<usize>,
    /// Opaque RFC 9865 cursor, unchecked until `page` resolves it.
    pub cursor: Option<String>,
}

impl TolerantSearchRequest {
    /// Validates protocol-level SearchRequest invariants without rejecting an
    /// invalid filter captured in [`MaybeFilter`].
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_with_limits(ScimLimits::default())
    }

    /// Validates protocol-level SearchRequest invariants with explicit limits
    /// without rejecting an invalid filter captured in [`MaybeFilter`].
    pub fn validate_with_limits(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, SEARCH_REQUEST_SCHEMA, "SearchRequest")?;
        crate::v2::projection::parser::validate_projection_list(
            &self.attributes,
            ProjectionSelector::Attributes,
            limits,
        )?;
        crate::v2::projection::parser::validate_projection_list(
            &self.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )?;
        crate::v2::projection::parser::reject_conflicting_selectors(
            &self.attributes,
            &self.excluded_attributes,
        )?;
        self.sort_spec()?;
        Ok(())
    }

    /// Converts this tolerant request into the strict request shape.
    pub fn into_strict(self) -> Result<SearchRequest, InvalidFilter> {
        SearchRequest::try_from(self)
    }

    /// Returns the page for a provider that supports only `startIndex`.
    ///
    /// Ignores `cursor`. A missing `count` becomes `default_count`, and the
    /// result never exceeds [`ScimLimits::max_search_results`].
    #[must_use]
    pub fn index_page(&self, default_count: usize, limits: ScimLimits) -> Pagination {
        self.page_fields().index_page(default_count, limits)
    }

    /// Returns the page for a provider that supports cursors.
    ///
    /// `default_method` applies when the request has neither `startIndex` nor
    /// `cursor`. A missing `count` becomes `default_count`, and the result never
    /// exceeds [`ScimLimits::max_search_results`]. To check that `count` stays
    /// the same between cursor pages, compare the `count` field. It holds the
    /// requested value before this reduction, with a negative value read as `0`.
    ///
    /// # Errors
    ///
    /// Returns `invalidCursor` when `cursor` has characters that RFC 9865 does
    /// not allow, or when it comes with `startIndex`.
    pub fn page(
        &self,
        default_method: PaginationMethod,
        default_count: usize,
        limits: ScimLimits,
    ) -> Result<PageRequest<'_>, ScimError> {
        self.page_fields()
            .page(default_method, default_count, limits)
    }

    /// Rejects a `count` above the maximum page size.
    ///
    /// Call this before [`Self::index_page`] or [`Self::page`] to refuse such a
    /// request. Without it, those methods reduce `count` to the maximum.
    ///
    /// # Errors
    ///
    /// Returns `invalidCount` when `count` exceeds
    /// [`ScimLimits::max_search_results`].
    pub fn reject_excess_count(&self, limits: ScimLimits) -> Result<(), ScimError> {
        self.page_fields().reject_excess_count(limits)
    }

    fn page_fields(&self) -> PageFields<'_> {
        PageFields {
            start_index: self.start_index,
            count: self.count,
            cursor: self.cursor.as_deref(),
        }
    }

    /// Returns a projection built from SearchRequest attributes.
    pub fn projection(&self) -> Result<Projection, ScimError> {
        self.projection_with_limits(ScimLimits::default())
    }

    /// Returns a projection built from SearchRequest attributes using explicit limits.
    pub fn projection_with_limits(&self, limits: ScimLimits) -> Result<Projection, ScimError> {
        projection_from_lists(&self.attributes, &self.excluded_attributes, limits)
    }

    /// Returns a parsed sort directive when `sortBy` is present.
    pub fn sort_spec(&self) -> Result<Option<SortSpec>, ScimError> {
        SortSpec::from_options(self.sort_by.as_deref(), self.sort_order)
    }
}

impl Default for TolerantSearchRequest {
    fn default() -> Self {
        Self {
            schemas: default_search_request_schemas(),
            attributes: Vec::new(),
            excluded_attributes: Vec::new(),
            filter: None,
            sort_by: None,
            sort_order: None,
            start_index: None,
            count: None,
            cursor: None,
        }
    }
}

impl<'de> serde::Deserialize<'de> for TolerantSearchRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = RawTolerantSearchRequest::deserialize(deserializer)?;
        Ok(Self {
            schemas: raw.schemas,
            attributes: raw.attributes,
            excluded_attributes: raw.excluded_attributes,
            filter: raw.filter,
            sort_by: raw.sort_by,
            sort_order: raw.sort_order,
            start_index: raw.start_index,
            count: raw.count,
            cursor: raw.cursor,
        })
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTolerantSearchRequest {
    #[serde(default = "default_search_request_schemas")]
    schemas: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    attributes: Vec<String>,
    #[serde(
        default,
        deserialize_with = "crate::v2::projection::parser::deserialize_path_list"
    )]
    excluded_attributes: Vec<String>,
    filter: Option<MaybeFilter>,
    sort_by: Option<String>,
    sort_order: Option<SortOrder>,
    #[serde(default, deserialize_with = "deserialize_start_index")]
    start_index: Option<usize>,
    #[serde(default, deserialize_with = "deserialize_count")]
    count: Option<usize>,
    cursor: Option<String>,
}

impl TryFrom<TolerantSearchRequest> for SearchRequest {
    type Error = InvalidFilter;

    fn try_from(request: TolerantSearchRequest) -> Result<Self, Self::Error> {
        let filter = match request.filter {
            None => None,
            Some(MaybeFilter::Valid(filter)) => Some(filter),
            Some(MaybeFilter::Invalid(error)) => return Err(error),
        };
        Ok(Self {
            schemas: request.schemas,
            attributes: request.attributes,
            excluded_attributes: request.excluded_attributes,
            filter,
            sort_by: request.sort_by,
            sort_order: request.sort_order,
            start_index: request.start_index,
            count: request.count,
            cursor: request.cursor,
        })
    }
}

fn default_search_request_schemas() -> Vec<String> {
    vec![SEARCH_REQUEST_SCHEMA.to_owned()]
}

fn search_json_error(source: serde_json::Error) -> ScimError {
    JsonError::Decode {
        target: "SearchRequest".to_owned(),
        source: source.into(),
    }
    .into()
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

fn projection_from_lists(
    attributes: &[String],
    excluded_attributes: &[String],
    limits: ScimLimits,
) -> Result<Projection, ScimError> {
    let attributes = (!attributes.is_empty()).then(|| attributes.join(","));
    let excluded_attributes =
        (!excluded_attributes.is_empty()).then(|| excluded_attributes.join(","));
    Projection::from_query_with_limits(
        attributes.as_deref(),
        excluded_attributes.as_deref(),
        limits,
    )
}

fn deserialize_start_index<'de, D>(deserializer: D) -> Result<Option<usize>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    value
        .map(|value| json_integer(&value, "startIndex").and_then(Pagination::normalize_start_index))
        .transpose()
        .map_err(serde::de::Error::custom)
}

fn deserialize_count<'de, D>(deserializer: D) -> Result<Option<usize>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    value
        .map(|value| json_integer(&value, "count").and_then(Pagination::normalize_count))
        .transpose()
        .map_err(serde::de::Error::custom)
}

fn json_integer(value: &serde_json::Value, field: &str) -> Result<i128, ScimError> {
    let serde_json::Value::Number(number) = value else {
        return Err(SearchError::FieldParse {
            field: match field {
                "startIndex" => "startIndex",
                "count" => "count",
                _ => "pagination",
            },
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
        field: match field {
            "startIndex" => "startIndex",
            "count" => "count",
            _ => "pagination",
        },
        expected: "integer",
        actual: Some(JsonValueKind::of(value)),
    }
    .into())
}
