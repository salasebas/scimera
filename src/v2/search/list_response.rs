//! SCIM ListResponse.

use crate::v2::{
    error::SearchError, resource::schemas::validate_message_schema,
    search::pagination::validate_optional_cursor, PageCursors, ScimError,
};

/// Standard SCIM ListResponse.
///
/// A server gets one from [`Query::index_response`](crate::v2::Query::index_response) or
/// [`Query::cursor_response`](crate::v2::Query::cursor_response). A client decodes one
/// with [`decode_unvalidated`](crate::v2::decode_unvalidated) and then calls
/// [`Self::validate`].
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(try_from = "RawListResponse<T>")]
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

#[derive(serde::Deserialize)]
#[serde(
    rename = "ListResponse",
    rename_all = "camelCase",
    bound(deserialize = "T: serde::Deserialize<'de>")
)]
struct RawListResponse<T> {
    schemas: Vec<String>,
    total_results: Option<usize>,
    start_index: Option<usize>,
    #[serde(default, deserialize_with = "present")]
    items_per_page: Option<usize>,
    #[serde(rename = "Resources", default, deserialize_with = "present")]
    resources: Option<Vec<T>>,
    next_cursor: Option<String>,
    previous_cursor: Option<String>,
}

fn present<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

impl<T> TryFrom<RawListResponse<T>> for ListResponse<T> {
    type Error = &'static str;

    fn try_from(raw: RawListResponse<T>) -> Result<Self, Self::Error> {
        let resources = match raw.resources {
            Some(resources) => resources,
            None if raw.total_results == Some(0) => Vec::new(),
            None => return Err("missing field `Resources`"),
        };
        Ok(Self {
            schemas: raw.schemas,
            total_results: raw.total_results,
            start_index: raw.start_index,
            items_per_page: raw.items_per_page.unwrap_or(resources.len()),
            resources,
            next_cursor: raw.next_cursor,
            previous_cursor: raw.previous_cursor,
        })
    }
}

impl<T> ListResponse<T> {
    /// Creates a response that holds every result.
    pub(crate) fn complete(resources: Vec<T>) -> Self {
        Self {
            total_results: Some(resources.len()),
            start_index: Some(1),
            ..Self::untotaled(resources)
        }
    }

    pub(super) fn index_page(
        resources: Vec<T>,
        total_results: usize,
        start_index: usize,
    ) -> Result<Self, ScimError> {
        validate_range(resources.len(), start_index, Some(total_results))?;
        Ok(Self {
            total_results: Some(total_results),
            start_index: Some(start_index),
            ..Self::untotaled(resources)
        })
    }

    pub(super) fn cursor_page(resources: Vec<T>, cursors: PageCursors) -> Result<Self, ScimError> {
        validate_range(resources.len(), 1, cursors.total_results)?;
        validate_response_cursors(cursors.next.as_deref(), cursors.previous.as_deref())?;
        Ok(Self {
            total_results: cursors.total_results,
            next_cursor: cursors.next,
            previous_cursor: cursors.previous,
            ..Self::untotaled(resources)
        })
    }

    fn untotaled(resources: Vec<T>) -> Self {
        Self {
            schemas: vec![crate::v2::LIST_RESPONSE_SCHEMA.to_owned()],
            total_results: None,
            start_index: None,
            items_per_page: resources.len(),
            resources,
            next_cursor: None,
            previous_cursor: None,
        }
    }

    /// Checks the pagination shape of a received response.
    ///
    /// A final cursor page can omit both cursors and the start index.
    /// The service determines whether another page exists.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid schema, inconsistent counts or indices,
    /// or invalid cursor values.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(
            &self.schemas,
            crate::v2::LIST_RESPONSE_SCHEMA,
            "ListResponse",
        )
        .map_err(|_| list_invariant("invalid ListResponse schema"))?;
        if self.items_per_page != self.resources.len() {
            return Err(list_invariant(
                "itemsPerPage does not match Resources length",
            ));
        }
        validate_response_cursors(self.next_cursor.as_deref(), self.previous_cursor.as_deref())?;
        if self.previous_cursor.is_some() && self.start_index == Some(1) {
            return Err(list_invariant("previousCursor appears on the first page"));
        }
        if self.start_index.is_some()
            && self.total_results.is_none()
            && self.next_cursor.is_none()
            && self.previous_cursor.is_none()
        {
            return Err(list_invariant("index page requires totalResults"));
        }
        validate_range(
            self.resources.len(),
            self.start_index.unwrap_or(1),
            self.total_results,
        )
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

fn validate_response_cursors(next: Option<&str>, previous: Option<&str>) -> Result<(), ScimError> {
    if next == Some("") {
        return Err(list_invariant("nextCursor must not be empty"));
    }
    validate_optional_cursor(next).map_err(|_| list_invariant("invalid next cursor output"))?;
    validate_optional_cursor(previous).map_err(|_| list_invariant("invalid previous cursor output"))
}

fn validate_range(len: usize, start: usize, total: Option<usize>) -> Result<(), ScimError> {
    let offset = start
        .checked_sub(1)
        .ok_or_else(|| list_invariant("startIndex must be positive"))?;
    if total.is_some_and(|total| len > total.saturating_sub(offset)) {
        return Err(list_invariant("page extends beyond totalResults"));
    }
    Ok(())
}

fn list_invariant(diagnostic: impl Into<String>) -> ScimError {
    SearchError::OutputInvariant {
        diagnostic: diagnostic.into(),
    }
    .into()
}
