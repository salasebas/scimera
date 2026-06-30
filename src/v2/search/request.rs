//! SCIM SearchRequest.

use crate::v2::{
    resource::schemas::validate_message_schema, Filter, InvalidFilter, MaybeFilter, Pagination,
    Projection, ScimError, ScimLimits, SortOrder, SortSpec, SEARCH_REQUEST_SCHEMA,
};

/// Standard SCIM SearchRequest body.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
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
}

impl SearchRequest {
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
        validate_pagination_fields(self.start_index, self.count, limits.max_search_results)?;
        Ok(())
    }

    /// Returns a validated pagination helper when either pagination field is present.
    pub fn pagination(&self, default_count: usize) -> Result<Option<Pagination>, ScimError> {
        self.pagination_with_max_count(default_count, default_count)
    }

    /// Returns a validated pagination helper using an explicit maximum count.
    pub fn pagination_with_max_count(
        &self,
        default_count: usize,
        max_count: usize,
    ) -> Result<Option<Pagination>, ScimError> {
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
        Projection::from_query(
            (!self.attributes.is_empty())
                .then(|| self.attributes.join(","))
                .as_deref(),
            (!self.excluded_attributes.is_empty())
                .then(|| self.excluded_attributes.join(","))
                .as_deref(),
        )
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
        }
    }
}

/// SearchRequest variant that captures malformed filters.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TolerantSearchRequest {
    /// SearchRequest schema URN.
    #[serde(default = "default_search_request_schemas")]
    pub schemas: Vec<String>,
    /// Requested attributes.
    #[serde(default)]
    pub attributes: Vec<String>,
    /// Excluded attributes.
    #[serde(default)]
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
        validate_pagination_fields(self.start_index, self.count, limits.max_search_results)?;
        Ok(())
    }

    /// Converts this tolerant request into the strict request shape.
    pub fn into_strict(self) -> Result<SearchRequest, InvalidFilter> {
        SearchRequest::try_from(self)
    }

    /// Returns a validated pagination helper when either pagination field is present.
    pub fn pagination(&self, default_count: usize) -> Result<Option<Pagination>, ScimError> {
        self.pagination_with_max_count(default_count, default_count)
    }

    /// Returns a validated pagination helper using an explicit maximum count.
    pub fn pagination_with_max_count(
        &self,
        default_count: usize,
        max_count: usize,
    ) -> Result<Option<Pagination>, ScimError> {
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
        Projection::from_query(
            (!self.attributes.is_empty())
                .then(|| self.attributes.join(","))
                .as_deref(),
            (!self.excluded_attributes.is_empty())
                .then(|| self.excluded_attributes.join(","))
                .as_deref(),
        )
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
        }
    }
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
        })
    }
}

fn default_search_request_schemas() -> Vec<String> {
    vec![SEARCH_REQUEST_SCHEMA.to_owned()]
}

fn validate_pagination_fields(
    start_index: Option<usize>,
    count: Option<usize>,
    max_count: usize,
) -> Result<(), ScimError> {
    if start_index.is_none() && count.is_none() {
        return Ok(());
    }
    Pagination::with_max_count(start_index.unwrap_or(1), count.unwrap_or(0), max_count)?;
    Ok(())
}
