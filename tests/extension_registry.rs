use scimera::v2::{
    AttributeType, ExtensionRegistry, Schema, User, ValidationMode, CORE_USER_SCHEMA,
};

#[test]
fn registers_and_validates_custom_extension() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = ExtensionRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    registry.register_extension_for_resource(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .attribute("customerId", AttributeType::String)
            .build()?,
        false,
    )?;

    let user = User::builder()
        .user_name("sebas@example.com")
        .try_extension(
            urn,
            serde_json::json!({"plan": "enterprise", "customerId": "cus_123"}),
        )?
        .build();

    assert!(registry.contains(urn));
    registry
        .schema_registry()
        .validator()
        .mode(ValidationMode::Strict)
        .validate_user(&user)?;
    Ok(())
}
