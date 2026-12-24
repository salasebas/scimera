//! SCIM SearchRequest.

use crate::v2::{
    error::ProjectionSelector,
    projection::parser::{validate_projection_list, validate_strict_projection_lists},
    resource::schemas::validate_message_schema,
    search::pagination::validate_page_request,
    Filter, ScimError, ScimLimits, SortOrder, SortSpec, SEARCH_REQUEST_SCHEMA,
};

/// Search request message for clients to send.
///
/// A server parses request bodies with
/// [`Scim::search`](crate::v2::Scim::search). This type does not implement
/// `Deserialize`, so a framework extractor cannot skip those checks.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    /// SearchRequest schema URN.
    pub schemas: Vec<String>,
    /// Requested attributes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<String>,
    /// Excluded attributes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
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
    /// Serializes this SearchRequest to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this SearchRequest to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Checks the message before a client sends it, with the default limits.
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_with_limits(ScimLimits::default())
    }

    pub(super) fn validate_with_limits(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, SEARCH_REQUEST_SCHEMA, "SearchRequest")?;
        validate_strict_projection_lists(&self.attributes, &self.excluded_attributes)?;
        validate_projection_list(&self.attributes, ProjectionSelector::Attributes, limits)?;
        validate_projection_list(
            &self.excluded_attributes,
            ProjectionSelector::ExcludedAttributes,
            limits,
        )?;
        self.validate_page_and_sort(limits)
    }

    pub(super) fn validate_page_and_sort(&self, limits: ScimLimits) -> Result<(), ScimError> {
        validate_page_request(
            self.start_index,
            self.count,
            self.cursor.as_deref(),
            limits.max_search_results,
        )?;
        self.sort_spec()?;
        Ok(())
    }

    pub(super) fn sort_spec(&self) -> Result<Option<SortSpec>, ScimError> {
        self.sort_by
            .as_deref()
            .map(|path| SortSpec::new(path, self.sort_order.unwrap_or(SortOrder::Ascending)))
            .transpose()
    }
}

impl Default for SearchRequest {
    fn default() -> Self {
        Self {
            schemas: vec![SEARCH_REQUEST_SCHEMA.to_owned()],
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
