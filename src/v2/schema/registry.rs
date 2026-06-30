//! SCIM schema registry.

use indexmap::IndexMap;

use crate::v2::{
    schema::{
        AttributeType, Mutability, ResourceType, Returned, SchemaAttribute, Uniqueness, Validator,
    },
    Schema, ScimError, ScimPath,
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

    /// Registers a custom schema.
    pub fn register_schema(&mut self, schema: Schema) -> Result<(), ScimError> {
        if schema.id.is_empty() {
            return Err(ScimError::invalid_value("schema id is required"));
        }
        self.schemas.insert(schema.id.clone(), schema);
        Ok(())
    }

    /// Registers a ResourceType document for schema-aware resource validation.
    pub fn register_resource_type(&mut self, resource_type: ResourceType) -> Result<(), ScimError> {
        if resource_type.schema.is_empty() {
            return Err(ScimError::invalid_value(
                "resource type schema URI is required",
            ));
        }
        if resource_type.name.is_empty() {
            return Err(ScimError::invalid_value("resource type name is required"));
        }
        if !self.contains(&resource_type.schema) {
            return Err(ScimError::invalid_value(format!(
                "resource type core schema is not registered: {}",
                resource_type.schema
            )));
        }
        for extension in &resource_type.schema_extensions {
            if extension.schema.is_empty() {
                return Err(ScimError::invalid_value(
                    "resource type extension schema URI is required",
                ));
            }
            if !self.contains(&extension.schema) {
                return Err(ScimError::invalid_value(format!(
                    "resource type extension schema is not registered: {}",
                    extension.schema
                )));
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
        let components = path.json_components();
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

fn user_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::CORE_USER_SCHEMA.to_owned(),
        name: "User".to_owned(),
        description: Some("User Account".to_owned()),
        attributes: vec![
            schemas_attribute(),
            SchemaAttribute::builder("id", AttributeType::String)
                .mutability(Mutability::ReadOnly)
                .returned(Returned::Always)
                .case_exact(true)
                .build(),
            SchemaAttribute::builder("externalId", AttributeType::String)
                .case_exact(true)
                .build(),
            SchemaAttribute::builder("meta", AttributeType::Complex)
                .mutability(Mutability::ReadOnly)
                .sub_attribute(
                    SchemaAttribute::builder("resourceType", AttributeType::String).build(),
                )
                .sub_attribute(SchemaAttribute::builder("created", AttributeType::DateTime).build())
                .sub_attribute(
                    SchemaAttribute::builder("lastModified", AttributeType::DateTime).build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("location", AttributeType::Reference)
                        .reference_type("uri")
                        .build(),
                )
                .sub_attribute(SchemaAttribute::builder("version", AttributeType::String).build())
                .build(),
            SchemaAttribute::builder("userName", AttributeType::String)
                .required(true)
                .uniqueness(Uniqueness::Server)
                .build(),
            SchemaAttribute::builder("name", AttributeType::Complex)
                .sub_attribute(SchemaAttribute::builder("formatted", AttributeType::String).build())
                .sub_attribute(
                    SchemaAttribute::builder("familyName", AttributeType::String).build(),
                )
                .sub_attribute(SchemaAttribute::builder("givenName", AttributeType::String).build())
                .sub_attribute(
                    SchemaAttribute::builder("middleName", AttributeType::String).build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("honorificPrefix", AttributeType::String).build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("honorificSuffix", AttributeType::String).build(),
                )
                .build(),
            SchemaAttribute::builder("displayName", AttributeType::String).build(),
            SchemaAttribute::builder("nickName", AttributeType::String).build(),
            SchemaAttribute::builder("profileUrl", AttributeType::Reference)
                .reference_type("external")
                .build(),
            SchemaAttribute::builder("title", AttributeType::String).build(),
            SchemaAttribute::builder("userType", AttributeType::String).build(),
            SchemaAttribute::builder("preferredLanguage", AttributeType::String).build(),
            SchemaAttribute::builder("locale", AttributeType::String).build(),
            SchemaAttribute::builder("timezone", AttributeType::String).build(),
            SchemaAttribute::builder("active", AttributeType::Boolean).build(),
            SchemaAttribute::builder("password", AttributeType::String)
                .mutability(Mutability::WriteOnly)
                .returned(Returned::Never)
                .build(),
            multi_valued_typed_attribute("emails", &["work", "home", "other"]),
            multi_valued_typed_attribute(
                "phoneNumbers",
                &["work", "home", "mobile", "fax", "pager", "other"],
            ),
            multi_valued_typed_attribute(
                "ims",
                &["aim", "gtalk", "icq", "xmpp", "msn", "skype", "qq", "yahoo"],
            ),
            multi_valued_typed_attribute_with_value(
                "photos",
                &["photo", "thumbnail"],
                SchemaAttribute::builder("value", AttributeType::Reference)
                    .reference_type("external")
                    .build(),
            ),
            address_attribute(),
            multi_valued_typed_attribute("entitlements", &[]),
            multi_valued_typed_attribute("roles", &[]),
            multi_valued_typed_attribute_with_value(
                "x509Certificates",
                &[],
                SchemaAttribute::builder("value", AttributeType::Binary)
                    .case_exact(true)
                    .build(),
            ),
            SchemaAttribute::builder("groups", AttributeType::Complex)
                .multi_valued(true)
                .mutability(Mutability::ReadOnly)
                .sub_attribute(
                    SchemaAttribute::builder("value", AttributeType::String)
                        .mutability(Mutability::ReadOnly)
                        .build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("$ref", AttributeType::Reference)
                        .reference_type("User")
                        .reference_type("Group")
                        .mutability(Mutability::ReadOnly)
                        .build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("display", AttributeType::String)
                        .mutability(Mutability::ReadOnly)
                        .build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("type", AttributeType::String)
                        .canonical_values(["direct", "indirect"])
                        .mutability(Mutability::ReadOnly)
                        .build(),
                )
                .build(),
        ],
    }
}

fn group_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::CORE_GROUP_SCHEMA.to_owned(),
        name: "Group".to_owned(),
        description: Some("Group".to_owned()),
        attributes: vec![
            schemas_attribute(),
            SchemaAttribute::builder("id", AttributeType::String)
                .mutability(Mutability::ReadOnly)
                .returned(Returned::Always)
                .case_exact(true)
                .build(),
            SchemaAttribute::builder("externalId", AttributeType::String)
                .case_exact(true)
                .build(),
            SchemaAttribute::builder("meta", AttributeType::Complex)
                .mutability(Mutability::ReadOnly)
                .sub_attribute(
                    SchemaAttribute::builder("resourceType", AttributeType::String).build(),
                )
                .sub_attribute(SchemaAttribute::builder("created", AttributeType::DateTime).build())
                .sub_attribute(
                    SchemaAttribute::builder("lastModified", AttributeType::DateTime).build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("location", AttributeType::Reference).build(),
                )
                .sub_attribute(SchemaAttribute::builder("version", AttributeType::String).build())
                .build(),
            SchemaAttribute::builder("displayName", AttributeType::String)
                .required(true)
                .build(),
            SchemaAttribute::builder("members", AttributeType::Complex)
                .multi_valued(true)
                .sub_attribute(
                    SchemaAttribute::builder("value", AttributeType::String)
                        .mutability(Mutability::Immutable)
                        .build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("$ref", AttributeType::Reference)
                        .reference_type("User")
                        .reference_type("Group")
                        .mutability(Mutability::Immutable)
                        .build(),
                )
                .sub_attribute(SchemaAttribute::builder("display", AttributeType::String).build())
                .sub_attribute(
                    SchemaAttribute::builder("type", AttributeType::String)
                        .canonical_values(["User", "Group"])
                        .mutability(Mutability::Immutable)
                        .build(),
                )
                .build(),
        ],
    }
}

