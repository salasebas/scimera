//! Decoded RFC 9967 SCIM Security Event Token payloads.
//!
//! This module models decoded JSON claims and SCIM event payloads. It does not
//! sign, verify, transport, store, or authorize Security Event Tokens.

use std::collections::BTreeMap;

use serde::{de::Error as _, ser::SerializeMap, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::v2::{
    error::{SecurityEventError, SecurityEventPayloadKind},
    redaction::{Redacted, RedactedMap},
    BulkOperationResponse, ScimError,
};

pub use crate::v2::constants::{
    SCIM_EVENT_URI_FEED_ADD, SCIM_EVENT_URI_FEED_REMOVE, SCIM_EVENT_URI_MISC_ASYNC_RESPONSE,
    SCIM_EVENT_URI_PROVISIONING_ACTIVATE, SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
    SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE, SCIM_EVENT_URI_PROVISIONING_DEACTIVATE,
    SCIM_EVENT_URI_PROVISIONING_DELETE, SCIM_EVENT_URI_PROVISIONING_PATCH_FULL,
    SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE, SCIM_EVENT_URI_PROVISIONING_PUT_FULL,
    SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE,
};

/// Decoded RFC 9967 Security Event Token claims.
///
/// The canonical `from_json_*` helpers preserve structured payload errors.
/// Direct serde deserialization is supported for compatibility, but serde's
/// text-only error channel cannot retain a nested [`SecurityEventError`].
///
/// `Debug` redacts every value in `extra` and the raw JSON in `sub_id` and `events`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct SecurityEventClaims {
    /// Unique token identifier.
    pub jti: String,
    /// Issued-at timestamp.
    pub iat: u64,
    /// Event issuer.
    pub iss: String,
    /// Event audience.
    pub aud: SecurityEventAudience,
    /// SCIM subject identifier.
    #[serde(rename = "sub_id")]
    pub sub_id: ScimSubjectId,
    /// Transaction identifier shared across related event tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub txn: Option<String>,
    /// Security event payloads keyed by event URI.
    pub events: SecurityEventMap,
    /// Additional decoded JWT claims not modeled by this crate.
    #[serde(flatten, default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for SecurityEventClaims {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            jti,
            iat,
            iss,
            aud,
            sub_id,
            txn,
            events,
            extra,
        } = self;
        formatter
            .debug_struct("SecurityEventClaims")
            .field("jti", jti)
            .field("iat", iat)
            .field("iss", iss)
            .field("aud", aud)
            .field("sub_id", sub_id)
            .field("txn", txn)
            .field("events", events)
            .field("extra", &RedactedMap(extra))
            .finish()
    }
}

