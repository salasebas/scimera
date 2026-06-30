use scim_rs::v2::{ETag, ETagStrength, User};

#[test]
fn parses_etags() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(ETag::parse(r#"W/"abc""#)?.to_string(), r#"W/"abc""#);
    assert_eq!(ETag::parse(r#""abc""#)?.to_string(), r#""abc""#);
    assert_eq!(ETag::parse(" \t\"abc\"\t ")?.value(), "abc");
    assert_eq!(ETag::parse(r#"W/"abc""#)?.strength(), ETagStrength::Weak);
    assert_eq!(ETag::parse(r#""abc""#)?.strength(), ETagStrength::Strong);
    Ok(())
}

#[test]
fn creates_valid_etags() -> Result<(), Box<dyn std::error::Error>> {
    let strong = ETag::strong("abc")?;
    let weak = ETag::weak("abc")?;

    assert_eq!(strong.to_string(), r#""abc""#);
    assert_eq!(weak.to_string(), r#"W/"abc""#);
    assert!(!strong.is_weak());
    assert!(weak.is_weak());
    Ok(())
}

#[test]
fn rejects_invalid_etag_constructor_values() {
    for value in [
        "bad\rvalue",
        "bad\nvalue",
        "bad\0value",
        "bad\"value",
        "bad value",
    ] {
        assert!(ETag::strong(value).is_err(), "{value:?} should be rejected");
        assert!(ETag::weak(value).is_err(), "{value:?} should be rejected");
    }

    let del = String::from("bad\u{7f}value");
    assert!(ETag::strong(del.as_str()).is_err());
    assert!(ETag::weak(del.as_str()).is_err());
}

#[test]
fn rejects_invalid_etag_parser_values() {
    for value in [
        "\"bad\rvalue\"",
        "\"bad\nvalue\"",
        "\"bad\0value\"",
        "\"bad\\\"value\"",
        "\"bad value\"",
        "\r\"abc\"\n",
    ] {
        assert!(ETag::parse(value).is_err(), "{value:?} should be rejected");
    }

    let del = String::from("\"bad\u{7f}value\"");
    assert!(ETag::parse(del.as_str()).is_err());
}

#[test]
fn hashes_weak_etag() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().user_name("sebas@example.com").build()?;
    let etag = ETag::weak_sha256(&user)?;

    assert!(etag.is_weak());
    assert!(etag.to_string().starts_with("W/\""));
    Ok(())
}
