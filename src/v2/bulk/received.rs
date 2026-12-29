//! Isolation of the faults that belong to one received operation.

use serde::de::{Error as _, IgnoredAny, MapAccess, Visitor};
use serde_json::{Map, Value};

use crate::v2::{
    error::{BulkError, JsonError, OperationContext},
    BulkMethod, BulkOperation, ScimError,
};

const FIELDS: [&str; 5] = ["method", "bulkId", "version", "path", "data"];

pub(super) struct Rejected {
    pub(super) method: String,
    pub(super) bulk_id: Option<String>,
    pub(super) path: String,
    pub(super) error: ScimError,
}

pub(super) struct RawOperation {
    method: String,
    fields: Map<String, Value>,
    repeated: bool,
}

impl RawOperation {
    pub(super) fn method(&self) -> &str {
        &self.method
    }

    pub(super) fn text(&self, field: &str) -> Option<&str> {
        self.fields.get(field)?.as_str()
    }

    /// RFC 7644 section 3.7 gives `version` no meaning on POST and `data` no
    /// meaning on DELETE, so neither can reject the operation.
    pub(super) fn decode(mut self, context: OperationContext) -> Result<BulkOperation, ScimError> {
        match BulkMethod::from_name(&self.method) {
            Some(BulkMethod::Post) => self.fields.remove("version"),
            Some(BulkMethod::Delete) => self.fields.remove("data"),
            Some(BulkMethod::Put | BulkMethod::Patch) | None => None,
        };
        let decoded = if self.repeated {
            Err(serde_json::Error::custom("repeated Bulk operation field"))
        } else {
            serde_json::from_value(Value::Object(self.fields))
        };
        decoded.map_err(|source| {
            BulkError::OperationValidation {
                context,
                source: Box::new(
                    JsonError::Decode {
                        target: "BulkOperation".to_owned(),
                        source: source.into(),
                    }
                    .into(),
                ),
            }
            .into()
        })
    }
}

impl<'de> serde::Deserialize<'de> for RawOperation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct OperationVisitor;

        impl<'de> Visitor<'de> for OperationVisitor {
            type Value = RawOperation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a Bulk operation with a method")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut fields = Map::new();
                let mut repeated = false;
                while let Some(name) = map.next_key::<String>()? {
                    if !FIELDS.contains(&name.as_str()) {
                        map.next_value::<IgnoredAny>()?;
                        continue;
                    }
                    let value: Value = map.next_value()?;
                    let usable = value.as_str().is_some_and(|text| !text.is_empty());
                    let first = !fields.contains_key(&name);
                    repeated |= !first;
                    if first || usable {
                        fields.insert(name, value);
                    }
                }
                let method = fields
                    .get("method")
                    .and_then(Value::as_str)
                    .filter(|name| !name.is_empty())
                    .map(|name| BulkMethod::from_name(name).map_or(name, |known| known.as_str()))
                    .ok_or_else(|| A::Error::missing_field("method"))?
                    .to_owned();
                Ok(RawOperation {
                    method,
                    fields,
                    repeated,
                })
            }
        }

        deserializer.deserialize_map(OperationVisitor)
    }
}