impl SecurityEventClaims {
    /// Parses a JSON string and validates all claim and event invariants.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        let claims = Self::from_json_str_unvalidated(input)?;
        claims.validate()?;
        Ok(claims)
    }

    /// Parses JSON bytes and validates all claim and event invariants.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        let claims = Self::from_json_slice_unvalidated(input)?;
        claims.validate()?;
        Ok(claims)
    }

    /// Parses a JSON value and validates all claim and event invariants.
    pub fn from_json_value(value: Value) -> Result<Self, ScimError> {
        let claims = Self::from_json_value_unvalidated(value)?;
        claims.validate()?;
        Ok(claims)
    }

    /// Parses claims and typed payload DTOs without semantic validation.
    ///
    /// Unlike direct serde deserialization, this helper preserves structured
    /// [`SecurityEventError`] payload failures. Call [`Self::validate`] before
    /// trusting claim or payload semantics.
    pub fn from_json_str_unvalidated(input: &str) -> Result<Self, ScimError> {
        let raw: RawSecurityEventClaims = crate::v2::resource::json::from_json_slice_with_target(
            input.as_bytes(),
            "SecurityEventClaims",
        )?;
        Self::try_from(raw)
    }

    /// Parses claims and typed payload DTOs without semantic validation.
    ///
    /// This preserves structured payload failures; call [`Self::validate`]
    /// before trusting claim or payload semantics.
    pub fn from_json_slice_unvalidated(input: &[u8]) -> Result<Self, ScimError> {
        let raw: RawSecurityEventClaims =
            crate::v2::resource::json::from_json_slice_with_target(input, "SecurityEventClaims")?;
        Self::try_from(raw)
    }

    /// Parses claims and typed payload DTOs without semantic validation.
    ///
    /// This preserves structured payload failures; call [`Self::validate`]
    /// before trusting claim or payload semantics.
    pub fn from_json_value_unvalidated(value: Value) -> Result<Self, ScimError> {
        let raw: RawSecurityEventClaims = serde_json::from_value(value).map_err(|source| {
            crate::v2::error::JsonError::Decode {
                target: "SecurityEventClaims".to_owned(),
                source: source.into(),
            }
        })?;
        Self::try_from(raw)
    }

    /// Serializes decoded event claims to a JSON string.
    pub fn to_json_string(&self) -> Result<String, ScimError> {
        serde_json::to_string(self).map_err(|source| {
            SecurityEventError::Output {
                source: source.into(),
            }
            .into()
        })
    }

    /// Serializes decoded event claims to a JSON value.
    pub fn to_json_value(&self) -> Result<Value, ScimError> {
        serde_json::to_value(self).map_err(|source| {
            SecurityEventError::Output {
                source: source.into(),
            }
            .into()
        })
    }

    /// Validates RFC 9967 decoded claim and payload invariants.
    pub fn validate(&self) -> Result<(), ScimError> {
        validate_non_empty("jti", &self.jti)?;
        validate_non_empty("iss", &self.iss)?;
        self.aud.validate()?;
        self.sub_id.validate()?;
        if self.extra.contains_key("sub") {
            return Err(invalid_value("sub"));
        }
        if let Some(txn) = &self.txn {
            validate_non_empty("txn", txn)?;
        }
        self.events.validate()?;
        if self.events.contains_async_response()
            && !matches!(self.txn.as_deref(), Some(txn) if !txn.trim().is_empty())
        {
            return Err(invalid_value("txn"));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct RawSecurityEventClaims {
    jti: String,
    iat: u64,
    iss: String,
    aud: SecurityEventAudience,
    #[serde(rename = "sub_id")]
    sub_id: ScimSubjectId,
    txn: Option<String>,
    events: BTreeMap<String, Value>,
    #[serde(flatten, default)]
    extra: BTreeMap<String, Value>,
}

impl TryFrom<RawSecurityEventClaims> for SecurityEventClaims {
    type Error = ScimError;

    fn try_from(raw: RawSecurityEventClaims) -> Result<Self, Self::Error> {
        Ok(Self {
            jti: raw.jti,
            iat: raw.iat,
            iss: raw.iss,
            aud: raw.aud,
            sub_id: raw.sub_id,
            txn: raw.txn,
            events: SecurityEventMap::from_raw(raw.events)?,
            extra: raw.extra,
        })
    }
}

/// RFC 9967 event audience claim.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SecurityEventAudience {
    /// Single audience string.
    Single(String),
    /// Multiple audience strings.
    Multiple(Vec<String>),
}

impl SecurityEventAudience {
    /// Validates the audience claim.
    pub fn validate(&self) -> Result<(), ScimError> {
        match self {
            Self::Single(value) => validate_non_empty("aud", value),
            Self::Multiple(values) => {
                if values.is_empty() {
                    return Err(invalid_value("aud"));
                }
                for value in values {
                    validate_non_empty("aud entry", value)?;
                }
                Ok(())
            }
        }
    }
}

/// RFC 9967 `sub_id` claim for a SCIM subject.
///
/// `Debug` redacts every value in `attributes`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct ScimSubjectId {
    /// Subject identifier format. RFC 9967 defines `scim`.
    pub format: String,
    /// SCIM relative resource URI.
    pub uri: String,
    /// Optional SCIM externalId value.
    #[serde(rename = "externalId", skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Optional SCIM id value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Additional SCIM subject attributes with server/global uniqueness.
    #[serde(flatten, default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ScimSubjectId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            format,
            uri,
            external_id,
            id,
            attributes,
        } = self;
        formatter
            .debug_struct("ScimSubjectId")
            .field("format", format)
            .field("uri", uri)
            .field("external_id", external_id)
            .field("id", id)
            .field("attributes", &RedactedMap(attributes))
            .finish()
    }
}

