use scimera::v2::{Scim, ScimError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let malformed = Scim::default().filter("userName eq");
    if let Err(error) = malformed {
        let body = error.to_error_response();
        assert_eq!(body.status, "400");
        assert_eq!(body.scim_type.as_deref(), Some("invalidFilter"));
    }

    let taken = ScimError::not_unique("userName").to_error_response();
    assert_eq!(taken.status, "409");
    println!("{}", taken.to_json_string()?);
    Ok(())
}
