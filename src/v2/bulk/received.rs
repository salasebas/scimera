//! Isolation of the faults that belong to one received operation.

use serde::de::{Error as _, IgnoredAny, MapAccess, Visitor};
use serde_json::{Map, Value};

use super::base_url::BaseUrl;
use crate::v2::{
    error::{BulkError, JsonError, OperationContext},
    BulkMethod, BulkOperation, BulkOperationResponse, ScimError,
};

const FIELDS: [&str; 5] = ["method", "bulkId", "version", "path", "data"];

/// An operation to run, or the result that reports why it cannot run.
pub(super) type Received = Result<BulkOperation, BulkOperationResponse>;

#[derive(Debug)]
pub(super) struct ReceivedOperations {
    pub(super) base_url: BaseUrl,
    pub(super) entries: Vec<Received>,
    pub(super) rejections: Vec<ScimError>,
}

impl ReceivedOperations {
    pub(super) fn new(base_url: BaseUrl) -> Self {
        Self {
            base_url,
            entries: Vec::new(),
            rejections: Vec::new(),
        }
    }

    pub(super) fn reject(
        &mut self,
        method: &str,
        bulk_id: Option<String>,
        path: &str,
        error: ScimError,
    ) -> Result<BulkOperationResponse, ScimError> {
        let body = error.to_error_response();
        self.rejections.push(error);
        Ok(BulkOperationResponse {
            method: method.to_owned(),
            bulk_id,
            version: None,
            location: self.base_url.target(method, path),
            status: body.status.clone(),
            response: Some(body.to_json_value()?),
        })
    }
}

/// An entry of `Operations` that names its method, so a result can report it.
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
                    if FIELDS.contains(&name.as_str()) {
                        repeated |= fields.insert(name, map.next_value()?).is_some();
                    } else {
                        map.next_value::<IgnoredAny>()?;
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