impl ScimSubjectId {
    /// Validates the SCIM subject identifier.
    pub fn validate(&self) -> Result<(), ScimError> {
        if self.format != "scim" {
            return Err(invalid_value("sub_id.format"));
        }
        validate_non_empty("sub_id.uri", &self.uri)?;
        if let Some(external_id) = &self.external_id {
            validate_non_empty("sub_id.externalId", external_id)?;
        }
        if let Some(id) = &self.id {
            validate_non_empty("sub_id.id", id)?;
        }
        Ok(())
    }
}

/// Security event payload map keyed by event URI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SecurityEventMap(BTreeMap<String, SecurityEventPayload>);

impl SecurityEventMap {
    fn from_raw(raw: BTreeMap<String, Value>) -> Result<Self, ScimError> {
        let mut events = BTreeMap::new();
        for (uri, value) in raw {
            let payload = SecurityEventPayload::from_uri_value_unvalidated(&uri, value)?;
            events.insert(uri, payload);
        }
        Ok(Self(events))
    }

    /// Creates an empty event map.
    #[must_use]
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Inserts an event payload.
    pub fn insert(&mut self, uri: impl Into<String>, payload: SecurityEventPayload) {
        self.0.insert(uri.into(), payload);
    }

    /// Returns an event payload by URI.
    #[must_use]
    pub fn get(&self, uri: &str) -> Option<&SecurityEventPayload> {
        self.0.get(uri)
    }

    /// Returns true when the map contains no events.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the number of events in the map.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Iterates over event URI and payload pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &SecurityEventPayload)> {
        self.0.iter().map(|(uri, payload)| (uri.as_str(), payload))
    }

    /// Converts this wrapper into the underlying map.
    #[must_use]
    pub fn into_inner(self) -> BTreeMap<String, SecurityEventPayload> {
        self.0
    }

    /// Validates all event payloads.
    pub fn validate(&self) -> Result<(), ScimError> {
        if self.0.is_empty() {
            return Err(invalid_value("events"));
        }
        for (uri, payload) in &self.0 {
            payload.validate_for_uri(uri)?;
        }
        Ok(())
    }

    fn contains_async_response(&self) -> bool {
        self.0.contains_key(SCIM_EVENT_URI_MISC_ASYNC_RESPONSE)
    }
}

impl Serialize for SecurityEventMap {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (uri, payload) in &self.0 {
            map.serialize_entry(uri, payload)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for SecurityEventMap {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = BTreeMap::<String, Value>::deserialize(deserializer)?;
        Self::from_raw(raw).map_err(D::Error::custom)
    }
}

/// Decoded RFC 9967 event payload.
///
/// `Debug` redacts raw JSON, including the whole `Unknown` payload.
#[derive(Clone, PartialEq)]
pub enum SecurityEventPayload {
    /// `urn:ietf:params:scim:event:feed:add`.
    FeedAdd(EmptyEventPayload),
    /// `urn:ietf:params:scim:event:feed:remove`.
    FeedRemove(EmptyEventPayload),
    /// `urn:ietf:params:scim:event:prov:create:full`.
    ProvisioningCreateFull(Box<ProvisioningEventPayload>),
    /// `urn:ietf:params:scim:event:prov:create:notice`.
    ProvisioningCreateNotice(Box<ProvisioningEventPayload>),
    /// `urn:ietf:params:scim:event:prov:patch:full`.
    ProvisioningPatchFull(Box<ProvisioningEventPayload>),
    /// `urn:ietf:params:scim:event:prov:patch:notice`.
    ProvisioningPatchNotice(Box<ProvisioningEventPayload>),
    /// `urn:ietf:params:scim:event:prov:put:full`.
    ProvisioningPutFull(Box<ProvisioningEventPayload>),
    /// `urn:ietf:params:scim:event:prov:put:notice`.
    ProvisioningPutNotice(Box<ProvisioningEventPayload>),
    /// `urn:ietf:params:scim:event:prov:delete`.
    ProvisioningDelete(EmptyEventPayload),
    /// `urn:ietf:params:scim:event:prov:activate`.
    ProvisioningActivate(EmptyEventPayload),
    /// `urn:ietf:params:scim:event:prov:deactivate`.
    ProvisioningDeactivate(EmptyEventPayload),
    /// `urn:ietf:params:scim:event:misc:asyncresp`.
    AsyncResponse(Box<BulkOperationResponse>),
    /// Event URI not modeled by this crate.
    Unknown(Box<Value>),
}

impl std::fmt::Debug for SecurityEventPayload {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (name, payload): (&str, &dyn std::fmt::Debug) = match self {
            Self::FeedAdd(payload) => ("FeedAdd", payload),
            Self::FeedRemove(payload) => ("FeedRemove", payload),
            Self::ProvisioningCreateFull(payload) => ("ProvisioningCreateFull", payload),
            Self::ProvisioningCreateNotice(payload) => ("ProvisioningCreateNotice", payload),
            Self::ProvisioningPatchFull(payload) => ("ProvisioningPatchFull", payload),
            Self::ProvisioningPatchNotice(payload) => ("ProvisioningPatchNotice", payload),
            Self::ProvisioningPutFull(payload) => ("ProvisioningPutFull", payload),
            Self::ProvisioningPutNotice(payload) => ("ProvisioningPutNotice", payload),
            Self::ProvisioningDelete(payload) => ("ProvisioningDelete", payload),
            Self::ProvisioningActivate(payload) => ("ProvisioningActivate", payload),
            Self::ProvisioningDeactivate(payload) => ("ProvisioningDeactivate", payload),
            Self::AsyncResponse(payload) => ("AsyncResponse", payload),
            Self::Unknown(_) => ("Unknown", &Redacted),
        };
        formatter.debug_tuple(name).field(payload).finish()
    }
}

