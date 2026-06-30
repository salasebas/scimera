use scim_rs::v2::{schema::SchemaAttribute, AttributeType, Schema, SchemaRegistry};

pub(crate) fn registry_with_license_extension(
    urn: &str,
) -> Result<SchemaRegistry, Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(SchemaAttribute::builder("status", AttributeType::String).build())
            .schema_attribute(
                SchemaAttribute::builder("licenses", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(SchemaAttribute::builder("id", AttributeType::String).build())
                    .sub_attribute(
                        SchemaAttribute::builder("serial", AttributeType::String)
                            .case_exact(true)
                            .build(),
                    )
                    .sub_attribute(
                        SchemaAttribute::builder("primary", AttributeType::Boolean).build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    Ok(registry)
}