fn enterprise_user_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::ENTERPRISE_USER_SCHEMA.to_owned(),
        name: "EnterpriseUser".to_owned(),
        description: Some("Enterprise User extension".to_owned()),
        attributes: vec![
            SchemaAttribute::builder("employeeNumber", AttributeType::String).build(),
            SchemaAttribute::builder("costCenter", AttributeType::String).build(),
            SchemaAttribute::builder("organization", AttributeType::String).build(),
            SchemaAttribute::builder("division", AttributeType::String).build(),
            SchemaAttribute::builder("department", AttributeType::String).build(),
            SchemaAttribute::builder("manager", AttributeType::Complex)
                .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
                .sub_attribute(
                    SchemaAttribute::builder("$ref", AttributeType::Reference)
                        .reference_type("User")
                        .build(),
                )
                .sub_attribute(
                    SchemaAttribute::builder("displayName", AttributeType::String)
                        .mutability(Mutability::ReadOnly)
                        .build(),
                )
                .build(),
        ],
    }
}

fn schema_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::SCHEMA_SCHEMA.to_owned(),
        name: "Schema".to_owned(),
        description: Some("Specifies the schema that describes a SCIM schema".to_owned()),
        attributes: vec![
            schemas_attribute(),
            read_only_attribute("id", AttributeType::String)
                .required(true)
                .build(),
            read_only_attribute("name", AttributeType::String)
                .required(true)
                .build(),
            read_only_attribute("description", AttributeType::String).build(),
            read_only_attribute("attributes", AttributeType::Complex)
                .multi_valued(true)
                .required(true)
                .sub_attribute(
                    read_only_attribute("name", AttributeType::String)
                        .required(true)
                        .case_exact(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("type", AttributeType::String)
                        .required(true)
                        .canonical_values([
                            "string",
                            "complex",
                            "boolean",
                            "decimal",
                            "integer",
                            "dateTime",
                            "reference",
                            "binary",
                        ])
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("multiValued", AttributeType::Boolean)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("description", AttributeType::String)
                        .case_exact(true)
                        .build(),
                )
                .sub_attribute(read_only_attribute("required", AttributeType::Boolean).build())
                .sub_attribute(
                    read_only_attribute("canonicalValues", AttributeType::String)
                        .multi_valued(true)
                        .case_exact(true)
                        .build(),
                )
                .sub_attribute(read_only_attribute("caseExact", AttributeType::Boolean).build())
                .sub_attribute(
                    read_only_attribute("mutability", AttributeType::String)
                        .case_exact(true)
                        .canonical_values(["readOnly", "readWrite", "immutable", "writeOnly"])
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("returned", AttributeType::String)
                        .case_exact(true)
                        .canonical_values(["always", "never", "default", "request"])
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("uniqueness", AttributeType::String)
                        .case_exact(true)
                        .canonical_values(["none", "server", "global"])
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("referenceTypes", AttributeType::String)
                        .multi_valued(true)
                        .case_exact(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("subAttributes", AttributeType::Complex)
                        .multi_valued(true)
                        .build(),
                )
                .build(),
        ],
    }
}