impl SecurityEventPayload {
    /// Decodes and validates an event payload from an event URI and JSON payload.
    pub fn from_uri_value(uri: &str, value: Value) -> Result<Self, ScimError> {
        let payload = Self::from_uri_value_unvalidated(uri, value)?;
        payload.validate_for_uri(uri)?;
        Ok(payload)
    }

    /// Decodes an event payload from an event URI and JSON payload without validation.
    pub fn from_uri_value_unvalidated(uri: &str, value: Value) -> Result<Self, ScimError> {
        match uri {
            SCIM_EVENT_URI_FEED_ADD => {
                decode_payload(value, SecurityEventPayloadKind::Empty).map(Self::FeedAdd)
            }
            SCIM_EVENT_URI_FEED_REMOVE => {
                decode_payload(value, SecurityEventPayloadKind::Empty).map(Self::FeedRemove)
            }
            SCIM_EVENT_URI_PROVISIONING_CREATE_FULL => {
                decode_payload(value, SecurityEventPayloadKind::Provisioning)
                    .map(|payload| Self::ProvisioningCreateFull(Box::new(payload)))
            }
            SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE => {
                decode_payload(value, SecurityEventPayloadKind::Provisioning)
                    .map(|payload| Self::ProvisioningCreateNotice(Box::new(payload)))
            }
            SCIM_EVENT_URI_PROVISIONING_PATCH_FULL => {
                decode_payload(value, SecurityEventPayloadKind::Provisioning)
                    .map(|payload| Self::ProvisioningPatchFull(Box::new(payload)))
            }
            SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE => {
                decode_payload(value, SecurityEventPayloadKind::Provisioning)
                    .map(|payload| Self::ProvisioningPatchNotice(Box::new(payload)))
            }
            SCIM_EVENT_URI_PROVISIONING_PUT_FULL => {
                decode_payload(value, SecurityEventPayloadKind::Provisioning)
                    .map(|payload| Self::ProvisioningPutFull(Box::new(payload)))
            }
            SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE => {
                decode_payload(value, SecurityEventPayloadKind::Provisioning)
                    .map(|payload| Self::ProvisioningPutNotice(Box::new(payload)))
            }
            SCIM_EVENT_URI_PROVISIONING_DELETE => {
                decode_payload(value, SecurityEventPayloadKind::Empty).map(Self::ProvisioningDelete)
            }
            SCIM_EVENT_URI_PROVISIONING_ACTIVATE => {
                decode_payload(value, SecurityEventPayloadKind::Empty)
                    .map(Self::ProvisioningActivate)
            }
            SCIM_EVENT_URI_PROVISIONING_DEACTIVATE => {
                decode_payload(value, SecurityEventPayloadKind::Empty)
                    .map(Self::ProvisioningDeactivate)
            }
            SCIM_EVENT_URI_MISC_ASYNC_RESPONSE => {
                decode_payload(value, SecurityEventPayloadKind::AsyncResponse)
                    .map(|payload| Self::AsyncResponse(Box::new(payload)))
            }
            _ if value.is_object() => Ok(Self::Unknown(Box::new(value))),
            _ => Err(invalid_value("events payload")),
        }
    }

