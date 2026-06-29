//! SCIM content type helpers.

/// Returns `application/scim+json`.
#[must_use]
pub const fn scim_json_content_type() -> &'static str {
    crate::v2::SCIM_JSON_CONTENT_TYPE
}
