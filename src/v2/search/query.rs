//! SCIM GET query helpers.

use crate::v2::{
    Filter, InvalidFilter, MaybeFilter, Pagination, Projection, ScimError, SortOrder, SortSpec,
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
}

impl ListQuery {
    /// Parses a query object from key/value pairs.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ScimError> {
        let mut query = Self::default();
        for (key, value) in pairs {
            match key {
                "attributes" => query.attributes = parse_path_list(value),
                "excludedAttributes" => query.excluded_attributes = parse_path_list(value),
                "filter" => query.filter = Some(Filter::parse(value)?),
                "sortBy" => query.sort_by = Some(value.to_owned()),
                "sortOrder" => {
                    query.sort_order = Some(parse_sort_order(value)?);
                }
                "startIndex" => {
                    query.start_index = Some(parse_usize(value, "startIndex")?);
                }
                "count" => {
                    query.count = Some(parse_usize(value, "count")?);
                }
                _ => {}
            }
        }
        if let Some(start_index) = query.start_index {
            Pagination::new(start_index, query.count.unwrap_or(100))?;
        }
        Ok(query)
    }

    /// Returns a validated pagination helper when either pagination field is present.
    pub fn pagination(&self, default_count: usize) -> Result<Option<Pagination>, ScimError> {
        if self.start_index.is_none() && self.count.is_none() {
            return Ok(None);
        }
        Pagination::new(
            self.start_index.unwrap_or(1),
            self.count.unwrap_or(default_count),
        )
        .map(Some)
    }

    /// Returns a projection built from query attributes.
    pub fn projection(&self) -> Result<Projection, ScimError> {
        Projection::from_query(
            (!self.attributes.is_empty())
                .then(|| self.attributes.join(","))
                .as_deref(),
            (!self.excluded_attributes.is_empty())
                .then(|| self.excluded_attributes.join(","))
                .as_deref(),
        )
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
}

impl TolerantListQuery {
    /// Parses a query object from key/value pairs, keeping invalid filters as data.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ScimError> {
        let mut query = Self::default();
        for (key, value) in pairs {
            match key {
                "attributes" => query.attributes = parse_path_list(value),
                "excludedAttributes" => query.excluded_attributes = parse_path_list(value),
                "filter" => query.filter = Some(MaybeFilter::parse(value)),
                "sortBy" => query.sort_by = Some(value.to_owned()),
                "sortOrder" => {
                    query.sort_order = Some(parse_sort_order(value)?);
                }
                "startIndex" => {
                    query.start_index = Some(parse_usize(value, "startIndex")?);
                }
                "count" => {
                    query.count = Some(parse_usize(value, "count")?);
                }
                _ => {}
            }
        }
        if let Some(start_index) = query.start_index {
            Pagination::new(start_index, query.count.unwrap_or(100))?;
        }
        Ok(query)
    }

    /// Converts this tolerant query into the strict query shape.
    pub fn into_strict(self) -> Result<ListQuery, InvalidFilter> {
        ListQuery::try_from(self)
    }

    /// Returns a validated pagination helper when either pagination field is present.
    pub fn pagination(&self, default_count: usize) -> Result<Option<Pagination>, ScimError> {
        if self.start_index.is_none() && self.count.is_none() {
            return Ok(None);
        }
        Pagination::new(
            self.start_index.unwrap_or(1),
            self.count.unwrap_or(default_count),
        )
        .map(Some)
    }

    /// Returns a projection built from query attributes.
    pub fn projection(&self) -> Result<Projection, ScimError> {
        Projection::from_query(
            (!self.attributes.is_empty())
                .then(|| self.attributes.join(","))
                .as_deref(),
            (!self.excluded_attributes.is_empty())
                .then(|| self.excluded_attributes.join(","))
                .as_deref(),
        )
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
        })
    }
}

fn parse_path_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect()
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

fn parse_usize(value: &str, field: &str) -> Result<usize, ScimError> {
    value
        .parse()
        .map_err(|_| ScimError::invalid_value(format!("{field} must be a positive integer")))
}