    /// Validates the event payload against RFC 9967 shape requirements.
    pub fn validate(&self) -> Result<(), ScimError> {
        match self {
            Self::FeedAdd(payload)
            | Self::FeedRemove(payload)
            | Self::ProvisioningDelete(payload)
            | Self::ProvisioningActivate(payload)
            | Self::ProvisioningDeactivate(payload) => payload.validate_empty(),
            Self::ProvisioningCreateFull(payload)
            | Self::ProvisioningPatchFull(payload)
            | Self::ProvisioningPutFull(payload) => payload.validate_full(),
            Self::ProvisioningCreateNotice(payload)
            | Self::ProvisioningPatchNotice(payload)
            | Self::ProvisioningPutNotice(payload) => payload.validate_notice(),
            Self::AsyncResponse(payload) => payload.validate_event(),
            Self::Unknown(_) => Ok(()),
        }
    }

    /// Validates this event payload against the event URI it is paired with.
    pub fn validate_for_uri(&self, uri: &str) -> Result<(), ScimError> {
        validate_non_empty("event URI", uri)?;
        if let Self::Unknown(payload) = self {
            if is_standard_event_uri(uri) {
                return Err(invalid_value("events payload"));
            }
            return if payload.is_object() {
                Ok(())
            } else {
                Err(invalid_value("events payload"))
            };
        }

        let Some(expected) = self.expected_uri() else {
            return Err(invalid_value("events payload"));
        };
        if uri != expected {
            return Err(invalid_value("events URI"));
        }
        self.validate()
    }

    /// Returns the standard RFC 9967 event URI for typed payload variants.
    #[must_use]
    pub const fn expected_uri(&self) -> Option<&'static str> {
        match self {
            Self::FeedAdd(_) => Some(SCIM_EVENT_URI_FEED_ADD),
            Self::FeedRemove(_) => Some(SCIM_EVENT_URI_FEED_REMOVE),
            Self::ProvisioningCreateFull(_) => Some(SCIM_EVENT_URI_PROVISIONING_CREATE_FULL),
            Self::ProvisioningCreateNotice(_) => Some(SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE),
            Self::ProvisioningPatchFull(_) => Some(SCIM_EVENT_URI_PROVISIONING_PATCH_FULL),
            Self::ProvisioningPatchNotice(_) => Some(SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE),
            Self::ProvisioningPutFull(_) => Some(SCIM_EVENT_URI_PROVISIONING_PUT_FULL),
            Self::ProvisioningPutNotice(_) => Some(SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE),
            Self::ProvisioningDelete(_) => Some(SCIM_EVENT_URI_PROVISIONING_DELETE),
            Self::ProvisioningActivate(_) => Some(SCIM_EVENT_URI_PROVISIONING_ACTIVATE),
            Self::ProvisioningDeactivate(_) => Some(SCIM_EVENT_URI_PROVISIONING_DEACTIVATE),
            Self::AsyncResponse(_) => Some(SCIM_EVENT_URI_MISC_ASYNC_RESPONSE),
            Self::Unknown(_) => None,
        }
    }
}

impl Serialize for SecurityEventPayload {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::FeedAdd(payload)
            | Self::FeedRemove(payload)
            | Self::ProvisioningDelete(payload)
            | Self::ProvisioningActivate(payload)
            | Self::ProvisioningDeactivate(payload) => payload.serialize(serializer),
            Self::ProvisioningCreateFull(payload)
            | Self::ProvisioningCreateNotice(payload)
            | Self::ProvisioningPatchFull(payload)
            | Self::ProvisioningPatchNotice(payload)
            | Self::ProvisioningPutFull(payload)
            | Self::ProvisioningPutNotice(payload) => payload.serialize(serializer),
            Self::AsyncResponse(payload) => payload.serialize(serializer),
            Self::Unknown(payload) => payload.serialize(serializer),
        }
    }
}

