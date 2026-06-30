use scim_rs::v2::{
    schema::{Mutability, SchemaAttribute},
    AttributeType, PatchApplier, PatchRequest, Schema, SchemaRegistry,
};
use serde_json::json;
#[test]
fn schema_aware_pathless_patch_rejects_immutable_extension_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_extension(
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("customerId", AttributeType::String)
                    .mutability(Mutability::Immutable)
                    .build(),
            )
            .build()?,
    )?;

    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", urn],
        "userName": "bjensen@example.com",
        urn: {
            "customerId": "cus_old"
        }
    });
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    urn: {
                        "customerId": "cus_new"
                    }
                }
            }
        ]
    }))?;

    let result = PatchApplier::new()
        .schema_registry(registry)
        .apply_json(&mut user, patch);

    assert!(result.is_err());
    assert_eq!(user[urn]["customerId"], "cus_old");
    Ok(())
}
