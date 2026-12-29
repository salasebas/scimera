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
            resource_id_attribute(),
            external_id_attribute(),
            meta_attribute(),
            attribute(
                "displayName",
                AttributeType::String,
                "A human-readable name for the Group.",
            )
            .required(true)
            .build(),
            attribute(
                "members",
                AttributeType::Complex,
                "A list of members of the Group.",
            )
            .multi_valued(true)
            .sub_attribute(
                attribute(
                    "value",
                    AttributeType::String,
                    "Identifier of the member of this Group.",
                )
                .case_exact(true)
                .mutability(Mutability::Immutable)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "$ref",
                    AttributeType::Reference,
                    "The URI corresponding to a SCIM resource that is a member of this Group.",
                )
                .reference_type("User")
                .reference_type("Group")
                .mutability(Mutability::Immutable)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "display",
                    AttributeType::String,
                    "A human-readable name, primarily used for display purposes.",
                )
                .mutability(Mutability::Immutable)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "type",
                    AttributeType::String,
                    "A label indicating the type of resource, e.g., 'User' or 'Group'.",
                )
                .canonical_values(["User", "Group"])
                .mutability(Mutability::Immutable)
                .build(),
            )
            .build(),
        ],
    }
}