fn resource_type_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::RESOURCE_TYPE_SCHEMA.to_owned(),
        name: "ResourceType".to_owned(),
        description: Some("Specifies the schema that describes a SCIM resource type".to_owned()),
        attributes: vec![
            schemas_attribute(),
            read_only_attribute("id", AttributeType::String).build(),
            read_only_attribute("name", AttributeType::String)
                .required(true)
                .build(),
            read_only_attribute("description", AttributeType::String).build(),
            read_only_attribute("endpoint", AttributeType::Reference)
                .required(true)
                .reference_type("uri")
                .build(),
            read_only_attribute("schema", AttributeType::Reference)
                .required(true)
                .case_exact(true)
                .reference_type("uri")
                .build(),
            read_only_attribute("schemaExtensions", AttributeType::Complex)
                .multi_valued(true)
                .sub_attribute(
                    read_only_attribute("schema", AttributeType::Reference)
                        .required(true)
                        .case_exact(true)
                        .reference_type("uri")
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("required", AttributeType::Boolean)
                        .required(true)
                        .build(),
                )
                .build(),
        ],
    }
}

fn service_provider_config_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::SERVICE_PROVIDER_CONFIG_SCHEMA.to_owned(),
        name: "Service Provider Configuration".to_owned(),
        description: Some(
            "Schema for representing the service provider's configuration".to_owned(),
        ),
        attributes: vec![
            schemas_attribute(),
            read_only_attribute("documentationUri", AttributeType::Reference)
                .reference_type("external")
                .build(),
            supported_config_attribute("patch"),
            read_only_attribute("bulk", AttributeType::Complex)
                .required(true)
                .sub_attribute(supported_sub_attribute())
                .sub_attribute(
                    read_only_attribute("maxOperations", AttributeType::Integer)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("maxPayloadSize", AttributeType::Integer)
                        .required(true)
                        .build(),
                )
                .build(),
            read_only_attribute("filter", AttributeType::Complex)
                .required(true)
                .sub_attribute(supported_sub_attribute())
                .sub_attribute(
                    read_only_attribute("maxResults", AttributeType::Integer)
                        .required(true)
                        .build(),
                )
                .build(),
            supported_config_attribute("changePassword"),
            supported_config_attribute("sort"),
            supported_config_attribute("etag"),
            read_only_attribute("authenticationSchemes", AttributeType::Complex)
                .multi_valued(true)
                .required(true)
                .sub_attribute(
                    read_only_attribute("type", AttributeType::String)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("name", AttributeType::String)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("description", AttributeType::String)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("specUri", AttributeType::Reference)
                        .reference_type("external")
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("documentationUri", AttributeType::Reference)
                        .reference_type("external")
                        .build(),
                )
                .sub_attribute(read_only_attribute("primary", AttributeType::Boolean).build())
                .build(),
            meta_attribute(),
        ],
    }
}

