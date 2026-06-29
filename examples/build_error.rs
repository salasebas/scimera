use scim_rs::v2::ScimError;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let err = ScimError::invalid_filter("Unsupported filter path");
    let body = err.to_error_response();

    assert_eq!(body.status, "400");
    println!("{}", serde_json::to_string_pretty(&body)?);
    Ok(())
}
