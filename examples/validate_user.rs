use scimera::v2::{CompatibilityProfile, ResourceOperation, Scim, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let mut document = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "ada@example.com",
        "emails": [{"value": "ada@example.com", "primary": "True"}]
    });
    CompatibilityProfile::MicrosoftEntra.normalize(&mut document);

    let user: User = serde_json::from_value(document)?;
    scim.validate(&user, ResourceOperation::CreateRequest)?;
    assert_eq!(user.emails[0].primary, Some(true));
    Ok(())
}
