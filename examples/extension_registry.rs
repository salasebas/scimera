use scim_rs::v2::{AttributeType, Schema, SchemaRegistry, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";

    registry.register_extension(
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .attribute("customerId", AttributeType::String)
            .build()?,
    )?;

    let user = User::builder()
        .user_name("sebas@example.com")
        .extension(
            urn,
            serde_json::json!({
                "plan": "enterprise",
                "customerId": "cus_123"
            }),
        )?
        .build()?;

    registry.validator().validate_user(&user)?;
    Ok(())
}
