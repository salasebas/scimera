//! SCIM GET query helpers.

use crate::v2::{
    error::{JsonError, JsonValueKind, ProjectionError, ProjectionSelector, SearchError},
    search::pagination::validate_optional_cursor,
    Filter, InvalidFilter, MaybeFilter, Pagination, Projection, ScimError, ScimLimits, SortOrder,
    SortSpec,
};

/// Parsed query parameters for SCIM list endpoints.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListQuery {
    /// Requested projection attributes.
    pub attributes: Vec<String>,
    /// Requested excluded attributes.
    pub excluded_attributes: Vec<String>,
    /// Optional parsed filter.
    pub filter: Option<Filter>,
    /// Optional sort path.
    pub sort_by: Option<String>,
    /// Optional sort order.
    pub sort_order: Option<SortOrder>,
    /// One-based start index.
    pub start_index: Option<usize>,
    /// Requested count.
    pub count: Option<usize>,
    /// Opaque cursor token for RFC 9865 cursor pagination.
    pub cursor: Option<String>,
}

impl ListQuery {
    /// Parses a JSON list query while preserving structured semantic errors.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        let raw = serde_json::from_str(input).map_err(query_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    /// Parses JSON list-query bytes while preserving structured semantic errors.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        let raw = serde_json::from_slice(input).map_err(query_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    /// Parses a JSON list-query value while preserving structured semantic errors.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        let raw = serde_json::from_value(value).map_err(query_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    fn from_raw(raw: RawListQuery, limits: ScimLimits) -> Result<Self, ScimError> {
        crate::v2::projection::parser::validate_projection_list(
            &raw.attributes,
            ProjectionSelector::Attributes,
            limits,
        )?;
        crate::v2::projection::parser::validate_projection_list(
            &raw.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )?;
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
        let mut query = Self {
            attributes: raw.attributes,
            excluded_attributes: raw.excluded_attributes,
            filter,
            sort_by: raw.sort_by,
            sort_order,
            start_index,
            count,
            cursor: raw.cursor,
        };
        normalize_start_index_when_index_paginating(
            &mut query.start_index,
            query.count,
            query.cursor.as_deref(),
        );
        validate_pagination_fields(
            query.start_index,
            query.count,
            query.cursor.as_deref(),
            limits.max_search_results,
        )?;
        query.sort_spec()?;
        Ok(query)
    }

    /// Parses a query object from key/value pairs.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ScimError> {
        Self::from_pairs_with_limits(pairs, ScimLimits::default())
    }

    /// Parses a query object from key/value pairs with explicit protocol limits.
    pub fn from_pairs_with_limits<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        let mut query = Self::default();
        for (key, value) in pairs {
            match key {
                "attributes" => {
                    query.attributes =
                        parse_path_list(value, ProjectionSelector::Attributes, limits)?;
                }
                "excludedAttributes" => {
                    query.excluded_attributes =
                        parse_path_list(value, ProjectionSelector::ExcludedAttributes, limits)?;
                }
                "filter" => query.filter = Some(Filter::parse_with_limits(value, limits)?),
                "sortBy" => query.sort_by = Some(value.to_owned()),
                "sortOrder" => {
                    query.sort_order = Some(parse_sort_order(value)?);
                }
                "startIndex" => {
                    query.start_index = Some(parse_start_index(value)?);
                }
                "count" => {
                    query.count = Some(parse_count(value)?);
                }
                "cursor" => query.cursor = Some(value.to_owned()),
                _ => {}
            }
        }
        normalize_start_index_when_index_paginating(
            &mut query.start_index,
            query.count,
            query.cursor.as_deref(),
        );
        validate_pagination_fields(
            query.start_index,
            query.count,
            query.cursor.as_deref(),
            limits.max_search_results,
        )?;
        query.sort_spec()?;
        Ok(query)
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

    /// Returns a projection built from query attributes.
    pub fn projection(&self) -> Result<Projection, ScimError> {
        self.projection_with_limits(ScimLimits::default())
    }

    /// Returns a projection built from query attributes using explicit limits.
    pub fn projection_with_limits(&self, limits: ScimLimits) -> Result<Projection, ScimError> {
        projection_from_lists(&self.attributes, &self.excluded_attributes, limits)
    }

    /// Validates projection controls using strict SCIM request semantics.
    pub fn validate_strict_projection(&self) -> Result<(), ScimError> {
        crate::v2::projection::parser::validate_strict_projection_lists(
            &self.attributes,
            &self.excluded_attributes,
        )?;
        let limits = ScimLimits::default();
        crate::v2::projection::parser::validate_projection_list(
            &self.attributes,
            ProjectionSelector::Attributes,
            limits,
        )?;
        crate::v2::projection::parser::validate_projection_list(
            &self.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )
    }

    /// Returns a parsed sort directive when `sortBy` is present.
    pub fn sort_spec(&self) -> Result<Option<SortSpec>, ScimError> {
        SortSpec::from_options(self.sort_by.as_deref(), self.sort_order)
    }
}

