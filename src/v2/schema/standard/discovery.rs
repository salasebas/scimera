use super::*;

pub(in crate::v2::schema) fn schema_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::SCHEMA_SCHEMA.to_owned(),
        name: Some("Schema".to_owned()),
        description: Some("Specifies the schema that describes a SCIM schema".to_owned()),
        meta: Some(schema_meta()),
        attributes: vec![
            schemas_attribute()
                .mutability(Mutability::ReadOnly)
                .returned(Returned::Default)
                .build(),
            id_attribute().required(true).build(),
            read_only_attribute("name", AttributeType::String).build(),
            read_only_attribute("description", AttributeType::String).build(),
            meta_attribute(),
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

pub(in crate::v2::schema) fn resource_type_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::RESOURCE_TYPE_SCHEMA.to_owned(),
        name: Some("ResourceType".to_owned()),
        description: Some("Specifies the schema that describes a SCIM resource type".to_owned()),
        meta: Some(schema_meta()),
        attributes: vec![
            schemas_attribute().mutability(Mutability::ReadOnly).build(),
            id_attribute().build(),
            read_only_attribute("name", AttributeType::String)
                .required(true)
                .case_exact(true)
                .uniqueness(Uniqueness::Server)
                .build(),
            read_only_attribute("description", AttributeType::String).build(),
            read_only_attribute("endpoint", AttributeType::Reference)
                .required(true)
                .uniqueness(Uniqueness::Server)
                .reference_type("uri")
                .build(),
            read_only_attribute("schema", AttributeType::Reference)
                .required(true)
                .reference_type("uri")
                .build(),
            meta_attribute(),
            read_only_attribute("schemaExtensions", AttributeType::Complex)
                .multi_valued(true)
                .sub_attribute(
                    read_only_attribute("schema", AttributeType::Reference)
                        .required(true)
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

pub(in crate::v2::schema) fn service_provider_config_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::SERVICE_PROVIDER_CONFIG_SCHEMA.to_owned(),
        name: Some("Service Provider Configuration".to_owned()),
        description: Some(
            "Schema for representing the service provider's configuration".to_owned(),
        ),
        meta: Some(schema_meta()),
        attributes: vec![
            schemas_attribute().mutability(Mutability::ReadOnly).build(),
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
            read_only_attribute("pagination", AttributeType::Complex)
                .sub_attribute(
                    read_only_attribute("cursor", AttributeType::Boolean)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("index", AttributeType::Boolean)
                        .required(true)
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("defaultPaginationMethod", AttributeType::String)
                        .canonical_values(["cursor", "index"])
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("defaultPageSize", AttributeType::Integer).build(),
                )
                .sub_attribute(read_only_attribute("maxPageSize", AttributeType::Integer).build())
                .sub_attribute(read_only_attribute("cursorTimeout", AttributeType::Integer).build())
                .build(),
            read_only_attribute("securityEvents", AttributeType::Complex)
                .sub_attribute(
                    read_only_attribute("asyncRequest", AttributeType::String)
                        .canonical_values(["none", "long", "request"])
                        .build(),
                )
                .sub_attribute(
                    read_only_attribute("eventUris", AttributeType::String)
                        .multi_valued(true)
                        .case_exact(true)
                        .build(),
                )
                .build(),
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
