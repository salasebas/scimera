//! SCIM ListResponse.

use crate::v2::{resource::schemas::validate_message_schema, Pagination, ScimError};

/// Standard SCIM ListResponse.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ListResponse<T> {
    /// ListResponse schema URN.
    pub schemas: Vec<String>,
    /// Total result count.
    #[serde(rename = "totalResults")]
    pub total_results: usize,
    /// One-based start index.
    #[serde(rename = "startIndex")]
    pub start_index: usize,
    /// Items in this page.
    #[serde(rename = "itemsPerPage")]
    pub items_per_page: usize,
    /// Page resources.
    #[serde(rename = "Resources")]
    pub resources: Vec<T>,
}

impl<T> ListResponse<T> {
    /// Creates a response for the provided resources.
    #[must_use]
    pub fn new(resources: Vec<T>) -> Self {
        let items_per_page = resources.len();
        Self {
            schemas: vec![crate::v2::LIST_RESPONSE_SCHEMA.to_owned()],
            total_results: items_per_page,
            start_index: 1,
            items_per_page,
            resources,
        }
    }

    /// Creates a validated ListResponse page.
    pub fn page(
        resources: Vec<T>,
        total_results: usize,
        start_index: usize,
    ) -> Result<Self, ScimError> {
        let items_per_page = resources.len();
        Pagination::new(start_index, items_per_page)?;
        validate_total_consistency(items_per_page, total_results)?;
        Ok(Self {
            schemas: vec![crate::v2::LIST_RESPONSE_SCHEMA.to_owned()],
            total_results,
            start_index,
            items_per_page,
            resources,
        })
    }

    /// Validates protocol-level ListResponse pagination shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(
            &self.schemas,
            crate::v2::LIST_RESPONSE_SCHEMA,
            "ListResponse",
        )?;
        Pagination::new(self.start_index, self.items_per_page)?;
        if self.items_per_page != self.resources.len() {
            return Err(ScimError::invalid_value(
                "itemsPerPage must match Resources length",
            ));
        }
        validate_total_consistency(self.resources.len(), self.total_results)?;
        Ok(())
    }

    /// Sets total result count.
    #[must_use]
    pub fn total_results(mut self, total_results: usize) -> Self {
        self.total_results = total_results;
        self
    }

    /// Sets one-based start index.
    #[must_use]
    pub fn start_index(mut self, start_index: usize) -> Self {
        self.start_index = start_index;
        self
    }

    /// Sets items per page.
    #[must_use]
    pub fn items_per_page(mut self, items_per_page: usize) -> Self {
        self.items_per_page = items_per_page;
        self
    }
}

fn validate_total_consistency(resources_len: usize, total_results: usize) -> Result<(), ScimError> {
    if resources_len > 0 && resources_len > total_results {
        return Err(ScimError::invalid_value(
            "Resources length cannot exceed totalResults",
        ));
    }
    Ok(())
}
