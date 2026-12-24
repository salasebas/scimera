//! Conditional request helpers for ETag-based SCIM operations.

use super::request::ScimHttpMethod;

use crate::v2::{
    error::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase},
    redaction::Redacted,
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

/// Conditional request headers, as the client sent them.
///
/// ```
/// use scimera::v2::{
///     http::{ConditionalHeaders, ConditionalRequestDecision, ScimHttpMethod},
///     ETag,
/// };
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let current = ETag::strong("r2")?;
/// let headers = ConditionalHeaders {
///     if_match: Some(r#""r1""#),
///     ..ConditionalHeaders::default()
/// };
/// assert_eq!(
///     headers.evaluate(ScimHttpMethod::Put, Some(&current))?,
///     ConditionalRequestDecision::PreconditionFailed,
/// );
/// # Ok(())
/// # }
/// ```
///
/// `Debug` redacts both values.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub struct ConditionalHeaders<'a> {
    /// `If-Match` value.
    pub if_match: Option<&'a str>,
    /// `If-None-Match` value.
    pub if_none_match: Option<&'a str>,
}

impl std::fmt::Debug for ConditionalHeaders<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            if_match,
            if_none_match,
        } = self;
        formatter
            .debug_struct("ConditionalHeaders")
            .field("if_match", &if_match.map(|_| Redacted))
            .field("if_none_match", &if_none_match.map(|_| Redacted))
            .finish()
    }
}

impl ConditionalHeaders<'_> {
    /// Compares the headers with the version that the store holds.
    ///
    /// Pass `None` for `current` when the resource does not exist. This does
    /// not read or change the resource.
    ///
    /// # Errors
    ///
    /// Returns an error when a header has no valid entity tag.
    pub fn evaluate(
        &self,
        method: ScimHttpMethod,
        current: Option<&ETag>,
    ) -> Result<ConditionalRequestDecision, ScimError> {
        if let Some(value) = self.if_match {
            let tags = parse_conditional_tags(HttpHeader::IfMatch, value)?;
            if !tags.iter().any(|tag| tag.matches_if_match(current)) {
                return Ok(ConditionalRequestDecision::PreconditionFailed);
            }
        }

        if let Some(value) = self.if_none_match {
            let tags = parse_conditional_tags(HttpHeader::IfNoneMatch, value)?;
            if tags.iter().any(|tag| tag.matches_if_none_match(current)) {
                return Ok(if_none_match_decision(method));
            }
        }

        Ok(ConditionalRequestDecision::Proceed)
    }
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
