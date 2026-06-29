use scim_rs::v2::Filter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"active eq true and userName co "@example.com""#)?;

    let user = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": "usr_123",
        "userName": "sebas@example.com",
        "active": true
    });

    assert!(filter.evaluate_json(&user)?);
    Ok(())
}
