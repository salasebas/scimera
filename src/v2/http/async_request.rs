//! RFC 9967 asynchronous request metadata helpers.

use http::{HeaderMap, HeaderName, HeaderValue};

use crate::v2::ScimError;

/// HTTP `Prefer` header name.
pub const PREFER_HEADER: &str = "Prefer";

/// HTTP `Preference-Applied` header name.
pub const PREFERENCE_APPLIED_HEADER: &str = "Preference-Applied";

/// HTTP `Set-Txn` header name.
pub const SET_TXN_HEADER: &str = "Set-Txn";

/// RFC 9967 asynchronous request preference value.
pub const RESPOND_ASYNC_PREFERENCE: &str = "respond-async";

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
        parse_prefer_value(value)
    }

    /// Parses one typed `Prefer` header value.
    pub fn from_header_value(value: &HeaderValue) -> Result<Self, ScimError> {
        let value = value
            .to_str()
            .map_err(|error| ScimError::invalid_value(format!("invalid Prefer header: {error}")))?;
        Self::parse(Some(value))
    }

    /// Parses all `Prefer` header values from an HTTP header map.
    pub fn from_headers(headers: &HeaderMap) -> Result<Self, ScimError> {
        let mut preference = Self::default();
        for value in headers.get_all(HeaderName::from_static("prefer")) {
            preference.merge(Self::from_header_value(value)?);
        }
        Ok(preference)
    }

    /// Returns true when asynchronous processing was requested.
    #[must_use]
    pub const fn is_async_requested(&self) -> bool {
        self.respond_async
    }

    fn merge(&mut self, other: Self) {
        self.respond_async |= other.respond_async;
        if let Some(wait) = other.wait {
            self.wait = Some(wait);
        }
        self.extensions.extend(other.extensions);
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
            return Err(ScimError::invalid_value(
                "async accepted response status must be 202",
            ));
        }
        validate_header_value(SET_TXN_HEADER, &self.transaction_id)?;
        validate_header_value("Location", &self.location)?;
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
            header_value(SET_TXN_HEADER, &self.transaction_id)?,
        );
        headers.insert(
            HeaderName::from_static("preference-applied"),
            HeaderValue::from_static(RESPOND_ASYNC_PREFERENCE),
        );
        headers.insert(
            http::header::LOCATION,
            header_value("Location", &self.location)?,
        );
        Ok(headers)
    }
}

/// Builds the RFC 9967 async Bulk operation transaction id.
pub fn bulk_async_transaction_id(
    transaction_id: &str,
    operation_index: usize,
) -> Result<String, ScimError> {
    validate_header_value(SET_TXN_HEADER, transaction_id)?;
    let operation_transaction_id = format!("{transaction_id}:{operation_index}");
    validate_header_value(SET_TXN_HEADER, &operation_transaction_id)?;
    Ok(operation_transaction_id)
}

fn parse_prefer_value(value: &str) -> Result<ScimAsyncPreference, ScimError> {
    HeaderValue::from_str(value)
        .map_err(|error| ScimError::invalid_value(format!("invalid Prefer header: {error}")))?;

    let mut preference = ScimAsyncPreference::default();
    for item in value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
    {
        let preference_value = item.split(';').next().unwrap_or_default().trim();
        let (name, value) = preference_value
            .split_once('=')
            .map_or((preference_value, None), |(name, value)| {
                (name.trim(), Some(value.trim()))
            });

        if name.eq_ignore_ascii_case(RESPOND_ASYNC_PREFERENCE) {
            preference.respond_async = true;
        } else if name.eq_ignore_ascii_case("wait") {
            preference.wait = Some(parse_wait_preference(value)?);
        } else {
            preference.extensions.push(item.to_owned());
        }
    }
    Ok(preference)
}

fn parse_wait_preference(value: Option<&str>) -> Result<u64, ScimError> {
    let value = value.ok_or_else(|| ScimError::invalid_value("Prefer wait requires seconds"))?;
    if value.is_empty() || value.bytes().any(|byte| !byte.is_ascii_digit()) {
        return Err(ScimError::invalid_value(
            "Prefer wait must be a non-negative integer",
        ));
    }
    value
        .parse::<u64>()
        .map_err(|error| ScimError::invalid_value(format!("invalid Prefer wait value: {error}")))
}

fn validate_header_value(name: &str, value: &str) -> Result<(), ScimError> {
    if value.trim().is_empty() {
        return Err(ScimError::invalid_value(format!(
            "{name} must not be empty"
        )));
    }
    header_value(name, value).map(|_| ())
}

fn header_value(name: &str, value: &str) -> Result<HeaderValue, ScimError> {
    HeaderValue::from_str(value)
        .map_err(|error| ScimError::invalid_value(format!("invalid {name} header: {error}")))
}
