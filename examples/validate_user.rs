use scim_rs::v2::{SchemaRegistry, User, ValidationMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .user_name("sebas@example.com")
        .active(true)
        .build()?;

    SchemaRegistry::scim_v2()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_user(&user)?;

    Ok(())
}
