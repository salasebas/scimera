use scimera::v2::{schema_free, Scim, ScimType, PATCH_OP_SCHEMA};
use serde_json::{json, Value};
fn patch_body(operations: Value) -> String {
    json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string()
}

#[test]
fn applies_rfc_add_member_operation() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Tour Guides",
        "members": [
            {
                "display": "Existing Member",
                "$ref": "https://example.com/v2/Users/existing",
                "value": "existing"
            }
        ]
    });
    let body = json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {
                "op": "add",
                "path": "members",
                "value": [
                    {
                        "display": "Babs Jensen",
                        "$ref": "https://example.com/v2/Users/2819c223-7f76-453a-919d-413861904646",
                        "value": "2819c223-7f76-453a-919d-413861904646"
                    }
                ]
            }
        ]
    })
    .to_string();

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut group)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        group["members"][1]["value"],
        "2819c223-7f76-453a-919d-413861904646"
    );
    Ok(())
}

#[test]
fn applies_add_without_path_as_object_merge() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    });
    let body = patch_body(json!([
        {
            "op": "add",
            "value": {
                "emails": [
                    {
                        "value": "babs@jensen.org",
                        "type": "home"
                    }
                ],
                "nickName": "Babs"
            }
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user)?;

    assert_eq!(user["emails"][0]["value"], "babs@jensen.org");
    assert_eq!(user["nickName"], "Babs");
    Ok(())
}

#[test]
fn applies_filtered_member_remove() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [
            {"value": "2819c223-7f76-453a-919d-413861904646", "display": "Babs Jensen"},
            {"value": "08e1d05d-121c-4561-8b96-473d93df9210", "display": "James Smith"}
        ]
    });
    let body = patch_body(json!([
        {
            "op": "remove",
            "path": "members[value eq \"2819c223-7f76-453a-919d-413861904646\"]"
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut group)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        group["members"][0]["value"],
        "08e1d05d-121c-4561-8b96-473d93df9210"
    );
    Ok(())
}

#[test]
fn applies_whole_attribute_remove() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "displayName": "Tour Guides",
        "members": [{"value": "usr_123"}]
    });
    let body = patch_body(json!([
        {"op": "remove", "path": "members"}
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut group)?;

    assert!(group.get("members").is_none());
    Ok(())
}

#[test]
fn applies_filtered_remove_with_compound_filter() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "emails": [
            {"type": "work", "value": "bjensen@example.com"},
            {"type": "home", "value": "babs@jensen.org"}
        ]
    });
    let body = patch_body(json!([
        {
            "op": "remove",
            "path": "emails[type eq \"work\" and value ew \"example.com\"]"
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user)?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(1));
    assert_eq!(user["emails"][0]["type"], "home");
    Ok(())
}

#[test]
fn applies_remove_then_add_sequence() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [{"value": "old"}]
    });
    let body = patch_body(json!([
        {"op": "remove", "path": "members"},
        {
            "op": "add",
            "path": "members",
            "value": [
                {"display": "Babs Jensen", "value": "2819c223-7f76-453a-919d-413861904646"},
                {"display": "James Smith", "value": "08e1d05d-121c-4561-8b96-473d93df9210"}
            ]
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut group)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(group["members"][0]["display"], "Babs Jensen");
    Ok(())
}

#[test]
fn applies_whole_attribute_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [{"value": "old"}]
    });
    let body = patch_body(json!([
        {
            "op": "replace",
            "path": "members",
            "value": [
                {"display": "Babs Jensen", "value": "2819c223-7f76-453a-919d-413861904646"},
                {"display": "James Smith", "value": "08e1d05d-121c-4561-8b96-473d93df9210"}
            ]
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut group)?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(group["members"][1]["display"], "James Smith");
    Ok(())
}

#[test]
fn applies_filtered_complex_value_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "addresses": [
            {"type": "home", "streetAddress": "100 Universal City Plaza"},
            {"type": "work", "streetAddress": "old", "locality": "Old City"}
        ]
    });
    let body = patch_body(json!([
        {
            "op": "replace",
            "path": "addresses[type eq \"work\"]",
            "value": {
                "type": "work",
                "streetAddress": "911 Universal City Plaza",
                "locality": "Hollywood",
                "region": "CA",
                "postalCode": "91608",
                "country": "US",
                "formatted": "911 Universal City Plaza\nHollywood, CA 91608 US",
                "primary": true
            }
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user)?;

    assert_eq!(
        user["addresses"][1]["streetAddress"],
        "911 Universal City Plaza"
    );
    assert_eq!(user["addresses"][1]["primary"], true);
    Ok(())
}

#[test]
fn applies_filtered_sub_attribute_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "addresses": [
            {"type": "home", "streetAddress": "100 Universal City Plaza"},
            {"type": "work", "streetAddress": "old"}
        ]
    });
    let body = patch_body(json!([
        {
            "op": "replace",
            "path": "addresses[type eq \"work\"].streetAddress",
            "value": "1010 Broadway Ave"
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user)?;

    assert_eq!(user["addresses"][1]["streetAddress"], "1010 Broadway Ave");
    Ok(())
}

#[test]
fn applies_replace_without_path_as_object_merge() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [{"value": "old@example.com", "type": "work"}]
    });
    let body = patch_body(json!([
        {
            "op": "replace",
            "value": {
                "emails": [
                    {
                        "value": "bjensen@example.com",
                        "type": "work",
                        "primary": true
                    },
                    {
                        "value": "babs@jensen.org",
                        "type": "home"
                    }
                ],
                "nickName": "Babs"
            }
        }
    ]));

    schema_free::apply_patch(&Scim::default().patch(&body)?, &mut user)?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(2));
    assert_eq!(user["emails"][0]["primary"], true);
    assert_eq!(user["nickName"], "Babs");
    Ok(())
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
