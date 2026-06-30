use scim_rs::v2::{
    schema::{Mutability, SchemaAttribute},
    AttributeType, PatchApplier, PatchRequest, Schema, SchemaRegistry, ScimType, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA,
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

#[test]
fn schema_aware_pathless_patch_rejects_read_only_extension_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "userName": "bjensen@example.com",
        ENTERPRISE_USER_SCHEMA: {
            "manager": {
                "value": "manager-1",
                "displayName": "Original Manager"
            }
        }
    });
    let original = user.clone();
    let patch: PatchRequest = serde_json::from_value(json!({
        "Operations": [
            {
                "op": "replace",
                "value": {
                    ENTERPRISE_USER_SCHEMA: {
                        "manager": {
                            "value": "manager-1",
                            "displayName": "Changed Manager"
                        }
                    }
                }
            }
        ]
    }))?;

    let error = PatchApplier::new()
        .schema_registry(SchemaRegistry::scim_v2())
        .apply_json(&mut user, patch)
        .err()
        .ok_or_else(|| std::io::Error::other("expected mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(user, original);
    Ok(())
}
