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
///     http::{ConditionalHeaders, ConditionalRequestDecision, CurrentResource, ScimHttpMethod},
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
///     headers.evaluate(ScimHttpMethod::Put, CurrentResource::Tagged(&current))?,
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

/// Resource state at the time the adapter checks the preconditions.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum CurrentResource<'a> {
    /// No current representation exists.
    Missing,
    /// The resource exists without an ETag.
    Untagged,
    /// The resource exists with this ETag.
    Tagged(&'a ETag),
}

/// Comparison policy for `If-Match` only.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum IfMatchPolicy {
    /// Require two identical strong tags (RFC 7232 §3.1).
    #[default]
    Strong,
    /// Also accept two identical weak tags for SCIM compatibility.
    /// This departs from RFC 7232 §3.1 and can miss concurrent changes
    /// when different revisions share a weak tag.
    AllowIdenticalWeak,
}

impl ConditionalHeaders<'_> {
    /// Checks `If-Match` with strong comparison and `If-None-Match` with weak comparison.
    ///
    /// Bound header sizes before calling. Check and write in one storage transaction.
    ///
    /// # Errors
    ///
    /// Returns HTTP 400 for malformed headers, including a wildcard in a list.
    pub fn evaluate(
        &self,
        method: ScimHttpMethod,
        current: CurrentResource<'_>,
    ) -> Result<ConditionalRequestDecision, ScimError> {
        self.evaluate_with_policy(method, current, IfMatchPolicy::Strong)
    }

    /// Checks the same preconditions as [`Self::evaluate`] with a chosen `If-Match` policy.
    /// A standalone `*` tests existence even when the resource has no ETag.
    ///
    /// # Errors
    ///
    /// Returns HTTP 400 for malformed headers, including a wildcard in a list.
    pub fn evaluate_with_policy(
        &self,
        method: ScimHttpMethod,
        current: CurrentResource<'_>,
        policy: IfMatchPolicy,
    ) -> Result<ConditionalRequestDecision, ScimError> {
        let if_match = self
            .if_match
            .map(|value| {
                matches_header(HttpHeader::IfMatch, value, current, |expected, actual| {
                    expected == actual
                        && (!actual.is_weak() || policy == IfMatchPolicy::AllowIdenticalWeak)
                })
            })
            .transpose()?;
        let if_none_match = self
            .if_none_match
            .map(|value| {
                matches_header(
                    HttpHeader::IfNoneMatch,
                    value,
                    current,
                    |expected, actual| expected.value() == actual.value(),
                )
            })
            .transpose()?;

        if if_match == Some(false) {
            return Ok(ConditionalRequestDecision::PreconditionFailed);
        }
        if if_none_match == Some(true) {
            return Ok(if_none_match_decision(method));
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

fn matches_header(
    header: HttpHeader,
    value: &str,
    current: CurrentResource<'_>,
    compare: impl Fn(&ETag, &ETag) -> bool,
) -> Result<bool, ScimError> {
    if trim_ows(value) == "*" {
        return Ok(current != CurrentResource::Missing);
    }

    let mut quoted = false;
    let items = value.split(|ch| {
        if ch == '"' {
            quoted = !quoted;
        }
        ch == ',' && !quoted
    });
    let mut matched = false;
    let mut has_tag = false;
    for item in items.map(trim_ows).filter(|item| !item.is_empty()) {
        let expected = ETag::parse(item)?;
        has_tag = true;
        if let CurrentResource::Tagged(actual) = current {
            matched |= compare(&expected, actual);
        }
    }
    if !has_tag {
        return Err(HttpError::InvalidField {
            field: HttpField::ConditionalHeader(header),
            phase: HttpPhase::Validate,
            origin: HttpOrigin::Request,
        }
        .into());
    }
    Ok(matched)
}

fn trim_ows(input: &str) -> &str {
    input.trim_matches(|character| matches!(character, ' ' | '\t'))
}
