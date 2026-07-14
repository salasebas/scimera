use scim_rs::v2::{error::FilterError, ErrorResponse, ScimError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let err = ScimError::from(FilterError::Malformed {
        position: 12,
        diagnostic: "unsupported filter path".to_owned(),
    });
    let body = ErrorResponse::from(&err);

    assert_eq!(body.status, "400");
    println!("{}", serde_json::to_string_pretty(&body)?);
    Ok(())
}
