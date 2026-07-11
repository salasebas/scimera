//! SCIM GET query helpers.

use crate::v2::{
    search::pagination::{invalid_cursor, validate_optional_cursor},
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
                "attributes" => query.attributes = parse_path_list(value, limits)?,
                "excludedAttributes" => {
                    query.excluded_attributes = parse_path_list(value, limits)?;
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
        )
    }

    /// Returns a parsed sort directive when `sortBy` is present.
    pub fn sort_spec(&self) -> Result<Option<SortSpec>, ScimError> {
        SortSpec::from_options(self.sort_by.as_deref(), self.sort_order)
    }
}

/// Parsed query parameters that capture malformed filters.
#[derive(Debug, Clone, Default, PartialEq)]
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
                "attributes" => query.attributes = parse_path_list(value, limits)?,
                "excludedAttributes" => {
                    query.excluded_attributes = parse_path_list(value, limits)?;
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

fn parse_path_list(value: &str, limits: ScimLimits) -> Result<Vec<String>, ScimError> {
    let mut paths = Vec::new();
    for item in value.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if paths.len() == limits.max_projection_paths {
            return Err(ScimError::too_many("projection path limit exceeded"));
        }
        paths.push(item.to_owned());
    }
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
        _ => Err(ScimError::invalid_value(format!(
            "unsupported sortOrder: {value}"
        ))),
    }
}

fn parse_start_index(value: &str) -> Result<usize, ScimError> {
    Pagination::normalize_start_index(parse_i128(value, "startIndex")?)
}

fn parse_count(value: &str) -> Result<usize, ScimError> {
    Pagination::normalize_count(parse_i128(value, "count")?)
}

fn parse_i128(value: &str, field: &str) -> Result<i128, ScimError> {
    value
        .parse()
        .map_err(|_| ScimError::invalid_value(format!("{field} must be an integer")))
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
