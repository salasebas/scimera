use scimera::v2::{PatchApplier, PatchRequest, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("ada@example.com")
        .display_name("Ada Lovelace")
        .active(true)
        .build();

    let patch = PatchRequest::from_json_str(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{
                "op": "replace",
                "path": "displayName",
                "value": "Countess of Lovelace"
            }]
        }"#,
    )?;
    PatchApplier::new().apply_validated_to_user(&mut user, patch)?;

    assert_eq!(user.display_name.as_deref(), Some("Countess of Lovelace"));
    Ok(())
}
