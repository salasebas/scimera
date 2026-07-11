//! SCIM SearchRequest.

use serde::Deserialize;

use crate::v2::{
    resource::schemas::validate_message_schema,
    search::pagination::{invalid_cursor, validate_optional_cursor},
    Filter, InvalidFilter, MaybeFilter, Pagination, Projection, ScimError, ScimLimits, SortOrder,
    SortSpec, SEARCH_REQUEST_SCHEMA,
};

/// Standard SCIM SearchRequest body.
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
    /// Requested count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// Opaque cursor token for RFC 9865 cursor pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl SearchRequest {
    /// Parses a SearchRequest from a JSON string without running protocol validation.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a SearchRequest from JSON bytes without running protocol validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a SearchRequest from a JSON value without running protocol validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_value(value)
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
        crate::v2::projection::parser::validate_strict_projection_lists(
            &self.attributes,
            &self.excluded_attributes,
        )?;
        validate_pagination_fields(
            self.start_index,
            self.count,
            self.cursor.as_deref(),
            limits.max_search_results,
        )?;
        self.sort_spec()?;
        Ok(())
    }

    /// Returns a validated pagination helper when either pagination field is present.
    pub fn pagination(&self, default_count: usize) -> Result<Option<Pagination>, ScimError> {
        self.pagination_with_max_count(default_count, ScimLimits::default().max_search_results)
    }

    /// Returns a validated pagination helper using an explicit maximum count.
    pub fn pagination_with_max_count(
        &self,
        default_count: usize,
        max_count: usize,
    ) -> Result<Option<Pagination>, ScimError> {
        validate_pagination_fields(
            self.start_index,
            self.count,
            self.cursor.as_deref(),
            max_count,
        )?;
        if self.cursor.is_some() {
            return Ok(None);
        }
        if self.start_index.is_none() && self.count.is_none() {
            return Ok(None);
        }
        Pagination::with_max_count(
            self.start_index.unwrap_or(1),
            self.count.unwrap_or(default_count),
            max_count,
        )
        .map(Some)
    }

    /// Returns a validated pagination helper using [`ScimLimits`].
    pub fn pagination_with_limits(
        &self,
        default_count: usize,
        limits: ScimLimits,
    ) -> Result<Option<Pagination>, ScimError> {
        self.pagination_with_max_count(default_count, limits.max_search_results)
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
        let raw = RawSearchRequest::deserialize(deserializer)?;
        Ok(Self {
            schemas: raw.schemas,
            attributes: raw.attributes,
            excluded_attributes: raw.excluded_attributes,
            filter: raw.filter,
            sort_by: raw.sort_by,
            sort_order: raw.sort_order,
            start_index: normalized_start_index(raw.start_index, raw.count, raw.cursor.as_deref()),
            count: raw.count,
            cursor: raw.cursor,
        })
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSearchRequest {
    #[serde(default = "default_search_request_schemas")]
    schemas: Vec<String>,
    #[serde(default)]
    attributes: Vec<String>,
    #[serde(default)]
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

/// SearchRequest variant that captures malformed filters.
#[derive(Debug, Clone, PartialEq)]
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
    /// Requested count.
    pub count: Option<usize>,
    /// Opaque cursor token for RFC 9865 cursor pagination.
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
        crate::v2::projection::parser::validate_strict_projection_lists(
            &self.attributes,
            &self.excluded_attributes,
        )?;
        validate_pagination_fields(
            self.start_index,
            self.count,
            self.cursor.as_deref(),
            limits.max_search_results,
        )?;
        self.sort_spec()?;
        Ok(())
    }

    /// Converts this tolerant request into the strict request shape.
    pub fn into_strict(self) -> Result<SearchRequest, InvalidFilter> {
        SearchRequest::try_from(self)
    }

    /// Returns a validated pagination helper when either pagination field is present.
    pub fn pagination(&self, default_count: usize) -> Result<Option<Pagination>, ScimError> {
        self.pagination_with_max_count(default_count, ScimLimits::default().max_search_results)
    }

    /// Returns a validated pagination helper using an explicit maximum count.
    pub fn pagination_with_max_count(
        &self,
        default_count: usize,
        max_count: usize,
    ) -> Result<Option<Pagination>, ScimError> {
        validate_pagination_fields(
            self.start_index,
            self.count,
            self.cursor.as_deref(),
            max_count,
        )?;
        if self.cursor.is_some() {
            return Ok(None);
        }
        if self.start_index.is_none() && self.count.is_none() {
            return Ok(None);
        }
        Pagination::with_max_count(
            self.start_index.unwrap_or(1),
            self.count.unwrap_or(default_count),
            max_count,
        )
        .map(Some)
    }

    /// Returns a validated pagination helper using [`ScimLimits`].
    pub fn pagination_with_limits(
        &self,
        default_count: usize,
        limits: ScimLimits,
    ) -> Result<Option<Pagination>, ScimError> {
        self.pagination_with_max_count(default_count, limits.max_search_results)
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
            start_index: normalized_start_index(raw.start_index, raw.count, raw.cursor.as_deref()),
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
    #[serde(default)]
    attributes: Vec<String>,
    #[serde(default)]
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

fn validate_pagination_fields(
    start_index: Option<usize>,
    count: Option<usize>,
    cursor: Option<&str>,
    max_count: usize,
) -> Result<(), ScimError> {
    validate_optional_cursor(cursor)?;
    if cursor.is_some() && start_index.is_some() {
        return Err(invalid_cursor("cursor cannot be combined with startIndex"));
    }
    if cursor.is_some() && start_index.is_none() {
        if let Some(count) = count {
            Pagination::with_max_count(1, count, max_count)?;
        }
        return Ok(());
    }
    if start_index.is_none() && count.is_none() {
        return Ok(());
    }
    Pagination::with_max_count(start_index.unwrap_or(1), count.unwrap_or(0), max_count)?;
    Ok(())
}

fn normalized_start_index(
    start_index: Option<usize>,
    count: Option<usize>,
    cursor: Option<&str>,
) -> Option<usize> {
    if start_index.is_none() && count.is_some() && cursor.is_none() {
        return Some(1);
    }
    start_index
}

fn deserialize_start_index<'de, D>(deserializer: D) -> Result<Option<usize>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    value
        .map(|value| json_integer(&value, "startIndex").and_then(Pagination::normalize_start_index))
        .transpose()
        .map_err(|error: ScimError| serde::de::Error::custom(error.detail()))
}

fn deserialize_count<'de, D>(deserializer: D) -> Result<Option<usize>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    value
        .map(|value| json_integer(&value, "count").and_then(Pagination::normalize_count))
        .transpose()
        .map_err(|error: ScimError| serde::de::Error::custom(error.detail()))
}

fn json_integer(value: &serde_json::Value, field: &str) -> Result<i128, ScimError> {
    let serde_json::Value::Number(number) = value else {
        return Err(ScimError::invalid_value(format!(
            "{field} must be an integer"
        )));
    };
    if let Some(value) = number.as_i64() {
        return Ok(i128::from(value));
    }
    if let Some(value) = number.as_u64() {
        return Ok(i128::from(value));
    }
    Err(ScimError::invalid_value(format!(
        "{field} must be an integer"
    )))
}
