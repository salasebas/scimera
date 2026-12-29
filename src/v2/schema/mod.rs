//! SCIM schema metadata, the schema registry, and discovery documents.

mod attribute;
mod discovery;
#[cfg(feature = "json-schema")]
mod json_schema;
mod mutability;
pub(crate) mod protected;
mod registry;
mod resource_type;
mod returned;
mod service_provider_config;
mod standard;
mod uniqueness;
pub(crate) mod validation;

pub use attribute::{AttributeType, SchemaAttribute, SchemaAttributeBuilder};
#[cfg(feature = "json-schema")]
pub use json_schema::{json_schema_for_schema, JSON_SCHEMA_DIALECT};
pub use mutability::Mutability;
pub use registry::SchemaRegistry;
pub use resource_type::{ResourceType, ResourceTypeExtension};
pub use returned::Returned;
pub use service_provider_config::{
    AuthenticationScheme, BulkConfig, FilterConfig, PaginationConfig, SecurityEventsAsyncRequest,
    SecurityEventsConfig, ServiceProviderConfig, ServiceProviderConfigBuilder, Supported,
};
pub use uniqueness::Uniqueness;
pub use validation::ResourceOperation;

use crate::v2::Meta;

/// SCIM schema document.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Schema {
    /// Schema document schema URNs.
    pub schemas: Vec<String>,
    /// Schema id / URN.
    pub id: String,
    /// Optional display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Resource metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Attribute definitions.
    #[serde(
        default,
        deserialize_with = "null_as_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub attributes: Vec<SchemaAttribute>,
}

fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + serde::Deserialize<'de>,
{
    <Option<T> as serde::Deserialize>::deserialize(deserializer).map(Option::unwrap_or_default)
}

impl Schema {
    /// Starts a schema builder.
    #[must_use]
    pub fn builder(id: impl Into<String>) -> SchemaBuilder {
        let id = id.into();
        SchemaBuilder {
            schema: Self {
                schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
                name: id.rsplit(':').next().map(ToOwned::to_owned),
                id,
                description: None,
                meta: None,
                attributes: Vec::new(),
            },
        }
    }

    /// Serializes this Schema document to a JSON string.
    pub fn to_json_string(&self) -> Result<String, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_string(self)
    }

    /// Serializes this Schema document to a JSON value.
    pub fn to_json_value(&self) -> Result<serde_json::Value, crate::v2::ScimError> {
        crate::v2::resource::json::to_json_value(self)
    }
}

/// Builder for [`Schema`].
#[derive(Debug)]
pub struct SchemaBuilder {
    schema: Schema,
}

impl SchemaBuilder {
    /// Sets the display name.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.schema.name = Some(name.into());
        self
    }

    /// Sets description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.schema.description = Some(description.into());
        self
    }

    /// Sets resource metadata.
    #[must_use]
    pub fn meta(mut self, meta: Meta) -> Self {
        self.schema.meta = Some(meta);
        self
    }

    /// Adds an attribute by name and type.
    #[must_use]
    pub fn attribute(mut self, name: impl Into<String>, attribute_type: AttributeType) -> Self {
        self.schema
            .attributes
            .push(SchemaAttribute::builder(name, attribute_type).build());
        self
    }

    /// Adds a complete attribute definition.
    #[must_use]
    pub fn schema_attribute(mut self, attribute: SchemaAttribute) -> Self {
        self.schema.attributes.push(attribute);
        self
    }

    /// Builds the schema.
    pub fn build(self) -> Result<Schema, crate::v2::ScimError> {
        if self.schema.id.is_empty() {
            return Err(crate::v2::error::SchemaError::Definition {
                path: "Schema.id".to_owned(),
            }
            .into());
        }
        Ok(self.schema)
    }
}
