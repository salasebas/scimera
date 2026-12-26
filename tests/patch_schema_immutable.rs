use scimera::v2::{
    AttributeType, Mutability, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimType,
    CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};
fn patch_body(operations: Value) -> String {
    json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string()
}

#[test]
fn schema_aware_pathless_patch_rejects_immutable_extension_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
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
    let body = patch_body(json!([
        {
            "op": "replace",
            "value": {
                urn: {
                    "customerId": "cus_new"
                }
            }
        }
    ]));

    let result = Scim::new(registry).patch(&body)?.apply(&mut user);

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
    let body = patch_body(json!([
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
    ]));

    let error = Scim::new(SchemaRegistry::scim_v2())
        .patch(&body)?
        .apply(&mut user)
        .err()
        .ok_or_else(|| std::io::Error::other("expected mutability error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(user, original);
    Ok(())
}

#[test]
fn pathless_add_respects_sub_attribute_mutability() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let mut schema = registry
        .get(CORE_USER_SCHEMA)
        .ok_or("missing User schema")?
        .clone();
    let given_name = schema
        .attributes
        .iter_mut()
        .find(|attribute| attribute.name == "name")
        .and_then(|name| {
            name.sub_attributes
                .iter_mut()
                .find(|sub| sub.name == "givenName")
        })
        .ok_or("missing name.givenName")?;
    given_name.mutability = Mutability::Immutable;
    registry.register_schema(schema)?;
    let scim = Scim::new(registry);
    let add = |value: Value| scim.patch(patch_body(json!([{"op": "add", "value": value}])));
    let mut user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen",
        "name": {"givenName": "Old"}
    });

    let original = user.clone();
    let error = add(json!({"name.givenName": "New"}))?
        .apply(&mut user)
        .err()
        .ok_or("expected an immutable sub-attribute error")?;
    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(user, original);

    let mut user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    add(json!({"name.familyName": "Jensen"}))?.apply(&mut user)?;
    assert_eq!(user["name"], json!({"familyName": "Jensen"}));
    add(json!({"name": {"givenName": "New"}}))?.apply(&mut user)?;
    assert_eq!(
        user["name"],
        json!({"givenName": "New", "familyName": "Jensen"})
    );
    Ok(())
}
