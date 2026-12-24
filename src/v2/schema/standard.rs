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

fn schemas_attribute() -> SchemaAttributeBuilder {
    SchemaAttribute::builder("schemas", AttributeType::String)
        .multi_valued(true)
        .required(true)
        .case_exact(true)
        .returned(Returned::Always)
}

fn id_attribute() -> SchemaAttributeBuilder {
    read_only_attribute("id", AttributeType::String)
        .returned(Returned::Always)
        .case_exact(true)
        .uniqueness(Uniqueness::Server)
}

fn read_only_attribute(name: &str, attribute_type: AttributeType) -> SchemaAttributeBuilder {
    SchemaAttribute::builder(name, attribute_type).mutability(Mutability::ReadOnly)
}

fn supported_config_attribute(name: &str) -> SchemaAttribute {
    read_only_attribute(name, AttributeType::Complex)
        .required(true)
        .sub_attribute(supported_sub_attribute())
        .build()
}

fn supported_sub_attribute() -> SchemaAttribute {
    read_only_attribute("supported", AttributeType::Boolean)
        .required(true)
        .build()
}

fn meta_attribute() -> SchemaAttribute {
    read_only_attribute("meta", AttributeType::Complex)
        .sub_attribute(
            read_only_attribute("resourceType", AttributeType::String)
                .case_exact(true)
                .build(),
        )
        .sub_attribute(read_only_attribute("created", AttributeType::DateTime).build())
        .sub_attribute(read_only_attribute("lastModified", AttributeType::DateTime).build())
        .sub_attribute(
            read_only_attribute("location", AttributeType::Reference)
                .reference_type("uri")
                .build(),
        )
        .sub_attribute(
            read_only_attribute("version", AttributeType::String)
                .case_exact(true)
                .build(),
        )
        .build()
}

fn schema_meta() -> Meta {
    Meta::for_kind(ResourceKind::Schema)
}

fn multi_valued_typed_attribute(name: &str, canonical_types: &[&str]) -> SchemaAttribute {
    multi_valued_typed_attribute_with_value(
        name,
        canonical_types,
        SchemaAttribute::builder("value", AttributeType::String).build(),
    )
}

fn multi_valued_typed_attribute_with_value(
    name: &str,
    canonical_types: &[&str],
    value_attribute: SchemaAttribute,
) -> SchemaAttribute {
    let mut type_builder = SchemaAttribute::builder("type", AttributeType::String);
    if !canonical_types.is_empty() {
        type_builder = type_builder.canonical_values(canonical_types.iter().copied());
    }

    SchemaAttribute::builder(name, AttributeType::Complex)
        .multi_valued(true)
        .sub_attribute(value_attribute)
        .sub_attribute(SchemaAttribute::builder("display", AttributeType::String).build())
        .sub_attribute(type_builder.build())
        .sub_attribute(SchemaAttribute::builder("primary", AttributeType::Boolean).build())
        .build()
}

fn address_attribute() -> SchemaAttribute {
    SchemaAttribute::builder("addresses", AttributeType::Complex)
        .multi_valued(true)
        .sub_attribute(SchemaAttribute::builder("formatted", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("streetAddress", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("locality", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("region", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("postalCode", AttributeType::String).build())
        .sub_attribute(SchemaAttribute::builder("country", AttributeType::String).build())
        .sub_attribute(
            SchemaAttribute::builder("type", AttributeType::String)
                .canonical_values(["work", "home", "other"])
                .build(),
        )
        .sub_attribute(SchemaAttribute::builder("primary", AttributeType::Boolean).build())
        .build()
}
