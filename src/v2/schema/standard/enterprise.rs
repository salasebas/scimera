use super::*;

pub(in crate::v2::schema) fn enterprise_user_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::ENTERPRISE_USER_SCHEMA.to_owned(),
        name: Some("EnterpriseUser".to_owned()),
        description: Some("Enterprise User extension".to_owned()),
        meta: Some(schema_meta()),
        attributes: vec![
            attribute(
                "employeeNumber",
                AttributeType::String,
                "Numeric or alphanumeric identifier assigned to a person, typically based on \
                 order of hire or association with an organization.",
            )
            .build(),
            attribute(
                "costCenter",
                AttributeType::String,
                "Identifies the name of a cost center.",
            )
            .build(),
            attribute(
                "organization",
                AttributeType::String,
                "Identifies the name of an organization.",
            )
            .build(),
            attribute(
                "division",
                AttributeType::String,
                "Identifies the name of a division.",
            )
            .build(),
            attribute(
                "department",
                AttributeType::String,
                "Identifies the name of a department.",
            )
            .build(),
            attribute(
                "manager",
                AttributeType::Complex,
                "The User's manager. A complex type that optionally allows service providers to \
                 represent organizational hierarchy by referencing the 'id' attribute of another \
                 User.",
            )
            .sub_attribute(
                attribute(
                    "value",
                    AttributeType::String,
                    "The id of the SCIM resource representing the User's manager.",
                )
                .case_exact(true)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "$ref",
                    AttributeType::Reference,
                    "The URI of the SCIM resource representing the User's manager.",
                )
                .reference_type("User")
                .build(),
            )
            .sub_attribute(
                attribute(
                    "displayName",
                    AttributeType::String,
                    "The displayName of the User's manager.",
                )
                .mutability(Mutability::ReadOnly)
                .build(),
            )
            .build(),
        ],
    }
}