/// Parsed query parameters that capture malformed filters.
#[derive(Debug, Default)]
pub struct TolerantListQuery {
    /// Requested projection attributes.
    pub attributes: Vec<String>,
    /// Requested excluded attributes.
    pub excluded_attributes: Vec<String>,
    /// Optional parsed or captured filter.
    pub filter: Option<MaybeFilter>,
    /// Optional sort path.
    pub sort_by: Option<String>,
    /// Optional sort order.
    pub sort_order: Option<SortOrder>,
    /// One-based start index.
    pub start_index: Option<usize>,
    /// Requested count.
    pub count: Option<usize>,
    /// Opaque cursor token for RFC 9865 cursor pagination.
    pub cursor: Option<String>,
}

impl TolerantListQuery {
    /// Parses a JSON list query while retaining malformed filters as data.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        let raw = serde_json::from_str(input).map_err(query_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    /// Parses JSON list-query bytes while retaining malformed filters as data.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        let raw = serde_json::from_slice(input).map_err(query_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    /// Parses a JSON list-query value while retaining malformed filters as data.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        let raw = serde_json::from_value(value).map_err(query_json_error)?;
        Self::from_raw(raw, ScimLimits::default())
    }

    fn from_raw(raw: RawListQuery, limits: ScimLimits) -> Result<Self, ScimError> {
        crate::v2::projection::parser::validate_projection_list(
            &raw.attributes,
            ProjectionSelector::Attributes,
            limits,
        )?;
        crate::v2::projection::parser::validate_projection_list(
            &raw.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )?;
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
        let mut query = Self {
            attributes: raw.attributes,
            excluded_attributes: raw.excluded_attributes,
            filter: raw
                .filter
                .as_deref()
                .map(|value| MaybeFilter::parse_with_limits(value, limits)),
            sort_by: raw.sort_by,
            sort_order,
            start_index,
            count,
            cursor: raw.cursor,
        };
        normalize_start_index_when_index_paginating(
            &mut query.start_index,
            query.count,
            query.cursor.as_deref(),
        );
        validate_pagination_fields(
            query.start_index,
            query.count,
            query.cursor.as_deref(),
            limits.max_search_results,
        )?;
        query.sort_spec()?;
        Ok(query)
    }

    /// Parses a query object from key/value pairs, keeping invalid filters as data.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ScimError> {
        Self::from_pairs_with_limits(pairs, ScimLimits::default())
    }

    /// Parses a query object from key/value pairs with explicit protocol limits.
    pub fn from_pairs_with_limits<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        let mut query = Self::default();
        for (key, value) in pairs {
            match key {
                "attributes" => {
                    query.attributes =
                        parse_path_list(value, ProjectionSelector::Attributes, limits)?;
                }
                "excludedAttributes" => {
                    query.excluded_attributes =
                        parse_path_list(value, ProjectionSelector::ExcludedAttributes, limits)?;
                }
                "filter" => query.filter = Some(MaybeFilter::parse_with_limits(value, limits)),
                "sortBy" => query.sort_by = Some(value.to_owned()),
                "sortOrder" => {
                    query.sort_order = Some(parse_sort_order(value)?);
                }
                "startIndex" => {
                    query.start_index = Some(parse_start_index(value)?);
                }
                "count" => {
                    query.count = Some(parse_count(value)?);
                }
                "cursor" => query.cursor = Some(value.to_owned()),
                _ => {}
            }
        }
        normalize_start_index_when_index_paginating(
            &mut query.start_index,
            query.count,
            query.cursor.as_deref(),
        );
        validate_pagination_fields(
            query.start_index,
            query.count,
            query.cursor.as_deref(),
            limits.max_search_results,
        )?;
        query.sort_spec()?;
        Ok(query)
    }

    /// Converts this tolerant query into the strict query shape.
    pub fn into_strict(self) -> Result<ListQuery, InvalidFilter> {
        ListQuery::try_from(self)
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

    /// Returns a projection built from query attributes.
    pub fn projection(&self) -> Result<Projection, ScimError> {
        self.projection_with_limits(ScimLimits::default())
    }

    /// Returns a projection built from query attributes using explicit limits.
    pub fn projection_with_limits(&self, limits: ScimLimits) -> Result<Projection, ScimError> {
        projection_from_lists(&self.attributes, &self.excluded_attributes, limits)
    }

    /// Validates projection controls using strict SCIM request semantics.
    pub fn validate_strict_projection(&self) -> Result<(), ScimError> {
        crate::v2::projection::parser::validate_strict_projection_lists(
            &self.attributes,
            &self.excluded_attributes,
        )?;
        let limits = ScimLimits::default();
        crate::v2::projection::parser::validate_projection_list(
            &self.attributes,
            ProjectionSelector::Attributes,
            limits,
        )?;
        crate::v2::projection::parser::validate_projection_list(
            &self.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )
    }

    /// Returns a parsed sort directive when `sortBy` is present.
    pub fn sort_spec(&self) -> Result<Option<SortSpec>, ScimError> {
        SortSpec::from_options(self.sort_by.as_deref(), self.sort_order)
    }
}

