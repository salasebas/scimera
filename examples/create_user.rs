use scimera::v2::{ETag, Projection, ResourceOperation, Scim, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let body = r#"{
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "userName": "ada@example.com",
        "emails": [{"value": "ada@example.com", "type": "work"}],
        "password": "correct horse battery staple"
    }"#;

    let mut user: User = scim.create(body)?;
    let password = user.password.take();
    assert!(password.is_some());

    user.id = Some("usr_123".into());
    let version = ETag::weak_sha256(&user)?;
    scim.validate(&user, ResourceOperation::Response)?;

    println!("ETag: {version}");
    println!("{}", scim.project(&user, &Projection::default())?);
    Ok(())
}
