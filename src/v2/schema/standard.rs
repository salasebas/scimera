//! Standard SCIM v2 schema builders.

use crate::v2::{
    schema::{
        AttributeType, Mutability, Returned, SchemaAttribute, SchemaAttributeBuilder, Uniqueness,
    },
    Meta, ResourceKind, Schema,
};

mod discovery;
mod enterprise;
mod group;
mod user;

pub(super) use discovery::{resource_type_schema, schema_schema, service_provider_config_schema};
pub(super) use enterprise::enterprise_user_schema;
pub(super) use group::group_schema;
pub(super) use user::user_schema;

fn attribute(
    name: &str,
    attribute_type: AttributeType,
    description: &str,
) -> SchemaAttributeBuilder {
    SchemaAttribute::builder(name, attribute_type).description(description)
}

fn read_only_attribute(
    name: &str,
    attribute_type: AttributeType,
    description: &str,
) -> SchemaAttributeBuilder {
    attribute(name, attribute_type, description).mutability(Mutability::ReadOnly)
}

fn schemas_attribute() -> SchemaAttributeBuilder {
    attribute(
        "schemas",
        AttributeType::String,
        "An array of Strings containing URIs that are used to indicate the namespaces of the SCIM \
         schemas that define the attributes present in the current JSON structure.",
    )
    .multi_valued(true)
    .required(true)
    .case_exact(true)
    .returned(Returned::Always)
}

fn id_attribute(description: &str) -> SchemaAttributeBuilder {
    read_only_attribute("id", AttributeType::String, description)
        .returned(Returned::Always)
        .case_exact(true)
        .uniqueness(Uniqueness::Server)
}

fn resource_id_attribute() -> SchemaAttribute {
    id_attribute("A unique identifier for a SCIM resource as defined by the service provider.")
        .build()
}

fn external_id_attribute() -> SchemaAttribute {
    attribute(
        "externalId",
        AttributeType::String,
        "A String that is an identifier for the resource as defined by the provisioning client.",
    )
    .case_exact(true)
    .build()
}

fn supported_config_attribute(name: &str, description: &str) -> SchemaAttribute {
    read_only_attribute(name, AttributeType::Complex, description)
        .required(true)
        .sub_attribute(supported_sub_attribute())
        .build()
}

fn supported_sub_attribute() -> SchemaAttribute {
    read_only_attribute(
        "supported",
        AttributeType::Boolean,
        "A Boolean value specifying whether or not the operation is supported.",
    )
    .required(true)
    .build()
}

fn meta_attribute() -> SchemaAttribute {
    read_only_attribute(
        "meta",
        AttributeType::Complex,
        "A complex attribute containing resource metadata.",
    )
    .sub_attribute(
        read_only_attribute(
            "resourceType",
            AttributeType::String,
            "The name of the resource type of the resource.",
        )
        .case_exact(true)
        .build(),
    )
    .sub_attribute(
        read_only_attribute(
            "created",
            AttributeType::DateTime,
            "The 'DateTime' that the resource was added to the service provider.",
        )
        .build(),
    )
    .sub_attribute(
        read_only_attribute(
            "lastModified",
            AttributeType::DateTime,
            "The most recent DateTime that the details of this resource were updated at the \
             service provider.",
        )
        .build(),
    )
    .sub_attribute(
        read_only_attribute(
            "location",
            AttributeType::Reference,
            "The URI of the resource being returned.",
        )
        .reference_type("uri")
        .build(),
    )
    .sub_attribute(
        read_only_attribute(
            "version",
            AttributeType::String,
            "The version of the resource being returned.",
        )
        .case_exact(true)
        .build(),
    )
    .build()
}

fn schema_meta() -> Meta {
    Meta::for_kind(ResourceKind::Schema)
}

struct MultiValued<'a> {
    name: &'a str,
    description: &'a str,
    value: SchemaAttribute,
    type_description: &'a str,
    canonical_types: &'a [&'a str],
    primary_examples: &'a str,
}

impl MultiValued<'_> {
    fn build(self) -> SchemaAttribute {
        attribute(self.name, AttributeType::Complex, self.description)
            .multi_valued(true)
            .sub_attribute(self.value)
            .sub_attribute(
                attribute(
                    "display",
                    AttributeType::String,
                    "A human-readable name, primarily used for display purposes.",
                )
                .build(),
            )
            .sub_attribute(
                attribute("type", AttributeType::String, self.type_description)
                    .canonical_values(self.canonical_types.iter().copied())
                    .build(),
            )
            .sub_attribute(primary_attribute(self.primary_examples).build())
            .build()
    }
}

fn primary_attribute(examples: &str) -> SchemaAttributeBuilder {
    attribute(
        "primary",
        AttributeType::Boolean,
        &format!(
            "A Boolean value indicating the 'primary' or preferred attribute value for this \
             attribute{examples}. The primary attribute value 'true' MUST appear no more than \
             once."
        ),
    )
}

fn address_attribute() -> SchemaAttribute {
    attribute(
        "addresses",
        AttributeType::Complex,
        "A physical mailing address for this User. Canonical type values of 'work', 'home', and \
         'other'. This attribute is a complex type with the following sub-attributes.",
    )
    .multi_valued(true)
    .sub_attribute(
        attribute(
            "formatted",
            AttributeType::String,
            "The full mailing address, formatted for display or use with a mailing label. This \
             attribute MAY contain newlines.",
        )
        .build(),
    )
    .sub_attribute(
        attribute(
            "streetAddress",
            AttributeType::String,
            "The full street address component, which may include house number, street name, P.O. \
             box, and multi-line extended street address information. This attribute MAY contain \
             newlines.",
        )
        .build(),
    )
    .sub_attribute(
        attribute(
            "locality",
            AttributeType::String,
            "The city or locality component.",
        )
        .build(),
    )
    .sub_attribute(
        attribute(
            "region",
            AttributeType::String,
            "The state or region component.",
        )
        .build(),
    )
    .sub_attribute(
        attribute(
            "postalCode",
            AttributeType::String,
            "The zip code or postal code component.",
        )
        .build(),
    )
    .sub_attribute(
        attribute(
            "country",
            AttributeType::String,
            "The country name component.",
        )
        .build(),
    )
    .sub_attribute(
        attribute(
            "type",
            AttributeType::String,
            "A label indicating the attribute's function, e.g., 'work' or 'home'.",
        )
        .canonical_values(["work", "home", "other"])
        .build(),
    )
    .sub_attribute(primary_attribute("").build())
    .build()
}