/// Payload for RFC 9967 events with no payload attributes.
///
/// `Debug` redacts every value in `extra`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct EmptyEventPayload {
    /// Unexpected extra payload attributes.
    #[serde(flatten, default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for EmptyEventPayload {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { extra } = self;
        formatter
            .debug_struct("EmptyEventPayload")
            .field("extra", &RedactedMap(extra))
            .finish()
    }
}

impl EmptyEventPayload {
    fn validate_empty(&self) -> Result<(), ScimError> {
        if self.extra.is_empty() {
            Ok(())
        } else {
            Err(invalid_value("events payload"))
        }
    }
}

/// Payload for RFC 9967 provisioning events.
///
/// `Debug` redacts `data` and every value in `extra`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisioningEventPayload {
    /// ETag version string associated with the resource state change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Full event data payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    /// Notice event attribute list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Vec<String>>,
    /// Additional payload fields not modeled by this crate.
    #[serde(flatten, default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

impl std::fmt::Debug for ProvisioningEventPayload {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            version,
            data,
            attributes,
            extra,
        } = self;
        formatter
            .debug_struct("ProvisioningEventPayload")
            .field("version", version)
            .field("data", &data.as_ref().map(|_| Redacted))
            .field("attributes", attributes)
            .field("extra", &RedactedMap(extra))
            .finish()
    }
}

impl ProvisioningEventPayload {
    /// Validates a `full` provisioning payload.
    pub fn validate_full(&self) -> Result<(), ScimError> {
        if self.attributes.is_some() {
            return Err(invalid_value("events.attributes"));
        }
        match &self.data {
            Some(Value::Object(_)) => Ok(()),
            Some(_) => Err(invalid_value("events.data")),
            None => Err(invalid_value("events.data")),
        }
    }

    /// Validates a `notice` provisioning payload.
    pub fn validate_notice(&self) -> Result<(), ScimError> {
        if self.data.is_some() {
            return Err(invalid_value("events.data"));
        }
        let attributes = self
            .attributes
            .as_ref()
            .ok_or_else(|| invalid_value("events.attributes"))?;
        for attribute in attributes {
            validate_non_empty("events.attributes entry", attribute)?;
        }
        Ok(())
    }
}

fn decode_payload<T>(value: Value, kind: SecurityEventPayloadKind) -> Result<T, ScimError>
where
    T: for<'de> Deserialize<'de>,
{
    serde_json::from_value(value).map_err(|source| {
        SecurityEventError::PayloadDecode {
            kind,
            source: source.into(),
        }
        .into()
    })
}

fn invalid_value(field: &'static str) -> ScimError {
    SecurityEventError::InvalidValue {
        field: field.to_owned(),
    }
    .into()
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<(), ScimError> {
    if value.trim().is_empty() {
        Err(invalid_value(field))
    } else {
        Ok(())
    }
}

fn is_standard_event_uri(uri: &str) -> bool {
    matches!(
        uri,
        SCIM_EVENT_URI_FEED_ADD
            | SCIM_EVENT_URI_FEED_REMOVE
            | SCIM_EVENT_URI_PROVISIONING_CREATE_FULL
            | SCIM_EVENT_URI_PROVISIONING_CREATE_NOTICE
            | SCIM_EVENT_URI_PROVISIONING_PATCH_FULL
            | SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE
            | SCIM_EVENT_URI_PROVISIONING_PUT_FULL
            | SCIM_EVENT_URI_PROVISIONING_PUT_NOTICE
            | SCIM_EVENT_URI_PROVISIONING_DELETE
            | SCIM_EVENT_URI_PROVISIONING_ACTIVATE
            | SCIM_EVENT_URI_PROVISIONING_DEACTIVATE
            | SCIM_EVENT_URI_MISC_ASYNC_RESPONSE
    )
}
