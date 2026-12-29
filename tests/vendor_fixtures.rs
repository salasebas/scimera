use scimera::v2::{CompatibilityProfile, Group, ResourceOperation, Scim, ScimType, User};
use serde_json::{json, Value};

fn fixture(body: &str) -> Result<serde_json::Value, serde_json::Error> {
    serde_json::from_str(body)
}

fn assert_replaces_after_removing_id(user: &mut User) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let error = scim
        .validate_tolerant(user, ResourceOperation::ReplaceRequest)
        .err()
        .ok_or("expected a readOnly error for id")?;
    assert_eq!(error.scim_type(), Some(ScimType::Mutability));

    user.id = None;
    scim.validate_tolerant(user, ResourceOperation::ReplaceRequest)?;
    Ok(())
}

#[test]
fn accepts_jumpcloud_create_user_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let value = fixture(include_str!(
        "../fixtures/vendors/jumpcloud_create_user.json"
    ))?;
    let user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("testuser@example.io"));
    assert_eq!(user.emails.len(), 1);
    Scim::default().validate_tolerant(&user, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn accepts_jumpcloud_full_put_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let value = fixture(include_str!(
        "../fixtures/vendors/jumpcloud_put_user_full.json"
    ))?;
    let mut user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("john.doe@example.com"));
    assert_eq!(
        user.enterprise_user()
            .and_then(|enterprise| enterprise.department.as_deref()),
        Some("C-Suite")
    );
    assert_replaces_after_removing_id(&mut user)?;
    Ok(())
}

#[test]
fn normalizes_jumpcloud_null_multi_valued_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let mut value = fixture(include_str!(
        "../fixtures/vendors/jumpcloud_put_user_minimal.json"
    ))?;
    assert!(serde_json::from_value::<User>(value.clone()).is_err());

    CompatibilityProfile::Custom("jumpcloud".to_owned()).normalize(&mut value);
    let mut user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("testuser@example.io"));
    assert!(user.emails.is_empty());
    assert_replaces_after_removing_id(&mut user)?;
    Ok(())
}

#[test]
fn normalizes_entra_string_primary_values() -> Result<(), Box<dyn std::error::Error>> {
    let mut value = fixture(include_str!(
        "../fixtures/vendors/entra_user_creation_test.json"
    ))?;
    assert!(serde_json::from_value::<User>(value.clone()).is_err());

    CompatibilityProfile::MicrosoftEntra.normalize(&mut value);
    let user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("isaias@bode.ca"));
    assert_eq!(user.roles[0].primary, Some(true));
    assert_eq!(
        user.enterprise_user()
            .and_then(|enterprise| enterprise.employee_number.as_deref()),
        Some("LLQMUPKSPYGA")
    );
    Scim::default().validate(&user, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn okta_user_and_group_fixtures_are_rfc_shaped_no_ops() -> Result<(), Box<dyn std::error::Error>> {
    let mut user_value = fixture(include_str!("../fixtures/vendors/okta_user_create.json"))?;
    let original_user_value = user_value.clone();
    CompatibilityProfile::Okta.normalize(&mut user_value);
    assert_eq!(user_value, original_user_value);
    let user: User = serde_json::from_value(user_value)?;
    assert_eq!(user.user_name(), Some("ada.lovelace@example.com"));
    Scim::default().validate(&user, ResourceOperation::CreateRequest)?;

    let mut group_value = fixture(include_str!("../fixtures/vendors/okta_group_create.json"))?;
    let original_group_value = group_value.clone();
    CompatibilityProfile::Okta.normalize(&mut group_value);
    assert_eq!(group_value, original_group_value);
    let group: Group = serde_json::from_value(group_value)?;
    assert_eq!(group.display_name(), Some("Engineering"));
    Scim::default().validate(&group, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn okta_group_membership_patch_fixture_applies() -> Result<(), Box<dyn std::error::Error>> {
    let mut group: Group = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "displayName": "Engineering"
    }))?;
    Scim::default()
        .patch(include_str!(
            "../fixtures/vendors/okta_group_patch_members.json"
        ))?
        .apply(&mut group)?;

    assert_eq!(group.members.len(), 1);
    assert_eq!(group.members[0].value.as_deref(), Some("usr_ada"));
    assert_eq!(group.members[0].type_.as_deref(), Some("User"));
    Ok(())
}

