use scimera::v2::{
    AttributeType, Projection, Returned, Schema, SchemaAttribute, SchemaRegistry, Scim, User,
    CORE_USER_SCHEMA,
};
use serde_json::json;

const BILLING: &str = "urn:example:params:scim:schemas:extension:billing:2.0:User";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut schemas = SchemaRegistry::scim_v2();
    schemas.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(BILLING)
            .attribute("plan", AttributeType::String)
            .schema_attribute(
                SchemaAttribute::builder("taxId", AttributeType::String)
                    .returned(Returned::Never)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(schemas);

    let body = json!({
        "schemas": [CORE_USER_SCHEMA, BILLING],
        "userName": "ada@example.com",
        BILLING: {"plan": "enterprise", "taxId": "123"}
    });
    let user: User = scim.create(body.to_string())?;
    let output = scim.project(&user, &Projection::default())?;
    assert_eq!(output[BILLING], json!({"plan": "enterprise"}));
    Ok(())
}
