use scimera::v2::{
    schema_free, AttributeType, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError,
    CORE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};

pub(crate) const BADGE_SCHEMA: &str = "urn:example:params:scim:schemas:extension:badge:2.0:User";

pub(crate) fn registry_with_license_extension(
    urn: &str,
) -> Result<SchemaRegistry, Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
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

pub(crate) fn patch_body(operations: &Value) -> String {
    json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string()
}

pub(crate) fn patched(
    scim: &Scim,
    resource: &Value,
    operations: &Value,
) -> Result<Value, ScimError> {
    let mut patched = resource.clone();
    let result = scim.patch(patch_body(operations))?.apply(&mut patched);
    if result.is_err() {
        assert_eq!(&patched, resource, "a failed PATCH must not change");
    }
    result.map(|()| patched)
}

pub(crate) fn patched_schema_free(
    resource: &Value,
    operations: &Value,
) -> Result<Value, ScimError> {
    let mut patched = resource.clone();
    let patch = Scim::default().patch(patch_body(operations))?;
    let result = schema_free::apply_patch(&patch, &mut patched);
    if result.is_err() {
        assert_eq!(&patched, resource, "a failed PATCH must not change");
    }
    result.map(|()| patched)
}

pub(crate) fn badge_user(badge: &Value) -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, BADGE_SCHEMA],
        "userName": "bjensen",
        BADGE_SCHEMA: badge
    })
}
