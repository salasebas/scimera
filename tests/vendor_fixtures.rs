use scim_rs::v2::{CompatibilityProfile, SchemaRegistry, ScimConfig, User};
use serde_json::Value;

fn fixture(body: &str) -> Result<serde_json::Value, serde_json::Error> {
    serde_json::from_str(body)
}

#[test]
fn accepts_jumpcloud_create_user_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let value = fixture(include_str!(
        "../fixtures/vendors/jumpcloud_create_user.json"
    ))?;
    let user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("testuser@example.io"));
    assert_eq!(user.emails.len(), 1);
    SchemaRegistry::scim_v2().validate_user(&user)?;
    Ok(())
}

#[test]
fn accepts_jumpcloud_full_put_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let value = fixture(include_str!(
        "../fixtures/vendors/jumpcloud_put_user_full.json"
    ))?;
    let user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("john.doe@example.com"));
    assert_eq!(
        user.enterprise_user()?
            .and_then(|enterprise| enterprise.department),
        Some("C-Suite".to_owned())
    );
    SchemaRegistry::scim_v2().validate_user(&user)?;
    Ok(())
}

#[test]
fn normalizes_jumpcloud_null_multi_valued_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let mut value = fixture(include_str!(
        "../fixtures/vendors/jumpcloud_put_user_minimal.json"
    ))?;
    assert!(serde_json::from_value::<User>(value.clone()).is_err());

    let mut strict_value = value.clone();
    ScimConfig::new().normalize_resource(&mut strict_value);
    assert_eq!(strict_value["emails"], Value::Null);
    assert!(serde_json::from_value::<User>(strict_value).is_err());

    ScimConfig::new()
        .profile(CompatibilityProfile::Custom("jumpcloud".to_owned()))
        .normalize_resource(&mut value);
    let user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("testuser@example.io"));
    assert!(user.emails.is_empty());
    SchemaRegistry::scim_v2().validate_user(&user)?;
    Ok(())
}

#[test]
fn normalizes_entra_string_primary_values() -> Result<(), Box<dyn std::error::Error>> {
    let mut value = fixture(include_str!(
        "../fixtures/vendors/entra_user_creation_test.json"
    ))?;
    assert!(serde_json::from_value::<User>(value.clone()).is_err());

    let mut non_entra_value = value.clone();
    ScimConfig::new()
        .profile(CompatibilityProfile::Custom("entra-like".to_owned()))
        .normalize_resource(&mut non_entra_value);
    assert_eq!(non_entra_value["roles"][0]["primary"], "True");
    assert!(serde_json::from_value::<User>(non_entra_value).is_err());

    ScimConfig::new()
        .profile(CompatibilityProfile::MicrosoftEntra)
        .normalize_resource(&mut value);
    let user: User = serde_json::from_value(value)?;

    assert_eq!(user.user_name(), Some("isaias@bode.ca"));
    assert_eq!(user.roles[0].primary, Some(true));
    assert_eq!(
        user.enterprise_user()?
            .and_then(|enterprise| enterprise.employee_number),
        Some("LLQMUPKSPYGA".to_owned())
    );
    SchemaRegistry::scim_v2()
        .validator()
        .mode(scim_rs::v2::ValidationMode::Strict)
        .validate_user(&user)?;
    Ok(())
}
