//! SCIM ListResponse.

use crate::v2::{
    error::SearchError, resource::schemas::validate_message_schema,
    search::pagination::validate_optional_cursor, Pagination, ScimError,
};

/// Standard SCIM ListResponse.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ListResponse<T> {
    /// ListResponse schema URN.
    pub schemas: Vec<String>,
    /// Total result count, if the service can estimate it.
    #[serde(rename = "totalResults", skip_serializing_if = "Option::is_none")]
    pub total_results: Option<usize>,
    /// One-based start index for index pagination responses.
    #[serde(rename = "startIndex", skip_serializing_if = "Option::is_none")]
    pub start_index: Option<usize>,
    /// Items in this page.
    #[serde(rename = "itemsPerPage")]
    pub items_per_page: usize,
    /// Page resources.
    #[serde(rename = "Resources")]
    pub resources: Vec<T>,
    /// Opaque cursor for the next page.
    #[serde(rename = "nextCursor", skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Opaque cursor for the previous page.
    #[serde(rename = "previousCursor", skip_serializing_if = "Option::is_none")]
    pub previous_cursor: Option<String>,
}

impl<T> ListResponse<T> {
    /// Creates a response for the provided resources.
    #[must_use]
    pub fn new(resources: Vec<T>) -> Self {
        let items_per_page = resources.len();
        Self {
            schemas: vec![crate::v2::LIST_RESPONSE_SCHEMA.to_owned()],
            total_results: Some(items_per_page),
            start_index: Some(1),
            items_per_page,
            resources,
            next_cursor: None,
            previous_cursor: None,
        }
    }

    /// Creates a validated ListResponse page.
    pub fn page(
        resources: Vec<T>,
        total_results: usize,
        start_index: usize,
    ) -> Result<Self, ScimError> {
        let items_per_page = resources.len();
        Pagination::new(start_index, items_per_page)
            .map_err(|_| list_invariant("invalid output pagination"))?;
        validate_total_consistency(items_per_page, Some(total_results))?;
        Ok(Self {
            schemas: vec![crate::v2::LIST_RESPONSE_SCHEMA.to_owned()],
            total_results: Some(total_results),
            start_index: Some(start_index),
            items_per_page,
            resources,
            next_cursor: None,
            previous_cursor: None,
        })
    }

    /// Validates protocol-level ListResponse pagination shape.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(
            &self.schemas,
            crate::v2::LIST_RESPONSE_SCHEMA,
            "ListResponse",
        )
        .map_err(|_| list_invariant("invalid ListResponse schema"))?;
        if let Some(start_index) = self.start_index {
            Pagination::new(start_index, self.items_per_page)
                .map_err(|_| list_invariant("invalid output pagination"))?;
        } else if !self.is_cursor_shaped() {
            return Err(list_invariant(
                "startIndex is required for index ListResponse",
            ));
        } else {
            Pagination::new(1, self.items_per_page)
                .map_err(|_| list_invariant("invalid output pagination"))?;
        }
        if self.items_per_page != self.resources.len() {
            return Err(list_invariant(
                "itemsPerPage does not match Resources length",
            ));
        }
        validate_optional_cursor(self.next_cursor.as_deref())
            .map_err(|_| list_invariant("invalid next cursor output"))?;
        validate_optional_cursor(self.previous_cursor.as_deref())
            .map_err(|_| list_invariant("invalid previous cursor output"))?;
        if self.previous_cursor.is_some() && self.start_index == Some(1) {
            return Err(list_invariant("previousCursor appears on the first page"));
        }
        validate_total_consistency(self.resources.len(), self.total_results)?;
        Ok(())
    }

    /// Sets total result count.
    #[must_use]
    pub fn total_results(mut self, total_results: usize) -> Self {
        self.total_results = Some(total_results);
        self
    }

    /// Omits total result count for cursor providers that cannot estimate it.
    #[must_use]
    pub const fn total_results_unknown(mut self) -> Self {
        self.total_results = None;
        self
    }

    /// Sets one-based start index.
    #[must_use]
    pub fn start_index(mut self, start_index: usize) -> Self {
        self.start_index = Some(start_index);
        self
    }

    /// Sets items per page.
    #[must_use]
    pub fn items_per_page(mut self, items_per_page: usize) -> Self {
        self.items_per_page = items_per_page;
        self
    }

    /// Sets the cursor for the next page.
    #[must_use]
    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    /// Sets the cursor for the previous page.
    #[must_use]
    pub fn previous_cursor(mut self, value: impl Into<String>) -> Self {
        self.previous_cursor = Some(value.into());
        self
    }

    fn is_cursor_shaped(&self) -> bool {
        self.next_cursor.is_some() || self.previous_cursor.is_some() || self.total_results.is_none()
    }
}

impl<T> ListResponse<T>
where
    T: serde::de::DeserializeOwned,
{
    /// Parses a ListResponse from a JSON string without running protocol validation.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a ListResponse from JSON bytes without running protocol validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a ListResponse from a JSON value without running protocol validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        crate::v2::resource::json::from_json_value(value)
    }
}

impl<T> ListResponse<T>
where
    T: serde::Serialize,
{
    /// Serializes this ListResponse to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this ListResponse to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }
}

fn validate_total_consistency(
    resources_len: usize,
    total_results: Option<usize>,
) -> Result<(), ScimError> {
    if let Some(total_results) = total_results {
        if resources_len > 0 && resources_len > total_results {
            return Err(list_invariant("Resources length exceeds totalResults"));
        }
    }
    Ok(())
}

fn list_invariant(diagnostic: impl Into<String>) -> ScimError {
    SearchError::OutputInvariant {
        diagnostic: diagnostic.into(),
    }
    .into()
}
