use scimera::v2::{Scim, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let user = User::builder()
        .id("usr_123")
        .user_name("ada@example.com")
        .active(true)
        .work_email("ada@example.com")
        .build();

    let projection = scim.projection([("attributes", "userName,emails")])?;
    let visible = scim.project(&user, &projection)?;

    assert_eq!(visible["userName"], "ada@example.com");
    assert_eq!(visible.get("active"), None);
    Ok(())
}
