use scim_rs::v2::{Group, PatchApplier, PatchRequest, User};
use serde_json::{json, Value};

fn apply_fixture(fixture: &str, target: &mut Value) -> Result<(), Box<dyn std::error::Error>> {
    let patch: PatchRequest = serde_json::from_str(fixture)?;
    PatchApplier::schema_free().apply_json(target, patch)?;
    Ok(())
}

fn patch_fixture(fixture: &str) -> Result<PatchRequest, serde_json::Error> {
    serde_json::from_str(fixture)
}

#[test]
fn applies_scim_v2_operation_01_add_group_member() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [
            {
                "display": "Existing Member",
                "value": "existing"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_01.json"),
        &mut group,
    )?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        group["members"][1]["value"],
        "2819c223-7f76-453a-919d-413861904646"
    );
    Ok(())
}

#[test]
fn applies_scim_v2_operation_02_pathless_add() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "userName": "bjensen@example.com"
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_02.json"),
        &mut user,
    )?;

    assert_eq!(user["emails"][0]["value"], "babs@jensen.org");
    assert_eq!(user["nickname"], "Babs");
    Ok(())
}

#[test]
fn applies_scim_v2_operation_03_filtered_member_remove() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [
            {
                "display": "Babs Jensen",
                "value": "2819c223-7f76-...413861904646"
            },
            {
                "display": "James Smith",
                "value": "08e1d05d-121c-4561-8b96-473d93df9210"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_03.json"),
        &mut group,
    )?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(1));
    assert_eq!(group["members"][0]["display"], "James Smith");
    Ok(())
}

#[test]
fn applies_scim_v2_operation_04_whole_member_remove() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [
            {
                "display": "Babs Jensen",
                "value": "2819c223-7f76-453a-919d-413861904646"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_04.json"),
        &mut group,
    )?;

    assert!(group.get("members").is_none());
    Ok(())
}

#[test]
fn applies_scim_v2_operation_05_compound_filtered_email_remove(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "emails": [
            {
                "type": "work",
                "value": "bjensen@example.com"
            },
            {
                "type": "home",
                "value": "babs@jensen.org"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_05.json"),
        &mut user,
    )?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(1));
    assert_eq!(user["emails"][0]["type"], "home");
    Ok(())
}

#[test]
fn applies_scim_v2_operation_06_remove_then_add_members() -> Result<(), Box<dyn std::error::Error>>
{
    let mut group = json!({
        "members": [
            {
                "display": "Old Member",
                "value": "old"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_06.json"),
        &mut group,
    )?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(group["members"][0]["display"], "Babs Jensen");
    assert_eq!(group["members"][1]["display"], "James Smith");
    Ok(())
}

#[test]
fn applies_scim_v2_operation_07_whole_member_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = json!({
        "members": [
            {
                "display": "Old Member",
                "value": "old"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_07.json"),
        &mut group,
    )?;

    assert_eq!(group["members"].as_array().map(Vec::len), Some(2));
    assert_eq!(group["members"][0]["value"], "2819c223...413861904646");
    Ok(())
}

#[test]
fn applies_scim_v2_operation_08_filtered_complex_address_replace(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "addresses": [
            {
                "type": "home",
                "streetAddress": "100 Universal City Plaza"
            },
            {
                "type": "work",
                "streetAddress": "old"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_08.json"),
        &mut user,
    )?;

    assert_eq!(
        user["addresses"][1]["streetAddress"],
        "911 Universal City Plaza"
    );
    assert_eq!(user["addresses"][1]["primary"], true);
    Ok(())
}

#[test]
fn applies_scim_v2_operation_09_filtered_sub_attribute_replace(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "addresses": [
            {
                "type": "home",
                "streetAddress": "100 Universal City Plaza"
            },
            {
                "type": "work",
                "streetAddress": "old"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_09.json"),
        &mut user,
    )?;

    assert_eq!(user["addresses"][1]["streetAddress"], "1010 Broadway Ave");
    Ok(())
}

#[test]
fn applies_scim_v2_operation_10_pathless_replace() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = json!({
        "userName": "bjensen@example.com",
        "emails": [
            {
                "value": "old@example.com",
                "type": "work"
            }
        ]
    });

    apply_fixture(
        include_str!("../fixtures/reference/scim_v2/patch_operations/operations_10.json"),
        &mut user,
    )?;

    assert_eq!(user["emails"].as_array().map(Vec::len), Some(2));
    assert_eq!(user["emails"][0]["primary"], true);
    assert_eq!(user["nickname"], "Babs");
    Ok(())
}

#[test]
fn typed_group_applies_scim_v2_group_patch_fixtures() -> Result<(), Box<dyn std::error::Error>> {
    let applier = PatchApplier::schema_free();

    let mut add_member_group: Group = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Tour Guides",
        "members": [{"display": "Existing Member", "value": "existing"}]
    }))?;
    applier.apply_to_group(
        &mut add_member_group,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_01.json"
        ))?,
    )?;
    assert_eq!(add_member_group.members.len(), 2);
    assert_eq!(
        add_member_group.members[1].value.as_deref(),
        Some("2819c223-7f76-453a-919d-413861904646")
    );

    let mut filtered_remove_group: Group = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Tour Guides",
        "members": [
            {"display": "Babs Jensen", "value": "2819c223-7f76-...413861904646"},
            {"display": "James Smith", "value": "08e1d05d-121c-4561-8b96-473d93df9210"}
        ]
    }))?;
    applier.apply_to_group(
        &mut filtered_remove_group,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_03.json"
        ))?,
    )?;
    assert_eq!(filtered_remove_group.members.len(), 1);
    assert_eq!(
        filtered_remove_group.members[0].display.as_deref(),
        Some("James Smith")
    );

    let mut remove_all_group: Group = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Tour Guides",
        "members": [{"display": "Babs Jensen", "value": "2819c223-7f76-453a-919d-413861904646"}]
    }))?;
    applier.apply_to_group(
        &mut remove_all_group,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_04.json"
        ))?,
    )?;
    assert!(remove_all_group.members.is_empty());

    let mut replace_group: Group = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Tour Guides",
        "members": [{"display": "Old Member", "value": "old"}]
    }))?;
    applier.apply_to_group(
        &mut replace_group,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_07.json"
        ))?,
    )?;
    assert_eq!(replace_group.members.len(), 2);
    assert_eq!(
        replace_group.members[0].value.as_deref(),
        Some("2819c223...413861904646")
    );

    Ok(())
}

