//! Heterogeneous SCIM resource dispatch.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::v2::{
    Group, ResourceKind, ResourceType, Schema, ScimError, ServiceProviderConfig, User,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA,
    SCHEMA_SCHEMA, SERVICE_PROVIDER_CONFIG_SCHEMA,
};

/// A built-in SCIM resource with type selected from its schema URN.
#[derive(Debug, Clone, PartialEq)]
pub enum AnyResource {
    /// SCIM User resource.
    User(Box<User>),
    /// SCIM Group resource.
    Group(Box<Group>),
    /// SCIM Schema discovery document.
    Schema(Box<Schema>),
    /// SCIM ResourceType discovery document.
    ResourceType(Box<ResourceType>),
    /// SCIM ServiceProviderConfig discovery document.
    ServiceProviderConfig(Box<ServiceProviderConfig>),
}

impl AnyResource {
    /// Deserializes a heterogeneous SCIM resource from JSON.
    pub fn from_value(value: Value) -> Result<Self, ScimError> {
        match schemas(&value)? {
            Some(schemas) => dispatch_with_schemas(value, &schemas),
            None => dispatch_without_schemas(value),
        }
    }

    /// Returns this resource's built-in kind.
    #[must_use]
    pub const fn kind(&self) -> ResourceKind {
        match self {
            Self::User(_) => ResourceKind::User,
            Self::Group(_) => ResourceKind::Group,
            Self::Schema(_) => ResourceKind::Schema,
            Self::ResourceType(_) => ResourceKind::ResourceType,
            Self::ServiceProviderConfig(_) => ResourceKind::ServiceProviderConfig,
        }
    }

    /// Converts the resource back into JSON.
    pub fn into_value(self) -> Result<Value, ScimError> {
        serde_json::to_value(self).map_err(|error| {
            ScimError::internal(format!(
                "failed to serialize heterogeneous resource: {error}"
            ))
        })
    }
}

impl Serialize for AnyResource {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::User(value) => value.serialize(serializer),
            Self::Group(value) => value.serialize(serializer),
            Self::Schema(value) => value.serialize(serializer),
            Self::ResourceType(value) => value.serialize(serializer),
            Self::ServiceProviderConfig(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for AnyResource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}

fn dispatch_with_schemas(value: Value, schemas: &[String]) -> Result<AnyResource, ScimError> {
    if schemas.is_empty() {
        return Err(ScimError::invalid_value(
            "schemas cannot be empty for heterogeneous resource dispatch",
        ));
    }

    let mut matched = Vec::new();
    for schema in schemas {
        if let Some(kind) = kind_for_top_level_schema(schema) {
            matched.push(kind);
        }
    }

    match matched.as_slice() {
        [ResourceKind::User] => deserialize_resource(value, AnyResource::User),
        [ResourceKind::Group] => deserialize_resource(value, AnyResource::Group),
        [ResourceKind::Schema] => deserialize_resource(value, AnyResource::Schema),
        [ResourceKind::ResourceType] => deserialize_resource(value, AnyResource::ResourceType),
        [ResourceKind::ServiceProviderConfig] => {
            deserialize_resource(value, AnyResource::ServiceProviderConfig)
        }
        [] if schemas
            .iter()
            .any(|schema| schema == ENTERPRISE_USER_SCHEMA) =>
        {
            Err(ScimError::invalid_value(
                "EnterpriseUser extension schema requires a User schema for heterogeneous dispatch",
            ))
        }
        [] => Err(ScimError::invalid_value(
            "schemas contains no recognized top-level SCIM resource schema",
        )),
        _ => Err(ScimError::invalid_value(
            "ambiguous heterogeneous resource schemas",
        )),
    }
}

fn dispatch_without_schemas(value: Value) -> Result<AnyResource, ScimError> {
    let Value::Object(object) = value else {
        return Err(ScimError::invalid_value(
            "heterogeneous SCIM resource must be a JSON object",
        ));
    };

    let schema_like = object.get("attributes").is_some_and(Value::is_array);
    let resource_type_like = object.contains_key("endpoint") && object.contains_key("schema");
    let service_provider_config_like = object.contains_key("patch")
        && object.contains_key("bulk")
        && object.contains_key("filter");

    match (
        schema_like,
        resource_type_like,
        service_provider_config_like,
    ) {
        (true, false, false) => deserialize_resource(
            with_default_schemas(object, SCHEMA_SCHEMA),
            AnyResource::Schema,
        ),
        (false, true, false) => deserialize_resource(
            with_default_schemas(object, RESOURCE_TYPE_SCHEMA),
            AnyResource::ResourceType,
        ),
        (false, false, true) => deserialize_resource(
            with_default_schemas(object, SERVICE_PROVIDER_CONFIG_SCHEMA),
            AnyResource::ServiceProviderConfig,
        ),
        (false, false, false) => Err(ScimError::invalid_value(
            "cannot determine heterogeneous SCIM resource type without schemas",
        )),
        _ => Err(ScimError::invalid_value(
            "ambiguous heterogeneous resource shape without schemas",
        )),
    }
}

fn schemas(value: &Value) -> Result<Option<Vec<String>>, ScimError> {
    let Some(schemas) = value.get("schemas") else {
        return Ok(None);
    };
    let schemas = schemas
        .as_array()
        .ok_or_else(|| ScimError::invalid_value("schemas must be an array"))?;
    schemas
        .iter()
        .map(|schema| {
            schema
                .as_str()
                .map(ToOwned::to_owned)
                .ok_or_else(|| ScimError::invalid_value("schemas entries must be strings"))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn kind_for_top_level_schema(schema: &str) -> Option<ResourceKind> {
    match schema {
        CORE_USER_SCHEMA => Some(ResourceKind::User),
        CORE_GROUP_SCHEMA => Some(ResourceKind::Group),
        SCHEMA_SCHEMA => Some(ResourceKind::Schema),
        RESOURCE_TYPE_SCHEMA => Some(ResourceKind::ResourceType),
        SERVICE_PROVIDER_CONFIG_SCHEMA => Some(ResourceKind::ServiceProviderConfig),
        _ => None,
    }
}

fn with_default_schemas(mut object: Map<String, Value>, schema: &str) -> Value {
    object.insert(
        "schemas".to_owned(),
        Value::Array(vec![Value::String(schema.to_owned())]),
    );
    Value::Object(object)
}

fn deserialize_resource<T>(
    value: Value,
    variant: impl FnOnce(Box<T>) -> AnyResource,
) -> Result<AnyResource, ScimError>
where
    T: serde::de::DeserializeOwned,
{
    let resource = serde_json::from_value::<T>(value).map_err(|error| {
        ScimError::invalid_value(format!(
            "failed to deserialize heterogeneous SCIM resource: {error}"
        ))
    })?;
    Ok(variant(Box::new(resource)))
}
