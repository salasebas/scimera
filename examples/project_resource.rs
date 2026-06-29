use scim_rs::v2::{Projection, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .email("sebas@example.com")
        .build()?;

    let projection = Projection::from_query(Some("userName,emails"), None)?;
    let projected = projection.apply_to_user(&user)?;

    println!("{}", serde_json::to_string_pretty(&projected)?);
    Ok(())
}
