use super::*;

pub(in crate::v2::schema) fn user_schema() -> Schema {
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
