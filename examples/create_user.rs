use scim_rs::v2::User;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder()
        .id("usr_123")
        .user_name("sebas@example.com")
        .active(true)
        .email("sebas@example.com")
        .build()?;

    let json = serde_json::to_string_pretty(&user)?;
    println!("{json}");

    Ok(())
}
