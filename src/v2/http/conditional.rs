//! Conditional request helpers for ETag-based SCIM operations.

use super::request::ScimHttpMethod;

use crate::v2::{
    error::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase},
    ETag, ScimError,
};

/// Decision produced by evaluating HTTP conditional request headers.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ConditionalRequestDecision {
    /// Continue processing the request.
    Proceed,
    /// Reject the request because the precondition failed.
    PreconditionFailed,
    /// Return not modified for a conditional read.
    NotModified,
}

impl ConditionalRequestDecision {
    /// Returns the HTTP status associated with a non-proceed decision.
    #[must_use]
    pub fn status(self) -> Option<http::StatusCode> {
        match self {
            Self::Proceed => None,
            Self::PreconditionFailed => Some(http::StatusCode::PRECONDITION_FAILED),
            Self::NotModified => Some(http::StatusCode::NOT_MODIFIED),
        }
    }
}

/// Evaluates `If-Match` and `If-None-Match` values against the current ETag.
///
/// Adapters pass header values as strings. This helper does not read HTTP
/// requests directly and does not execute updates or deletes.
pub fn evaluate_conditional_headers(
    method: ScimHttpMethod,
    if_match: Option<&str>,
    if_none_match: Option<&str>,
    current: Option<&ETag>,
) -> Result<ConditionalRequestDecision, ScimError> {
    if let Some(value) = if_match {
        let tags = parse_conditional_tags(HttpHeader::IfMatch, value)?;
        if !tags.iter().any(|tag| tag.matches_if_match(current)) {
            return Ok(ConditionalRequestDecision::PreconditionFailed);
        }
    }

    if let Some(value) = if_none_match {
        let tags = parse_conditional_tags(HttpHeader::IfNoneMatch, value)?;
        if tags.iter().any(|tag| tag.matches_if_none_match(current)) {
            return Ok(if_none_match_decision(method));
        }
    }

    Ok(ConditionalRequestDecision::Proceed)
}

const fn if_none_match_decision(method: ScimHttpMethod) -> ConditionalRequestDecision {
    match method {
        ScimHttpMethod::Get | ScimHttpMethod::Head => ConditionalRequestDecision::NotModified,
        ScimHttpMethod::Post
        | ScimHttpMethod::Put
        | ScimHttpMethod::Patch
        | ScimHttpMethod::Delete => ConditionalRequestDecision::PreconditionFailed,
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum ConditionalTag {
    Any,
    Entity(ETag),
}

impl ConditionalTag {
    fn matches_if_match(&self, current: Option<&ETag>) -> bool {
        match (self, current) {
            (Self::Any, Some(_)) => true,
            (Self::Entity(expected), Some(current)) => strong_match(expected, current),
            (Self::Any | Self::Entity(_), None) => false,
        }
    }

    fn matches_if_none_match(&self, current: Option<&ETag>) -> bool {
        match (self, current) {
            (Self::Any, Some(_)) => true,
            (Self::Entity(expected), Some(current)) => weak_match(expected, current),
            (Self::Any | Self::Entity(_), None) => false,
        }
    }
}

fn strong_match(expected: &ETag, current: &ETag) -> bool {
    !expected.is_weak() && !current.is_weak() && expected.value() == current.value()
}

fn weak_match(expected: &ETag, current: &ETag) -> bool {
    expected.value() == current.value()
}

fn parse_conditional_tags(
    header: HttpHeader,
    value: &str,
) -> Result<Vec<ConditionalTag>, ScimError> {
    let mut tags = Vec::new();
    for item in value.split(',') {
        let item = trim_ows(item);
        if item.is_empty() {
            continue;
        }
        if item == "*" {
            tags.push(ConditionalTag::Any);
        } else {
            tags.push(ConditionalTag::Entity(ETag::parse(item)?));
        }
    }
    if tags.is_empty() {
        return Err(HttpError::InvalidField {
            field: HttpField::ConditionalHeader(header),
            phase: HttpPhase::Validate,
            origin: HttpOrigin::Request,
        }
        .into());
    }
    Ok(tags)
}

fn trim_ows(input: &str) -> &str {
    input.trim_matches(|character| matches!(character, ' ' | '\t'))
}
