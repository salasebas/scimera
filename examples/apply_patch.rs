use scim_rs::v2::{PatchApplier, PatchRequest, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut user = User::builder()
        .id("usr_123")
        .user_name("old@example.com")
        .active(true)
        .build()?;

    let patch_json = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {
                "op": "replace",
                "path": "userName",
                "value": "new@example.com"
            }
        ]
    });

    let patch: PatchRequest = serde_json::from_value(patch_json)?;
    PatchApplier::new().apply_validated_to_user(&mut user, patch)?;

    assert_eq!(user.user_name(), Some("new@example.com"));
    Ok(())
}
