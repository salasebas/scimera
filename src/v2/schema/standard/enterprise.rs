use super::*;

pub(in crate::v2::schema) fn enterprise_user_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::ENTERPRISE_USER_SCHEMA.to_owned(),
        name: Some("EnterpriseUser".to_owned()),
        description: Some("Enterprise User extension".to_owned()),
        meta: Some(schema_meta()),
        attributes: vec![
            SchemaAttribute::builder("employeeNumber", AttributeType::String).build(),
            SchemaAttribute::builder("costCenter", AttributeType::String).build(),
            SchemaAttribute::builder("organization", AttributeType::String).build(),
            SchemaAttribute::builder("division", AttributeType::String).build(),
            SchemaAttribute::builder("department", AttributeType::String).build(),
            SchemaAttribute::builder("manager", AttributeType::Complex)
                .sub_attribute(
                    SchemaAttribute::builder("value", AttributeType::String)
                        .case_exact(true)
                        .build(),
                )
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
