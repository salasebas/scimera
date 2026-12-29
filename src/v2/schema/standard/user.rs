use super::*;

pub(in crate::v2::schema) fn user_schema() -> Schema {
    Schema {
        schemas: vec![crate::v2::SCHEMA_SCHEMA.to_owned()],
        id: crate::v2::CORE_USER_SCHEMA.to_owned(),
        name: Some("User".to_owned()),
        description: Some("User Account".to_owned()),
        meta: Some(schema_meta()),
        attributes: vec![
            schemas_attribute().build(),
            resource_id_attribute(),
            external_id_attribute(),
            meta_attribute(),
            attribute(
                "userName",
                AttributeType::String,
                "Unique identifier for the User, typically used by the user to directly \
                 authenticate to the service provider. Each User MUST include a non-empty \
                 userName value. This identifier MUST be unique across the service provider's \
                 entire set of Users.",
            )
            .required(true)
            .uniqueness(Uniqueness::Server)
            .build(),
            attribute(
                "name",
                AttributeType::Complex,
                "The components of the user's real name. Providers MAY return just the full name \
                 as a single string in the formatted sub-attribute, or they MAY return just the \
                 individual component attributes using the other sub-attributes, or they MAY \
                 return both. If both variants are returned, they SHOULD be describing the same \
                 name, with the formatted name indicating how the component attributes should be \
                 combined.",
            )
            .sub_attribute(
                attribute(
                    "formatted",
                    AttributeType::String,
                    "The full name, including all middle names, titles, and suffixes as \
                     appropriate, formatted for display (e.g., 'Ms. Barbara J Jensen, III').",
                )
                .build(),
            )
            .sub_attribute(
                attribute(
                    "familyName",
                    AttributeType::String,
                    "The family name of the User, or last name in most Western languages (e.g., \
                     'Jensen' given the full name 'Ms. Barbara J Jensen, III').",
                )
                .build(),
            )
            .sub_attribute(
                attribute(
                    "givenName",
                    AttributeType::String,
                    "The given name of the User, or first name in most Western languages (e.g., \
                     'Barbara' given the full name 'Ms. Barbara J Jensen, III').",
                )
                .build(),
            )
            .sub_attribute(
                attribute(
                    "middleName",
                    AttributeType::String,
                    "The middle name(s) of the User (e.g., 'Jane' given the full name 'Ms. \
                     Barbara J Jensen, III').",
                )
                .build(),
            )
            .sub_attribute(
                attribute(
                    "honorificPrefix",
                    AttributeType::String,
                    "The honorific prefix(es) of the User, or title in most Western languages \
                     (e.g., 'Ms.' given the full name 'Ms. Barbara J Jensen, III').",
                )
                .build(),
            )
            .sub_attribute(
                attribute(
                    "honorificSuffix",
                    AttributeType::String,
                    "The honorific suffix(es) of the User, or suffix in most Western languages \
                     (e.g., 'III' given the full name 'Ms. Barbara J Jensen, III').",
                )
                .build(),
            )
            .build(),
            attribute(
                "displayName",
                AttributeType::String,
                "The name of the User, suitable for display to end-users. The name SHOULD be the \
                 full name of the User being described, if known.",
            )
            .build(),
            attribute(
                "nickName",
                AttributeType::String,
                "The casual way to address the user in real life, e.g., 'Bob' or 'Bobby' instead \
                 of 'Robert'. This attribute SHOULD NOT be used to represent a User's username \
                 (e.g., 'bjensen' or 'mpepperidge').",
            )
            .build(),
            attribute(
                "profileUrl",
                AttributeType::Reference,
                "A fully qualified URL pointing to a page representing the User's online profile.",
            )
            .reference_type("external")
            .build(),
            attribute(
                "title",
                AttributeType::String,
                "The user's title, such as \"Vice President.\"",
            )
            .build(),
            attribute(
                "userType",
                AttributeType::String,
                "Used to identify the relationship between the organization and the user. Typical \
                 values used might be 'Contractor', 'Employee', 'Intern', 'Temp', 'External', and \
                 'Unknown', but any value may be used.",
            )
            .build(),
            attribute(
                "preferredLanguage",
                AttributeType::String,
                "Indicates the User's preferred written or spoken language. Generally used for \
                 selecting a localized user interface.",
            )
            .build(),
            attribute(
                "locale",
                AttributeType::String,
                "Used to indicate the User's default location for purposes of localizing items \
                 such as currency, date time format, or numerical representations.",
            )
            .build(),
            attribute(
                "timezone",
                AttributeType::String,
                "The User's time zone in the 'Olson' time zone database format, e.g., \
                 'America/Los_Angeles'.",
            )
            .build(),
            attribute(
                "active",
                AttributeType::Boolean,
                "A Boolean value indicating the User's administrative status.",
            )
            .build(),
            attribute(
                "password",
                AttributeType::String,
                "The User's cleartext password. This attribute is intended to be used as a means \
                 to specify an initial password when creating a new User or to reset an existing \
                 User's password.",
            )
            .mutability(Mutability::WriteOnly)
            .returned(Returned::Never)
            .case_exact(true)
            .build(),
            MultiValued {
                name: "emails",
                description:
                    "Email addresses for the user. The value SHOULD be canonicalized by the \
                     service provider, e.g., 'bjensen@example.com' instead of \
                     'bjensen@EXAMPLE.COM'. Canonical type values of 'work', 'home', and 'other'.",
                value: attribute(
                    "value",
                    AttributeType::String,
                    "Email addresses for the user. The value SHOULD be canonicalized by the \
                     service provider, e.g., 'bjensen@example.com' instead of \
                     'bjensen@EXAMPLE.COM'. Canonical type values of 'work', 'home', and 'other'.",
                )
                .build(),
                type_description:
                    "A label indicating the attribute's function, e.g., 'work' or 'home'.",
                canonical_types: &["work", "home", "other"],
                primary_examples: ", e.g., the preferred mailing address or primary email address",
            }
            .build(),
            MultiValued {
                name: "phoneNumbers",
                description:
                    "Phone numbers for the User. The value SHOULD be canonicalized by the service \
                     provider according to the format specified in RFC 3966, e.g., \
                     'tel:+1-201-555-0123'. Canonical type values of 'work', 'home', 'mobile', \
                     'fax', 'pager', and 'other'.",
                value: attribute("value", AttributeType::String, "Phone number of the User.")
                    .build(),
                type_description:
                    "A label indicating the attribute's function, e.g., 'work', 'home', 'mobile'.",
                canonical_types: &["work", "home", "mobile", "fax", "pager", "other"],
                primary_examples: ", e.g., the preferred phone number or primary phone number",
            }
            .build(),
            MultiValued {
                name: "ims",
                description: "Instant messaging addresses for the User.",
                value: attribute(
                    "value",
                    AttributeType::String,
                    "Instant messaging address for the User.",
                )
                .build(),
                type_description:
                    "A label indicating the attribute's function, e.g., 'aim', 'gtalk', 'xmpp'.",
                canonical_types: &[
                    "aim", "gtalk", "icq", "xmpp", "msn", "skype", "qq", "yahoo", "other",
                ],
                primary_examples: ", e.g., the preferred messenger or primary messenger",
            }
            .build(),
            MultiValued {
                name: "photos",
                description: "URLs of photos of the User.",
                value: attribute(
                    "value",
                    AttributeType::Reference,
                    "URL of a photo of the User.",
                )
                .reference_type("external")
                .build(),
                type_description:
                    "A label indicating the attribute's function, i.e., 'photo' or 'thumbnail'.",
                canonical_types: &["photo", "thumbnail"],
                primary_examples: ", e.g., the preferred photo or thumbnail",
            }
            .build(),
            address_attribute(),
            MultiValued {
                name: "entitlements",
                description:
                    "A list of entitlements for the User that represent a thing the User has.",
                value: attribute(
                    "value",
                    AttributeType::String,
                    "The value of an entitlement.",
                )
                .build(),
                type_description: "A label indicating the attribute's function.",
                canonical_types: &[],
                primary_examples: "",
            }
            .build(),
            MultiValued {
                name: "roles",
                description:
                    "A list of roles for the User that collectively represent who the User is, \
                     e.g., 'Student', 'Faculty'.",
                value: attribute("value", AttributeType::String, "The value of a role.").build(),
                type_description: "A label indicating the attribute's function.",
                canonical_types: &[],
                primary_examples: "",
            }
            .build(),
            MultiValued {
                name: "x509Certificates",
                description: "A list of certificates issued to the User.",
                value: attribute(
                    "value",
                    AttributeType::Binary,
                    "The value of an X.509 certificate.",
                )
                .build(),
                type_description: "A label indicating the attribute's function.",
                canonical_types: &[],
                primary_examples: "",
            }
            .build(),
            attribute(
                "groups",
                AttributeType::Complex,
                "A list of groups to which the user belongs, either through direct membership, \
                 through nested groups, or dynamically calculated.",
            )
            .multi_valued(true)
            .mutability(Mutability::ReadOnly)
            .sub_attribute(
                attribute(
                    "value",
                    AttributeType::String,
                    "The identifier of the User's group.",
                )
                .case_exact(true)
                .mutability(Mutability::ReadOnly)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "$ref",
                    AttributeType::Reference,
                    "The URI of the corresponding 'Group' resource to which the user belongs.",
                )
                .reference_type("Group")
                .mutability(Mutability::ReadOnly)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "display",
                    AttributeType::String,
                    "A human-readable name, primarily used for display purposes.",
                )
                .mutability(Mutability::ReadOnly)
                .build(),
            )
            .sub_attribute(
                attribute(
                    "type",
                    AttributeType::String,
                    "A label indicating the attribute's function, e.g., 'direct' or \
                     'indirect'.",
                )
                .canonical_values(["direct", "indirect"])
                .mutability(Mutability::ReadOnly)
                .build(),
            )
            .build(),
        ],
    }
}
