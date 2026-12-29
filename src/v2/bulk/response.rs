//! SCIM BulkResponse.

use serde_json::Value;

use crate::v2::{
    error::{
        error_response::validate_status_string, BulkError, OperationContext, OperationPhase,
        SchemaError,
    },
    redaction::Redacted,
    resource::schemas::validate_message_schema,
    BulkMethod, ETag, ErrorResponse, ScimError, ScimStatus, BULK_RESPONSE_SCHEMA, ERROR_SCHEMA,
};

/// Standard SCIM BulkResponse body.
///
/// A server gets one from [`Bulk::finish`](crate::v2::Bulk::finish).
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct BulkResponse {
    /// BulkResponse schema URN.
    pub schemas: Vec<String>,
    /// Operation responses.
    #[serde(rename = "Operations")]
    pub operations: Vec<BulkOperationResponse>,
}

impl BulkResponse {
    /// Creates a BulkResponse.
    #[must_use]
    pub fn new(operations: Vec<BulkOperationResponse>) -> Self {
        Self {
            schemas: vec![BULK_RESPONSE_SCHEMA.to_owned()],
            operations,
        }
    }

    /// Serializes this BulkResponse to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this BulkResponse to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }

    /// Validates the message and each operation response.
    ///
    /// # Errors
    ///
    /// Returns a server error for a wrong schema and for every result that
    /// [`BulkOperationResponse::validate`] rejects.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_message_schema(&self.schemas, BULK_RESPONSE_SCHEMA, "BulkResponse").map_err(
            |source| BulkError::Invariant {
                source: Box::new(source),
            },
        )?;
        for (index, operation) in self.operations.iter().enumerate() {
            operation.validate_at(index)?;
        }
        Ok(())
    }
}

/// SCIM Bulk operation response.
///
/// `Debug` redacts `response`, which can hold resource data, and an
/// unsupported `method`.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkOperationResponse {
    /// Method. A failed operation echoes an unsupported request method.
    pub method: String,
    /// Optional bulk id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bulk_id: Option<String>,
    /// Optional version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Optional location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Status string.
    ///
    /// Decoding also accepts `{"code": "201"}`, the form that the RFC 7644
    /// section 3.7.2 example uses. Only the code is kept.
    #[serde(deserialize_with = "deserialize_status")]
    pub status: String,
    /// Optional response body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<Value>,
}

impl std::fmt::Debug for BulkOperationResponse {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            method,
            bulk_id,
            version,
            location,
            status,
            response,
        } = self;
        let method: &dyn std::fmt::Debug = if is_bulk_method(method) {
            method
        } else {
            &Redacted
        };
        formatter
            .debug_struct("BulkOperationResponse")
            .field("method", method)
            .field("bulk_id", bulk_id)
            .field("version", version)
            .field("location", location)
            .field("status", status)
            .field("response", &response.as_ref().map(|_| Redacted))
            .finish()
    }
}

impl BulkOperationResponse {
    /// Validates the result against RFC 7644 sections 3.7 and 3.7.3.
    ///
    /// # Errors
    ///
    /// Returns a server error when:
    ///
    /// - the method, status, or version is malformed
    /// - there is no `location`, except for a failed POST
    /// - a successful POST has no `bulkId`
    /// - a status outside 200 to 299 has no `response`
    /// - a failure has no Error body with the same status
    pub fn validate(&self) -> Result<(), ScimError> {
        self.validate_at(0)
    }

    pub(crate) fn validate_at(&self, index: usize) -> Result<(), ScimError> {
        self.check_shared()
            .and_then(|error| self.check_result(error))
            .map_err(|source| self.invalid(index, source))
    }

    /// Validates the payload of an RFC 9967 asynchronous response event.
    ///
    /// The event examples have no `location`, and a request outside Bulk has no
    /// `bulkId`. Section 2.5.1.3 says that the two statuses "typically" match.
    pub(crate) fn validate_event(&self) -> Result<(), ScimError> {
        self.check_shared()
            .map(drop)
            .map_err(|source| self.invalid(0, source))
    }

    pub(super) fn is_failure(&self) -> bool {
        self.status.parse::<u16>().is_ok_and(|status| status >= 400)
    }

    fn check_shared(&self) -> Result<Option<ErrorResponse>, ScimError> {
        validate_status_string(&self.status)?;
        if !is_bulk_method(&self.method) && (self.method.is_empty() || !self.is_failure()) {
            return Err(invalid_field("BulkResponse.Operations.method"));
        }
        if let Some(version) = &self.version {
            ETag::parse(version)?;
        }
        if !self.is_failure() {
            return Ok(None);
        }
        self.response
            .as_ref()
            .filter(|body| body.is_object())
            .and_then(|body| <ErrorResponse as serde::Deserialize>::deserialize(body).ok())
            .filter(|error| error.schemas == [ERROR_SCHEMA] && is_error_status(&error.status))
            .map(Some)
            .ok_or_else(|| invalid_field("BulkResponse.Operations.response"))
    }

    fn check_result(&self, error: Option<ErrorResponse>) -> Result<(), ScimError> {
        let post = self.method == BulkMethod::Post.as_str();
        if post && error.is_none() && self.bulk_id.as_deref().is_none_or(is_blank) {
            return Err(invalid_field("BulkResponse.Operations.bulkId"));
        }
        let unlocated = self.location.as_deref().is_none_or(is_blank);
        if unlocated && !(post && error.is_some()) {
            return Err(invalid_field("BulkResponse.Operations.location"));
        }
        let empty = self.response.as_ref().is_none_or(Value::is_null);
        if empty && !self.status.starts_with('2') {
            return Err(invalid_field("BulkResponse.Operations.response"));
        }
        if error.is_some_and(|error| error.status != self.status) {
            return Err(invalid_field("BulkResponse.Operations.response.status"));
        }
        Ok(())
    }

    fn invalid(&self, index: usize, source: ScimError) -> ScimError {
        BulkError::ResponseValidation {
            context: OperationContext::new(index, self.method.as_str())
                .with_phase(OperationPhase::ResponseValidation),
            source: Box::new(source),
        }
        .into()
    }
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn is_error_status(status: &str) -> bool {
    status.len() == 3
        && status
            .parse::<u16>()
            .is_ok_and(|status| ScimStatus::try_from(status).is_ok())
}

fn is_bulk_method(method: &str) -> bool {
    BulkMethod::from_name(method).is_some_and(|known| known.as_str() == method)
}

fn invalid_field(path: &str) -> ScimError {
    SchemaError::InvalidValue {
        path: path.to_owned(),
    }
    .into()
}

fn deserialize_status<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Status {
        Text(String),
        Object { code: String },
    }

    let (Status::Text(status) | Status::Object { code: status }) =
        serde::Deserialize::deserialize(deserializer)?;
    Ok(status)
}
