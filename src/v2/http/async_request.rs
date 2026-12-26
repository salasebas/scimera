//! RFC 9967 asynchronous request metadata helpers.

use std::collections::HashSet;

use http::{HeaderMap, HeaderName, HeaderValue};

use crate::v2::{
    error::{HttpError, HttpField, HttpHeader, HttpOrigin, HttpPhase},
    ScimError,
};

const RESPOND_ASYNC_PREFERENCE: &str = "respond-async";

/// Parsed RFC 9967 asynchronous request preferences.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct ScimAsyncPreference {
    /// Whether `Prefer: respond-async` was requested.
    pub respond_async: bool,
    /// Optional RFC 7240 `wait` preference in seconds.
    pub wait: Option<u64>,
    /// Unknown preferences preserved for adapter policy decisions.
    pub extensions: Vec<String>,
}

impl ScimAsyncPreference {
    /// Parses a possibly absent `Prefer` header value.
    pub fn parse(value: Option<&str>) -> Result<Self, ScimError> {
        let Some(value) = value else {
            return Ok(Self::default());
        };
        HeaderValue::from_str(value).map_err(|source| HttpError::HeaderValue {
            header: HttpHeader::Prefer,
            phase: HttpPhase::Parse,
            origin: HttpOrigin::Request,
            source,
        })?;
        Ok(parse_prefer_value(value))
    }

    /// Parses all `Prefer` header values from an HTTP header map.
    pub fn from_headers(headers: &HeaderMap) -> Result<Self, ScimError> {
        let mut combined = String::new();
        for value in headers.get_all("prefer") {
            let value = value.to_str().map_err(|source| HttpError::HeaderToStr {
                header: HttpHeader::Prefer,
                phase: HttpPhase::Parse,
                origin: HttpOrigin::Request,
                source,
            })?;
            if !combined.is_empty() {
                combined.push_str(", ");
            }
            combined.push_str(value);
        }
        Ok(parse_prefer_value(&combined))
    }
}

/// Metadata for an RFC 9967 202 Accepted asynchronous response.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ScimAsyncAcceptedResponse {
    /// HTTP status. Must be 202 Accepted.
    pub status: http::StatusCode,
    /// Transaction id for the `Set-Txn` header and later SET `txn` claim.
    pub transaction_id: String,
    /// Location where completion can be retrieved or the normal SCIM resource location.
    pub location: String,
}

impl ScimAsyncAcceptedResponse {
    /// Creates validated 202 Accepted asynchronous response metadata.
    pub fn new(
        transaction_id: impl Into<String>,
        location: impl Into<String>,
    ) -> Result<Self, ScimError> {
        let response = Self {
            status: http::StatusCode::ACCEPTED,
            transaction_id: transaction_id.into(),
            location: location.into(),
        };
        response.validate()?;
        Ok(response)
    }

    /// Validates the accepted async response metadata.
    pub fn validate(&self) -> Result<(), ScimError> {
        if self.status != http::StatusCode::ACCEPTED {
            return Err(HttpError::InvalidField {
                field: HttpField::AsyncStatus,
                phase: HttpPhase::Validate,
                origin: HttpOrigin::Output,
            }
            .into());
        }
        validate_header_value(
            HttpHeader::SetTxn,
            HttpField::TransactionId,
            HttpOrigin::Output,
            HttpPhase::Validate,
            &self.transaction_id,
        )?;
        validate_header_value(
            HttpHeader::Location,
            HttpField::Location,
            HttpOrigin::Output,
            HttpPhase::Validate,
            &self.location,
        )?;
        Ok(())
    }

    /// Returns the response body. RFC 9967 requires no body for 202 async responses.
    #[must_use]
    pub const fn body(&self) -> &'static [u8] {
        b""
    }

    /// Builds the RFC 9967 HTTP response headers.
    pub fn headers(&self) -> Result<HeaderMap, ScimError> {
        self.validate()?;
        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("set-txn"),
            header_value(
                HttpHeader::SetTxn,
                HttpOrigin::Output,
                HttpPhase::Emit,
                &self.transaction_id,
            )?,
        );
        headers.insert(
            HeaderName::from_static("preference-applied"),
            HeaderValue::from_static(RESPOND_ASYNC_PREFERENCE),
        );
        headers.insert(
            http::header::LOCATION,
            header_value(
                HttpHeader::Location,
                HttpOrigin::Output,
                HttpPhase::Emit,
                &self.location,
            )?,
        );
        Ok(headers)
    }
}

/// Builds the RFC 9967 async Bulk operation transaction id.
pub fn bulk_async_transaction_id(
    transaction_id: &str,
    operation_index: usize,
) -> Result<String, ScimError> {
    validate_header_value(
        HttpHeader::SetTxn,
        HttpField::TransactionId,
        HttpOrigin::Output,
        HttpPhase::Build,
        transaction_id,
    )?;
    let operation_transaction_id = format!("{transaction_id}:{operation_index}");
    validate_header_value(
        HttpHeader::SetTxn,
        HttpField::TransactionId,
        HttpOrigin::Output,
        HttpPhase::Build,
        &operation_transaction_id,
    )?;
    Ok(operation_transaction_id)
}

fn parse_prefer_value(value: &str) -> ScimAsyncPreference {
    let mut preference = ScimAsyncPreference::default();
    let mut seen = HashSet::new();
    for item in preference_items(value) {
        let token = item
            .split_once(';')
            .map_or(item, |(token, _)| token)
            .trim_ascii();
        let (name, value) = token.split_once('=').map_or((token, ""), |(name, value)| {
            (name.trim_ascii(), value.trim_ascii())
        });
        if !seen.insert(name.to_ascii_lowercase()) {
            continue;
        }
        if name.eq_ignore_ascii_case(RESPOND_ASYNC_PREFERENCE) {
            preference.respond_async = matches!(value, "" | "\"\"");
        } else if name.eq_ignore_ascii_case("wait") {
            if value.bytes().all(|byte| byte.is_ascii_digit()) {
                preference.wait = value.parse().ok();
            }
        } else {
            preference.extensions.push(item.to_owned());
        }
    }
    preference
}

fn preference_items(value: &str) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    let mut escaped = false;
    value
        .split(move |ch| {
            if escaped {
                escaped = false;
            } else if quoted && ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = !quoted;
            } else if ch == ',' && !quoted {
                return true;
            }
            false
        })
        .map(str::trim_ascii)
        .filter(|item| !item.is_empty())
}

fn validate_header_value(
    header: HttpHeader,
    field: HttpField,
    origin: HttpOrigin,
    phase: HttpPhase,
    value: &str,
) -> Result<(), ScimError> {
    if value.trim().is_empty() {
        return Err(HttpError::InvalidField {
            field,
            phase,
            origin,
        }
        .into());
    }
    header_value(header, origin, phase, value).map(|_| ())
}

fn header_value(
    header: HttpHeader,
    origin: HttpOrigin,
    phase: HttpPhase,
    value: &str,
) -> Result<HeaderValue, ScimError> {
    HeaderValue::from_str(value)
        .map_err(|source| HttpError::HeaderValue {
            header,
            phase,
            origin,
            source,
        })
        .map_err(ScimError::from)
}