#[test]
fn okta_group_rename_patch_fixture_applies() -> Result<(), Box<dyn std::error::Error>> {
    let mut group: Group = serde_json::from_value(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:Group"],
        "id": "grp_engineering",
        "displayName": "Engineering"
    }))?;
    Scim::default()
        .patch(include_str!(
            "../fixtures/vendors/okta_group_patch_rename.json"
        ))?
        .apply(&mut group)?;

    assert_eq!(group.id.as_deref(), Some("grp_engineering"));
    assert_eq!(group.display_name(), Some("Platform Engineering"));
    Ok(())
}

#[test]
fn entra_patch_replace_fixtures_apply() -> Result<(), Box<dyn std::error::Error>> {
    for fixture_body in [
        include_str!("../fixtures/vendors/entra_patch_legacy_replace.json"),
        include_str!("../fixtures/vendors/entra_patch_scim_job_replace.json"),
    ] {
        let mut user: User = serde_json::from_value(json!({
            "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
            "userName": "ada.lovelace@example.com",
            "active": true
        }))?;
        Scim::default().patch(fixture_body)?.apply(&mut user)?;

        assert_eq!(user.active, Some(false));
    }
    Ok(())
}

#[test]
fn onelogin_user_and_group_fixtures_are_rfc_shaped_no_ops() -> Result<(), Box<dyn std::error::Error>>
{
    let mut user_value = fixture(include_str!(
        "../fixtures/vendors/onelogin_user_custom_fields.json"
    ))?;
    let original_user_value = user_value.clone();
    CompatibilityProfile::OneLogin.normalize(&mut user_value);
    assert_eq!(user_value, original_user_value);
    let user: User = serde_json::from_value(user_value)?;
    assert_eq!(user.user_name(), Some("grace.hopper@example.com"));
    assert_eq!(
        user.enterprise_user()
            .and_then(|enterprise| enterprise.department.as_deref()),
        Some("Research")
    );
    Scim::default().validate(&user, ResourceOperation::CreateRequest)?;

    let mut group_value = fixture(include_str!(
        "../fixtures/vendors/onelogin_group_membership.json"
    ))?;
    let original_group_value = group_value.clone();
    CompatibilityProfile::OneLogin.normalize(&mut group_value);
    assert_eq!(group_value, original_group_value);
    let group: Group = serde_json::from_value(group_value)?;
    assert_eq!(group.display_name(), Some("All Employees"));
    assert_eq!(group.members[0].value.as_deref(), Some("usr_grace"));
    Scim::default().validate(&group, ResourceOperation::CreateRequest)?;
    Ok(())
}

#[test]
fn google_workspace_profile_is_documented_no_op() {
    let mut value = json!({
        "emails": null,
        "roles": [{"primary": "True"}]
    });
    CompatibilityProfile::GoogleWorkspace.normalize(&mut value);

    assert_eq!(value["emails"], Value::Null);
    assert_eq!(value["roles"][0]["primary"], "True");
}

#[test]
fn non_entra_profiles_do_not_coerce_string_primary_values() -> Result<(), Box<dyn std::error::Error>>
{
    for profile in [
        CompatibilityProfile::StrictRfc,
        CompatibilityProfile::Okta,
        CompatibilityProfile::GoogleWorkspace,
        CompatibilityProfile::OneLogin,
        CompatibilityProfile::Custom("entra-like".to_owned()),
    ] {
        let mut value = fixture(include_str!(
            "../fixtures/vendors/entra_user_creation_test.json"
        ))?;
        profile.clone().normalize(&mut value);

        assert_eq!(value["roles"][0]["primary"], "True", "{profile:?}");
        assert!(
            serde_json::from_value::<User>(value).is_err(),
            "{profile:?} should not apply Entra primary coercion"
        );
    }
    Ok(())
}

#[test]
fn vendor_no_op_profiles_do_not_apply_custom_null_array_compatibility(
) -> Result<(), Box<dyn std::error::Error>> {
    for profile in [
        CompatibilityProfile::StrictRfc,
        CompatibilityProfile::Okta,
        CompatibilityProfile::GoogleWorkspace,
        CompatibilityProfile::OneLogin,
    ] {
        let mut value = fixture(include_str!(
            "../fixtures/vendors/jumpcloud_put_user_minimal.json"
        ))?;
        profile.clone().normalize(&mut value);

        assert_eq!(value["emails"], Value::Null, "{profile:?}");
        assert!(
            serde_json::from_value::<User>(value).is_err(),
            "{profile:?} should not apply Custom null-array compatibility"
        );
    }
    Ok(())
}