fn schemas_attribute() -> SchemaAttribute {
    SchemaAttribute::builder("schemas", AttributeType::String)
        .multi_valued(true)
        .required(true)
        .case_exact(true)
        .build()
}

fn read_only_attribute(
    name: &str,
    attribute_type: AttributeType,
) -> crate::v2::schema::SchemaAttributeBuilder {
    SchemaAttribute::builder(name, attribute_type).mutability(Mutability::ReadOnly)
}

fn supported_config_attribute(name: &str) -> SchemaAttribute {
    read_only_attribute(name, AttributeType::Complex)
        .required(true)
        .sub_attribute(supported_sub_attribute())
        .build()
}

fn supported_sub_attribute() -> SchemaAttribute {
    read_only_attribute("supported", AttributeType::Boolean)
        .required(true)
        .build()
}

fn meta_attribute() -> SchemaAttribute {
    read_only_attribute("meta", AttributeType::Complex)
        .sub_attribute(SchemaAttribute::builder("resourceType", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("created", AttributeType::DateTime).build())
        .sub_attribute(SchemaAttribute::builder("lastModified", AttributeType::DateTime).build())
        .sub_attribute(
            SchemaAttribute::builder("location", AttributeType::Reference)
                .reference_type("uri")
                .build(),
        )
        .sub_attribute(SchemaAttribute::builder("version", AttributeType::String).build())
        .build()
}

fn multi_valued_typed_attribute(name: &str, canonical_types: &[&str]) -> SchemaAttribute {
    multi_valued_typed_attribute_with_value(
        name,
        canonical_types,
        SchemaAttribute::builder("value", AttributeType::String).build(),
    )
}

fn multi_valued_typed_attribute_with_value(
    name: &str,
    canonical_types: &[&str],
    value_attribute: SchemaAttribute,
) -> SchemaAttribute {
    let mut type_builder = SchemaAttribute::builder("type", AttributeType::String);
    if !canonical_types.is_empty() {
        type_builder = type_builder.canonical_values(canonical_types.iter().copied());
    }

    SchemaAttribute::builder(name, AttributeType::Complex)
        .multi_valued(true)
        .sub_attribute(value_attribute)
        .sub_attribute(SchemaAttribute::builder("display", AttributeType::String).build())
        .sub_attribute(type_builder.build())
        .sub_attribute(SchemaAttribute::builder("primary", AttributeType::Boolean).build())
        .build()
}

fn address_attribute() -> SchemaAttribute {
    SchemaAttribute::builder("addresses", AttributeType::Complex)
        .multi_valued(true)
        .sub_attribute(SchemaAttribute::builder("formatted", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("streetAddress", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("locality", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("region", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("postalCode", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("country", AttributeType::String).build())
        .sub_attribute(
            SchemaAttribute::builder("type", AttributeType::String)
                .canonical_values(["work", "home", "other"])
                .build(),
        )
        .sub_attribute(SchemaAttribute::builder("primary", AttributeType::Boolean).build())
        .build()
}
