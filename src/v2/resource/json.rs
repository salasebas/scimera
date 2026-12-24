//! Shared JSON helpers for SCIM model DTOs.

use serde::{de::DeserializeOwned, Serialize};

use crate::v2::{error::JsonError, ScimError};

pub(crate) fn from_json_str<T>(input: &str) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    from_json_str_with_target(input, std::any::type_name::<T>())
}

pub(crate) fn from_json_slice<T>(input: &[u8]) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    from_json_slice_with_target(input, std::any::type_name::<T>())
}

pub(crate) fn from_json_value<T>(value: serde_json::Value) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    serde_json::from_value(value).map_err(|source| {
        JsonError::Decode {
            target: std::any::type_name::<T>().to_owned(),
            source: source.into(),
        }
        .into()
    })
}

pub(crate) fn to_json_string<T>(value: &T) -> Result<String, ScimError>
where
    T: Serialize,
{
    serde_json::to_string(value).map_err(|source| {
        JsonError::Encode {
            target: std::any::type_name::<T>().to_owned(),
            source: source.into(),
        }
        .into()
    })
}

pub(crate) fn to_json_value<T>(value: &T) -> Result<serde_json::Value, ScimError>
where
    T: Serialize,
{
    serde_json::to_value(value).map_err(|source| {
        JsonError::Encode {
            target: std::any::type_name::<T>().to_owned(),
            source: source.into(),
        }
        .into()
    })
}

pub(crate) fn from_json_str_with_target<T>(input: &str, target: &str) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    serde_json::from_str(input).map_err(|source| {
        JsonError::Decode {
            target: target.to_owned(),
            source: source.into(),
        }
        .into()
    })
}

pub(crate) fn from_json_slice_with_target<T>(input: &[u8], target: &str) -> Result<T, ScimError>
where
    T: DeserializeOwned,
{
    serde_json::from_slice(input).map_err(|source| {
        JsonError::Decode {
            target: target.to_owned(),
            source: source.into(),
        }
        .into()
    })
}
