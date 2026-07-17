//! SCIM schema registry.

use indexmap::IndexMap;

use crate::v2::{
    error::SchemaError,
    schema::{ResourceType, ResourceTypeExtension, SchemaAttribute, Validator},
    Schema, ScimError, ScimPath,
};

use super::standard::{
    enterprise_user_schema, group_schema, resource_type_schema, schema_schema,
    service_provider_config_schema, user_schema,
};

/// Registry of SCIM schemas and extensions.
#[derive(Debug, Clone)]
pub struct SchemaRegistry {
    schemas: IndexMap<String, Schema>,
    resource_types: IndexMap<String, ResourceType>,
}

impl SchemaRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            schemas: IndexMap::new(),
            resource_types: IndexMap::new(),
        }
    }

    /// Creates a registry populated with standard SCIM v2 schemas.
    #[must_use]
    pub fn scim_v2() -> Self {
        let mut registry = Self::new();
        registry.register_builtin(schema_schema());
        registry.register_builtin(resource_type_schema());
        registry.register_builtin(service_provider_config_schema());
        registry.register_builtin(user_schema());
        registry.register_builtin(group_schema());
        registry.register_builtin(enterprise_user_schema());
        registry.register_builtin_resource_type(ResourceType::user());
        registry.register_builtin_resource_type(ResourceType::group());
        registry
    }

    /// Starts a validator using this registry.
    #[must_use]
    pub fn validator(&self) -> Validator<'_> {
        Validator::new(self)
    }

    /// Validates a typed User with the default validation mode.
    pub fn validate_user(&self, user: &crate::v2::User) -> Result<(), ScimError> {
        self.validator().validate_user(user)
    }

    /// Validates a typed Group with the default validation mode.
    pub fn validate_group(&self, group: &crate::v2::Group) -> Result<(), ScimError> {
        self.validator().validate_group(group)
    }

    /// Validates a generic JSON resource with the default validation mode.
    pub fn validate_resource(&self, resource: &serde_json::Value) -> Result<(), ScimError> {
        self.validator().validate_resource(resource)
    }

    /// Registers a custom extension schema.
    pub fn register_extension(&mut self, schema: Schema) -> Result<(), ScimError> {
        self.register_schema(schema)
    }

    /// Registers an extension schema and attaches it to a resource type.
    ///
    /// The `core_schema` must already have a registered [`ResourceType`]. This
    /// keeps strict validation from accepting extension schemas that cannot be
    /// applied to any resource type.
    pub fn register_extension_for_resource(
        &mut self,
        core_schema: &str,
        schema: Schema,
        required: bool,
    ) -> Result<(), ScimError> {
        if !self.resource_types.contains_key(core_schema) {
            return Err(SchemaError::RegistryFault {
                subject: core_schema.to_owned(),
            }
            .into());
        }

        let schema_id = schema.id.clone();
        self.register_schema(schema)?;
        let resource_type = self.resource_types.get_mut(core_schema).ok_or_else(|| {
            ScimError::from(SchemaError::RegistryFault {
                subject: core_schema.to_owned(),
            })
        })?;

        if let Some(extension) = resource_type
            .schema_extensions
            .iter_mut()
            .find(|extension| extension.schema == schema_id)
        {
            extension.required = required;
        } else {
            resource_type.schema_extensions.push(ResourceTypeExtension {
                schema: schema_id,
                required,
            });
        }

        Ok(())
    }

    /// Registers a custom schema.
    pub fn register_schema(&mut self, schema: Schema) -> Result<(), ScimError> {
        if schema.id.is_empty() {
            return Err(SchemaError::Definition {
                path: "Schema.id".to_owned(),
            }
            .into());
        }
        self.schemas.insert(schema.id.clone(), schema);
        Ok(())
    }

    /// Registers a ResourceType document for schema-aware resource validation.
    pub fn register_resource_type(&mut self, resource_type: ResourceType) -> Result<(), ScimError> {
        if resource_type.schema.is_empty() {
            return Err(SchemaError::Definition {
                path: "ResourceType.schema".to_owned(),
            }
            .into());
        }
        if resource_type.name.is_empty() {
            return Err(SchemaError::Definition {
                path: "ResourceType.name".to_owned(),
            }
            .into());
        }
        if !self.contains(&resource_type.schema) {
            return Err(SchemaError::RegistryFault {
                subject: resource_type.schema.clone(),
            }
            .into());
        }
        for extension in &resource_type.schema_extensions {
            if extension.schema.is_empty() {
                return Err(SchemaError::Definition {
                    path: "ResourceType.schemaExtensions.schema".to_owned(),
                }
                .into());
            }
            if !self.contains(&extension.schema) {
                return Err(SchemaError::RegistryFault {
                    subject: extension.schema.clone(),
                }
                .into());
            }
        }
        self.resource_types
            .insert(resource_type.schema.clone(), resource_type);
        Ok(())
    }

    /// Returns true if the schema exists.
    #[must_use]
    pub fn contains(&self, urn: &str) -> bool {
        self.schemas.contains_key(urn)
    }

    pub(crate) fn unknown_schema_id<'a>(&self, schemas: &'a [String]) -> Option<&'a str> {
        schemas
            .iter()
            .map(String::as_str)
            .find(|schema| !self.contains(schema))
    }

    pub(crate) fn is_top_level_resource_schema(&self, schema: &str) -> bool {
        matches!(
            schema,
            crate::v2::CORE_USER_SCHEMA
                | crate::v2::CORE_GROUP_SCHEMA
                | crate::v2::SCHEMA_SCHEMA
                | crate::v2::RESOURCE_TYPE_SCHEMA
                | crate::v2::SERVICE_PROVIDER_CONFIG_SCHEMA
        ) || self.resource_types.contains_key(schema)
    }

    pub(crate) fn resource_type_allows_extension(
        &self,
        core_schema: &str,
        extension_schema: &str,
    ) -> bool {
        self.resource_type_for_schema(core_schema)
            .is_some_and(|resource_type| {
                resource_type
                    .schema_extensions
                    .iter()
                    .any(|extension| extension.schema == extension_schema)
            })
    }

    pub(crate) fn json_components_for_path(
        &self,
        resource_schemas: &[String],
        path: &ScimPath,
    ) -> Vec<String> {
        let components = path.json_components();
        if components.first().is_some_and(|component| {
            resource_schemas.iter().any(|schema| schema == component)
                && self.is_top_level_resource_schema(component)
        }) {
            components.into_iter().skip(1).collect()
        } else {
            components
        }
    }

    /// Returns a schema by URN.
    #[must_use]
    pub fn get(&self, urn: &str) -> Option<&Schema> {
        self.schemas.get(urn)
    }

    /// Iterates registered schemas.
    pub fn schemas(&self) -> impl Iterator<Item = &Schema> {
        self.schemas.values()
    }

    /// Returns a ResourceType by its core schema URN.
    #[must_use]
    pub fn resource_type_for_schema(&self, schema: &str) -> Option<&ResourceType> {
        self.resource_types.get(schema)
    }

    /// Iterates registered ResourceTypes.
    pub fn resource_types(&self) -> impl Iterator<Item = &ResourceType> {
        self.resource_types.values()
    }

    /// Builds the standard `/Schemas` discovery ListResponse for this registry.
    #[must_use]
    pub fn schemas_list_response(&self) -> crate::v2::search::ListResponse<Schema> {
        crate::v2::search::ListResponse::new(self.schemas().cloned().collect())
    }

    /// Builds a JSON Schema document for a registered SCIM schema.
    #[cfg(feature = "json-schema")]
    #[must_use]
    pub fn json_schema_for(&self, urn: &str) -> Option<serde_json::Value> {
        self.get(urn).map(crate::v2::schema::json_schema_for_schema)
    }

    /// Builds a JSON Schema bundle for all registered SCIM schemas.
    #[cfg(feature = "json-schema")]
    #[must_use]
    pub fn schemas_json_schema_bundle(&self) -> serde_json::Value {
        crate::v2::schema::json_schema::json_schema_bundle(self.schemas())
    }

    /// Finds the schema attribute addressed by a SCIM path on a resource with `resource_schemas`.
    #[must_use]
    pub fn attribute_for_path<'a>(
        &'a self,
        resource_schemas: &[String],
        path: &ScimPath,
    ) -> Option<&'a SchemaAttribute> {
        let components = path.schema_components();
        let (schema_ids, attribute_components): (Vec<&str>, &[String]) = if components
            .first()
            .is_some_and(|component| component.starts_with("urn:"))
        {
            let schema = components.first()?.as_str();
            (vec![schema], &components[1..])
        } else {
            (
                resource_schemas.iter().map(String::as_str).collect(),
                components.as_slice(),
            )
        };

        let attribute_name = attribute_components.first()?;
        for schema_id in schema_ids {
            let Some(schema) = self.schemas.get(schema_id) else {
                continue;
            };
            let Some(attribute) = find_attribute(&schema.attributes, attribute_name) else {
                continue;
            };
            return find_sub_attribute(attribute, &attribute_components[1..]);
        }
        None
    }

    fn register_builtin(&mut self, schema: Schema) {
        self.schemas.insert(schema.id.clone(), schema);
    }

    fn register_builtin_resource_type(&mut self, resource_type: ResourceType) {
        self.resource_types
            .insert(resource_type.schema.clone(), resource_type);
    }
}

fn find_attribute<'a>(
    attributes: &'a [SchemaAttribute],
    name: &str,
) -> Option<&'a SchemaAttribute> {
    attributes.iter().find(|attribute| attribute.name == name)
}

fn find_sub_attribute<'a>(
    attribute: &'a SchemaAttribute,
    components: &[String],
) -> Option<&'a SchemaAttribute> {
    let Some((first, rest)) = components.split_first() else {
        return Some(attribute);
    };
    let attribute = find_attribute(&attribute.sub_attributes, first)?;
    find_sub_attribute(attribute, rest)
}

impl Default for SchemaRegistry {
    fn default() -> Self {
        Self::scim_v2()
    }
}