#[test]
fn typed_user_applies_scim_v2_user_patch_fixtures() -> Result<(), Box<dyn std::error::Error>> {
    let applier = PatchApplier::schema_free();

    let mut pathless_add_user: User = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com"
    }))?;
    applier.apply_to_user(
        &mut pathless_add_user,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_02.json"
        ))?,
    )?;
    assert_eq!(pathless_add_user.emails.len(), 1);
    assert_eq!(
        pathless_add_user.emails[0].value.as_deref(),
        Some("babs@jensen.org")
    );
    assert_eq!(
        pathless_add_user.extensions.get("nickname"),
        Some(&json!("Babs"))
    );

    let mut filtered_email_remove_user: User = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [
            {"type": "work", "value": "bjensen@example.com"},
            {"type": "home", "value": "babs@jensen.org"}
        ]
    }))?;
    applier.apply_to_user(
        &mut filtered_email_remove_user,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_05.json"
        ))?,
    )?;
    assert_eq!(filtered_email_remove_user.emails.len(), 1);
    assert_eq!(
        filtered_email_remove_user.emails[0].type_.as_deref(),
        Some("home")
    );

    let mut address_replace_user: User = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "addresses": [
            {"type": "home", "streetAddress": "100 Universal City Plaza"},
            {"type": "work", "streetAddress": "old"}
        ]
    }))?;
    applier.apply_to_user(
        &mut address_replace_user,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_08.json"
        ))?,
    )?;
    assert_eq!(
        address_replace_user.addresses[1].street_address.as_deref(),
        Some("911 Universal City Plaza")
    );
    assert_eq!(address_replace_user.addresses[1].primary, Some(true));

    applier.apply_to_user(
        &mut address_replace_user,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_09.json"
        ))?,
    )?;
    assert_eq!(
        address_replace_user.addresses[1].street_address.as_deref(),
        Some("1010 Broadway Ave")
    );

    let mut pathless_replace_user: User = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "bjensen@example.com",
        "emails": [{"value": "old@example.com", "type": "work"}]
    }))?;
    applier.apply_to_user(
        &mut pathless_replace_user,
        patch_fixture(include_str!(
            "../fixtures/reference/scim_v2/patch_operations/operations_10.json"
        ))?,
    )?;
    assert_eq!(pathless_replace_user.emails.len(), 2);
    assert_eq!(pathless_replace_user.emails[0].primary, Some(true));
    assert_eq!(
        pathless_replace_user.extensions.get("nickname"),
        Some(&json!("Babs"))
    );

    Ok(())
}
