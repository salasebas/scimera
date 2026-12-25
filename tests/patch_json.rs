use scimera::v2::{schema_free, Scim, ScimType, PATCH_OP_SCHEMA};
use serde_json::{json, Value};
fn patch_body(operations: Value) -> String {
    json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string()
}

#[test]
fn rejects_pathless_patch_of_read_only_groups() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    });
    let body = patch_body(json!([
        {
            "op": "replace",
            "value": {
                "groups": [{"value": "grp_123"}]
            }
        }
    ]));

    let result = schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user);

    assert!(result.is_err());
    assert!(user.get("groups").is_none());
    Ok(())
}

#[test]
fn filtered_remove_does_not_read_a_nested_value_as_the_item_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({"emails": [{"type": [{"value": "x"}], "value": "a@example.com"}]});
    let original = user.clone();
    let body = patch_body(json!([{"op": "remove", "path": "emails[type co \"x\"]"}]));

    let error = schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user)
        .err()
        .ok_or("expected the filter to be rejected")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    assert_eq!(user, original);
    Ok(())
}