impl TryFrom<TolerantListQuery> for ListQuery {
    type Error = InvalidFilter;

    fn try_from(query: TolerantListQuery) -> Result<Self, Self::Error> {
        let filter = match query.filter {
            None => None,
            Some(MaybeFilter::Valid(filter)) => Some(filter),
            Some(MaybeFilter::Invalid(error)) => return Err(error),
        };
        Ok(Self {
            attributes: query.attributes,
            excluded_attributes: query.excluded_attributes,
            filter,
            sort_by: query.sort_by,
            sort_order: query.sort_order,
            start_index: query.start_index,
            count: query.count,
            cursor: query.cursor,
        })
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawListQuery {
    #[serde(default)]
    attributes: Vec<String>,
    #[serde(default)]
    excluded_attributes: Vec<String>,
    filter: Option<String>,
    sort_by: Option<String>,
    sort_order: Option<String>,
    start_index: Option<serde_json::Value>,
    count: Option<serde_json::Value>,
    cursor: Option<String>,
}

fn query_json_error(source: serde_json::Error) -> ScimError {
    JsonError::Decode {
        target: "ListQuery".to_owned(),
        source: source.into(),
    }
    .into()
}

fn parse_path_list(
    value: &str,
    selector: ProjectionSelector,
    limits: ScimLimits,
) -> Result<Vec<String>, ScimError> {
    let mut paths = Vec::new();
    for item in value.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if paths.len() == limits.max_projection_paths {
            return Err(ProjectionError::LimitExceeded {
                actual: paths.len() + 1,
                maximum: limits.max_projection_paths,
            }
            .into());
        }
        paths.push(item.to_owned());
    }
    crate::v2::projection::parser::validate_projection_list(&paths, selector, limits)?;
    Ok(paths)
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

fn normalize_start_index_when_index_paginating(
    start_index: &mut Option<usize>,
    count: Option<usize>,
    cursor: Option<&str>,
) {
    if start_index.is_none() && count.is_some() && cursor.is_none() {
        *start_index = Some(1);
    }
}

fn validate_pagination_fields(
    start_index: Option<usize>,
    count: Option<usize>,
    cursor: Option<&str>,
    max_count: usize,
) -> Result<(), ScimError> {
    validate_optional_cursor(cursor)?;
    if cursor.is_some() && start_index.is_some() {
        return Err(SearchError::InvalidCursor.into());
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
