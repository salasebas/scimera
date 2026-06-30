use super::*;

pub(in crate::v2::schema) fn group_schema() -> Schema {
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
