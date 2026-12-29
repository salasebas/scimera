use super::*;

pub(in crate::v2::schema) fn group_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::CORE_GROUP_SCHEMA.to_owned(),
        name: Some("Group".to_owned()),
        description: Some("Group".to_owned()),
        meta: Some(schema_meta()),
        attributes: vec![
            schemas_attribute().build(),
            id_attribute().build(),
            SchemaAttribute::builder("externalId", AttributeType::String)
                .case_exact(true)
                .build(),
            meta_attribute(),
            SchemaAttribute::builder("displayName", AttributeType::String)
                .required(true)
                .build(),
            SchemaAttribute::builder("members", AttributeType::Complex)
                .multi_valued(true)
                .sub_attribute(
                    SchemaAttribute::builder("value", AttributeType::String)
                        .case_exact(true)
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
                .sub_attribute(
                    SchemaAttribute::builder("display", AttributeType::String)
                        .mutability(Mutability::Immutable)
                        .build(),
                )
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
