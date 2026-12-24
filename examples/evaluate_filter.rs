use scimera::v2::{Scim, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let filter = scim.filter(r#"active eq true and userName co "@example.com""#)?;
    let user = User::builder()
        .user_name("ada@example.com")
        .active(true)
        .build();

    assert!(scim.matches(&filter, &user)?);
    Ok(())
}
