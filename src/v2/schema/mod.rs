//! SCIM schema metadata and validation registry.

pub mod attribute;
pub mod canonical_values;
#[cfg(feature = "json-schema")]
pub mod json_schema;
pub mod mutability;
pub(crate) mod protected;
pub mod registry;
pub mod resource_type;
pub mod returned;
pub mod service_provider_config;
mod standard;
pub mod uniqueness;
pub mod validation;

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
pub use validation::{ResourceOperation, ValidationMode, Validator};

use crate::v2::Meta;

/// SCIM schema document.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Schema {
    /// Schema document schema URNs.
    pub schemas: Vec<String>,
    /// Schema id / URN.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Resource metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Attribute definitions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<SchemaAttribute>,
}

impl Schema {
    /// Starts a schema builder.
    #[must_use]
    pub fn builder(id: impl Into<String>) -> SchemaBuilder {
        let id = id.into();
        SchemaBuilder {
            schema: Self {
                schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
                name: id.rsplit(':').next().unwrap_or(id.as_str()).to_owned(),
                id,
                description: None,
                meta: None,
                attributes: Vec::new(),
            },
        }
    }

    /// Parses a Schema document from a JSON string without running validation.
    pub fn from_json_str(input: &str) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_str(input)
    }

    /// Parses a Schema document from JSON bytes without running validation.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_slice(input)
    }

    /// Parses a Schema document from a JSON value without running validation.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, crate::v2::ScimError> {
        crate::v2::resource::json::from_json_value(value)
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
        self.schema.name = name.into();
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
