use scim_rs::v2::{ETag, User};

#[test]
fn parses_etags() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(ETag::parse(r#"W/"abc""#)?.to_string(), r#"W/"abc""#);
    assert_eq!(ETag::parse(r#""abc""#)?.to_string(), r#""abc""#);
    Ok(())
}

#[test]
fn hashes_weak_etag() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().user_name("sebas@example.com").build()?;
    let etag = ETag::weak_sha256(&user)?;

    assert!(etag.is_weak());
    assert!(etag.to_string().starts_with("W/\""));
    Ok(())
}
