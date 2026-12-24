use scimera::v2::{Scim, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let mut user = User::builder()
        .id("usr_123")
        .user_name("ada@example.com")
        .display_name("Ada Lovelace")
        .active(true)
        .build();

    let patch = scim.patch(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{
                "op": "replace",
                "path": "displayName",
                "value": "Countess of Lovelace"
            }]
        }"#,
    )?;
    patch.apply(&mut user)?;
    assert_eq!(user.display_name.as_deref(), Some("Countess of Lovelace"));

    let rejected = scim.patch(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [
                {"op": "replace", "path": "active", "value": false},
                {"op": "replace", "path": "id", "value": "usr_456"}
            ]
        }"#,
    )?;
    assert!(rejected.apply(&mut user).is_err());
    assert_eq!(user.active, Some(true));
    Ok(())
}
