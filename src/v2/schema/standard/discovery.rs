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
            id_attribute(
                "The unique URI of the schema. When applicable, service providers MUST specify \
                 the URI.",
            )
            .required(true)
            .build(),
            read_only_attribute(
                "name",
                AttributeType::String,
                "The schema's human-readable name. When applicable, service providers MUST \
                 specify the name, e.g., 'User'.",
            )
            .build(),
            read_only_attribute(
                "description",
                AttributeType::String,
                "The schema's human-readable description. When applicable, service providers MUST \
                 specify the description.",
            )
            .build(),
            meta_attribute(),
            attribute_definitions(
                "attributes",
                "A complex attribute that includes the attributes of a schema.",
                &[
                    "string",
                    "complex",
                    "boolean",
                    "decimal",
                    "integer",
                    "dateTime",
                    "reference",
                    "binary",
                ],
            )
            .required(true)
            .sub_attribute(
                attribute_definitions(
                    "subAttributes",
                    "Used to define the sub-attributes of a complex attribute.",
                    &[
                        "string",
                        "boolean",
                        "decimal",
                        "integer",
                        "dateTime",
                        "reference",
                        "binary",
                    ],
                )
                .build(),
            )
            .build(),
        ],
    }
}

fn attribute_definitions(name: &str, description: &str, types: &[&str]) -> SchemaAttributeBuilder {
    let type_description = format!(
        "The attribute's data type. Valid values include '{}'.",
        types.join("', '")
    );
    read_only_attribute(name, AttributeType::Complex, description)
        .multi_valued(true)
        .sub_attribute(
            read_only_attribute("name", AttributeType::String, "The attribute's name.")
                .required(true)
                .case_exact(true)
                .build(),
        )
        .sub_attribute(
            read_only_attribute("type", AttributeType::String, &type_description)
                .required(true)
                .canonical_values(types.iter().copied())
                .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "multiValued",
                AttributeType::Boolean,
                "A Boolean value indicating an attribute's plurality.",
            )
            .required(true)
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "description",
                AttributeType::String,
                "A human-readable description of the attribute.",
            )
            .case_exact(true)
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "required",
                AttributeType::Boolean,
                "A boolean value indicating whether or not the attribute is required.",
            )
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "canonicalValues",
                AttributeType::String,
                "A collection of canonical values. When applicable, service providers MUST \
                 specify the canonical types, e.g., 'work', 'home'.",
            )
            .multi_valued(true)
            .case_exact(true)
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "caseExact",
                AttributeType::Boolean,
                "A Boolean value indicating whether or not a string attribute is case sensitive.",
            )
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "mutability",
                AttributeType::String,
                "Indicates whether or not an attribute is modifiable.",
            )
            .case_exact(true)
            .canonical_values(["readOnly", "readWrite", "immutable", "writeOnly"])
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "returned",
                AttributeType::String,
                "Indicates when an attribute is returned in a response (e.g., to a query).",
            )
            .case_exact(true)
            .canonical_values(["always", "never", "default", "request"])
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "uniqueness",
                AttributeType::String,
                "Indicates how unique a value must be.",
            )
            .case_exact(true)
            .canonical_values(["none", "server", "global"])
            .build(),
        )
        .sub_attribute(
            read_only_attribute(
                "referenceTypes",
                AttributeType::String,
                "Used only with an attribute of type 'reference'. Specifies a SCIM resourceType \
                 that a reference attribute MAY refer to, e.g., 'User'.",
            )
            .multi_valued(true)
            .case_exact(true)
            .build(),
        )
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
            id_attribute(
                "The resource type's server unique id. May be the same as the 'name' attribute.",
            )
            .build(),
            read_only_attribute(
                "name",
                AttributeType::String,
                "The resource type name. Service providers MUST specify the name, e.g., 'User' or \
                 'Group'.",
            )
            .required(true)
            .case_exact(true)
            .uniqueness(Uniqueness::Server)
            .build(),
            read_only_attribute(
                "description",
                AttributeType::String,
                "The resource type's human-readable description. When applicable, service \
                 providers MUST specify the description.",
            )
            .build(),
            read_only_attribute(
                "endpoint",
                AttributeType::Reference,
                "The resource type's HTTP-addressable endpoint relative to the Base URL, e.g., \
                 '/Users'.",
            )
            .required(true)
            .uniqueness(Uniqueness::Server)
            .reference_type("uri")
            .build(),
            read_only_attribute(
                "schema",
                AttributeType::Reference,
                "The resource type's primary/base schema URI.",
            )
            .required(true)
            .reference_type("uri")
            .build(),
            meta_attribute(),
            read_only_attribute(
                "schemaExtensions",
                AttributeType::Complex,
                "A list of URIs of the resource type's schema extensions.",
            )
            .multi_valued(true)
            .sub_attribute(
                read_only_attribute(
                    "schema",
                    AttributeType::Reference,
                    "The URI of a schema extension.",
                )
                .required(true)
                .reference_type("uri")
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "required",
                    AttributeType::Boolean,
                    "A Boolean value that specifies whether or not the schema extension is \
                     required for the resource type. If true, a resource of this type MUST \
                     include this schema extension and also include any attributes declared \
                     as required in this schema extension. If false, a resource of this type \
                     MAY omit this schema extension.",
                )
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
            read_only_attribute(
                "documentationUri",
                AttributeType::Reference,
                "An HTTP-addressable URL pointing to the service provider's human-consumable help \
                 documentation.",
            )
            .reference_type("external")
            .build(),
            supported_config_attribute(
                "patch",
                "A complex type that specifies PATCH configuration options.",
            ),
            read_only_attribute(
                "bulk",
                AttributeType::Complex,
                "A complex type that specifies bulk configuration options.",
            )
            .required(true)
            .sub_attribute(supported_sub_attribute())
            .sub_attribute(
                read_only_attribute(
                    "maxOperations",
                    AttributeType::Integer,
                    "An integer value specifying the maximum number of operations.",
                )
                .required(true)
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "maxPayloadSize",
                    AttributeType::Integer,
                    "An integer value specifying the maximum payload size in bytes.",
                )
                .required(true)
                .build(),
            )
            .build(),
            read_only_attribute(
                "filter",
                AttributeType::Complex,
                "A complex type that specifies FILTER options.",
            )
            .required(true)
            .sub_attribute(supported_sub_attribute())
            .sub_attribute(
                read_only_attribute(
                    "maxResults",
                    AttributeType::Integer,
                    "An integer value specifying the maximum number of resources returned in \
                     a response.",
                )
                .required(true)
                .build(),
            )
            .build(),
            supported_config_attribute(
                "changePassword",
                "A complex type that specifies configuration options related to changing a \
                 password.",
            ),
            supported_config_attribute(
                "sort",
                "A complex type that specifies sort result options.",
            ),
            supported_config_attribute(
                "etag",
                "A complex type that specifies ETag configuration options.",
            ),
            read_only_attribute(
                "pagination",
                AttributeType::Complex,
                "A complex type that indicates pagination configuration options.",
            )
            .sub_attribute(
                read_only_attribute(
                    "cursor",
                    AttributeType::Boolean,
                    "A Boolean value specifying support of cursor-based pagination.",
                )
                .required(true)
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "index",
                    AttributeType::Boolean,
                    "A Boolean value specifying support of index-based pagination.",
                )
                .required(true)
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "defaultPaginationMethod",
                    AttributeType::String,
                    "A string value specifying the type of pagination that the service \
                     provider defaults to when the client has not specified which method it \
                     wishes to use. Possible values are 'cursor' and 'index'.",
                )
                .canonical_values(["cursor", "index"])
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "defaultPageSize",
                    AttributeType::Integer,
                    "Positive integer value specifying the default number of results returned \
                     in a page when a count is not specified in the query.",
                )
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "maxPageSize",
                    AttributeType::Integer,
                    "Positive integer specifying the maximum number of results returned in a \
                     page regardless of what is specified for the count in a query. The \
                     maximum number of results returned may be further restricted by other \
                     criteria.",
                )
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "cursorTimeout",
                    AttributeType::Integer,
                    "Positive integer specifying the minimum number of seconds that a cursor \
                     is valid between page requests.",
                )
                .build(),
            )
            .build(),
            read_only_attribute(
                "securityEvents",
                AttributeType::Complex,
                "A SCIM complex attribute that specifies the available capabilities related to \
                 asynchronous Security Events based on RFC 8417.",
            )
            .sub_attribute(
                read_only_attribute(
                    "asyncRequest",
                    AttributeType::String,
                    "A case-insensitive string value specifying one of the following: 'none' \
                     indicates that asynchronous SCIM requests are not supported; 'long' \
                     indicates that the server completes requests asynchronously at the \
                     server's discretion (e.g., based on a max wait time); and 'request' \
                     indicates that the server completes requests asynchronously when \
                     requested by the SCIM client.",
                )
                .canonical_values(["none", "long", "request"])
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "eventUris",
                    AttributeType::String,
                    "A multivalued string listing the SET Event URIs that the server is \
                     capable of generating and delivering via a SET Stream.",
                )
                .multi_valued(true)
                .case_exact(true)
                .build(),
            )
            .build(),
            read_only_attribute(
                "authenticationSchemes",
                AttributeType::Complex,
                "A complex type that specifies supported authentication scheme properties.",
            )
            .multi_valued(true)
            .required(true)
            .sub_attribute(
                read_only_attribute(
                    "type",
                    AttributeType::String,
                    "The authentication scheme. This specification defines the values \
                     'oauth', 'oauth2', 'oauthbearertoken', 'httpbasic', and 'httpdigest'.",
                )
                .required(true)
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "name",
                    AttributeType::String,
                    "The common authentication scheme name, e.g., HTTP Basic.",
                )
                .required(true)
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "description",
                    AttributeType::String,
                    "A description of the authentication scheme.",
                )
                .required(true)
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "specUri",
                    AttributeType::Reference,
                    "An HTTP-addressable URL pointing to the authentication scheme's \
                     specification.",
                )
                .reference_type("external")
                .build(),
            )
            .sub_attribute(
                read_only_attribute(
                    "documentationUri",
                    AttributeType::Reference,
                    "An HTTP-addressable URL pointing to the authentication scheme's usage \
                     documentation.",
                )
                .reference_type("external")
                .build(),
            )
            .sub_attribute(
                primary_attribute("")
                    .mutability(Mutability::ReadOnly)
                    .build(),
            )
            .build(),
            meta_attribute(),
        ],
    }
}
