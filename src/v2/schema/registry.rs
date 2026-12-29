//! SCIM schema registry.

use indexmap::IndexMap;

use crate::v2::{
    error::SchemaError,
    schema::{ResourceType, ResourceTypeExtension, SchemaAttribute},
    Schema, ScimError, ScimPath,
};

use super::standard::{
    enterprise_user_schema, group_schema, resource_type_schema, schema_schema,
    service_provider_config_schema, user_schema,
};

const MESSAGE_SCHEMA_PREFIX: &str = "urn:ietf:params:scim:api:";

/// Registry of SCIM schemas and extensions.
#[derive(Debug, Clone)]
pub struct SchemaRegistry {
    schemas: IndexMap<String, Schema>,
    resource_types: IndexMap<String, ResourceType>,
}

impl SchemaRegistry {
    /// Creates a registry without schemas or resource types.
    ///
    /// [`Self::scim_v2`] and [`Self::default`] include the standard schemas.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            schemas: IndexMap::new(),
            resource_types: IndexMap::new(),
        }
    }

    /// Creates a registry populated with standard SCIM v2 schemas.
    #[must_use]
    pub fn scim_v2() -> Self {
        let mut registry = Self::empty();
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

    /// Registers an extension that a resource of `core_schema` may carry.
    ///
    /// # Errors
    ///
    /// Returns an error when `core_schema` has no registered [`ResourceType`]
    /// or [`Self::register_schema`] rejects the schema.
    pub fn register_optional_extension(
        &mut self,
        core_schema: &str,
        schema: Schema,
    ) -> Result<(), ScimError> {
        self.attach_extension(core_schema, schema, false)
    }

    /// Registers an extension that every resource of `core_schema` must carry.
    ///
    /// # Errors
    ///
    /// Returns an error when `core_schema` has no registered [`ResourceType`]
    /// or [`Self::register_schema`] rejects the schema.
    pub fn register_required_extension(
        &mut self,
        core_schema: &str,
        schema: Schema,
    ) -> Result<(), ScimError> {
        self.attach_extension(core_schema, schema, true)
    }

    fn attach_extension(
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

    /// Registers a schema without attaching it to a resource type.
    ///
    /// Strict validation rejects extension data whose schema is not attached. Use
    /// [`Self::register_optional_extension`] or
    /// [`Self::register_required_extension`] for extensions.
    ///
    /// # Errors
    ///
    /// Returns an error when the schema has no id or its id names a protocol
    /// message. RFC 7644 section 3.1 keeps `urn:ietf:params:scim:api:` schemas
    /// out of `/Schemas`.
    pub fn register_schema(&mut self, schema: Schema) -> Result<(), ScimError> {
        let names_message = schema
            .id
            .get(..MESSAGE_SCHEMA_PREFIX.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(MESSAGE_SCHEMA_PREFIX));
        if schema.id.is_empty() || names_message {
            return Err(SchemaError::Definition {
                path: "Schema.id".to_owned(),
            }
            .into());
        }
        self.schemas.insert(schema.id.clone(), schema);
        Ok(())
    }

    /// Registers a ResourceType document for schema-aware resource validation.
    ///
    /// Registering the same `name` and `schema` again updates that type.
    ///
    /// # Errors
    ///
    /// Returns an error when `name` or a schema URI is empty, when a schema is
    /// not registered, or when another type already uses the `schema`, `name`,
    /// `endpoint`, or `id`. RFC 7643 section 6, as erratum 8475 corrects it,
    /// makes the last three unique. Validation selects a type by its `schema`.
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
        if let Some(field) = self
            .resource_types
            .values()
            .find_map(|existing| conflicting_field(existing, &resource_type))
        {
            return Err(SchemaError::RegistryFault {
                subject: format!("ResourceType.{field}"),
            }
            .into());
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

    pub(crate) fn resource_type_requires_extension(
        &self,
        core_schema: &str,
        extension_schema: &str,
    ) -> bool {
        self.resource_type_for_schema(core_schema)
            .is_some_and(|resource_type| {
                resource_type
                    .schema_extensions
                    .iter()
                    .any(|extension| extension.required && extension.schema == extension_schema)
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

    pub(crate) fn attribute_for_path<'a>(
        &'a self,
        resource_schemas: &[String],
        path: &ScimPath,
    ) -> Option<&'a SchemaAttribute> {
        self.attributes_along_path(resource_schemas, path)?.pop()
    }

    pub(crate) fn attributes_along_path<'a>(
        &'a self,
        resource_schemas: &[String],
        path: &ScimPath,
    ) -> Option<Vec<&'a SchemaAttribute>> {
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
            let mut attributes = vec![attribute];
            for name in &attribute_components[1..] {
                attributes.push(attributes.last()?.sub_attribute(name)?);
            }
            return Some(attributes);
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

fn conflicting_field(existing: &ResourceType, new: &ResourceType) -> Option<&'static str> {
    let same_schema = existing.schema == new.schema;
    let same_name = existing.name == new.name;
    if same_schema && same_name {
        None
    } else if same_schema {
        Some("schema")
    } else if same_name {
        Some("name")
    } else if existing.id.is_some() && existing.id == new.id {
        Some("id")
    } else if existing.endpoint.trim_matches('/') == new.endpoint.trim_matches('/') {
        Some("endpoint")
    } else {
        None
    }
}

fn find_attribute<'a>(
    attributes: &'a [SchemaAttribute],
    name: &str,
) -> Option<&'a SchemaAttribute> {
    attributes.iter().find(|attribute| attribute.name == name)
}

impl Default for SchemaRegistry {
    fn default() -> Self {
        Self::scim_v2()
    }
}
