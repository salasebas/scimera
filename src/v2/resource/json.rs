//! Shared JSON helpers for SCIM model DTOs.

use std::{collections::HashSet, fmt};

use serde::{
    de::{DeserializeOwned, Error, MapAccess, SeqAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};

use crate::v2::{error::JsonError, ScimError};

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

/// Reads a request document, and fails when an object repeats a name.
///
/// [`serde_json::Value`] keeps only the last copy, so a later check could not
/// see the others. RFC 8259 §4 calls the behavior for repeated names
/// unpredictable.
pub(crate) fn from_request_slice(
    input: &[u8],
    target: &str,
) -> Result<serde_json::Value, ScimError> {
    from_json_slice_with_target::<UniqueNames>(input, target)?;
    from_json_slice_with_target(input, target)
}

struct UniqueNames;

impl<'de> Deserialize<'de> for UniqueNames {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Self)
    }
}

impl<'de> Visitor<'de> for UniqueNames {
    type Value = Self;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("JSON without repeated names")
    }

    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Self, A::Error> {
        while items.next_element::<Self>()?.is_some() {}
        Ok(self)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Self, A::Error> {
        let mut names = HashSet::new();
        while let Some(name) = members.next_key::<String>()? {
            if !names.insert(name) {
                return Err(A::Error::custom("repeated name"));
            }
            members.next_value::<Self>()?;
        }
        Ok(self)
    }
}
