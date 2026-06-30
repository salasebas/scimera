//! Shared JSON helpers for SCIM model DTOs.

use serde::{de::DeserializeOwned, Serialize};

use crate::v2::ScimError;

pub(crate) fn from_json_str<T>(input: &str) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    serde_json::from_str(input).map_err(parse_error)
}

pub(crate) fn from_json_slice<T>(input: &[u8]) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    serde_json::from_slice(input).map_err(parse_error)
}

pub(crate) fn from_json_value<T>(value: serde_json::Value) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    serde_json::from_value(value).map_err(parse_error)
}

pub(crate) fn to_json_string<T>(value: &T) -> Result<String, ScimError>
where
    T: Serialize,
{
    serde_json::to_string(value).map_err(serialize_error)
}

pub(crate) fn to_json_value<T>(value: &T) -> Result<serde_json::Value, ScimError>
where
    T: Serialize,
{
    serde_json::to_value(value).map_err(serialize_error)
}

fn parse_error(error: serde_json::Error) -> ScimError {
    ScimError::invalid_value(format!("invalid SCIM JSON: {error}"))
}

fn serialize_error(error: serde_json::Error) -> ScimError {
    ScimError::internal(format!("failed to serialize SCIM JSON: {error}"))
}
