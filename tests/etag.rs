use scim_rs::v2::{ETag, ETagStrength, User};

#[test]
fn parses_etags() -> Result<(), Box<dyn std::error::Error>> {
    let weak = ETag::parse(r#"W/"abc""#)?;
    assert!(weak.is_weak());
    assert_eq!(weak.value(), "abc");
    assert_eq!(weak.strength(), ETagStrength::Weak);
    assert_eq!(weak.to_string(), r#"W/"abc""#);

    let strong = ETag::parse(r#""abc""#)?;
    assert!(!strong.is_weak());
    assert_eq!(strong.value(), "abc");
    assert_eq!(strong.strength(), ETagStrength::Strong);
    assert_eq!(strong.to_string(), r#""abc""#);

    assert_eq!(ETag::parse(" \t\"trimmed\"\t ")?.value(), "trimmed");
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
fn constructors_reject_invalid_opaque_values() {
    for value in [
        "a\"b", "a b", "a\0b", "a\nb", "a\rb", "a\tb", "a\x1fb", "a\x7fb",
    ] {
        assert!(ETag::weak(value).is_err(), "weak accepted {value:?}");
        assert!(ETag::strong(value).is_err(), "strong accepted {value:?}");
    }
}

#[test]
fn parse_rejects_quoted_control_characters() {
    for control in ["\0", "\n", "\r", "\t", "\x1f", "\x7f"] {
        let strong = format!("\"a{control}b\"");
        let weak = format!("W/\"a{control}b\"");

        assert!(ETag::parse(&strong).is_err(), "parsed {strong:?}");
        assert!(ETag::parse(&weak).is_err(), "parsed {weak:?}");
    }
}

#[test]
fn parse_rejects_embedded_quotes() {
    assert!(ETag::parse(r#""ab"cd""#).is_err());
    assert!(ETag::parse(r#"W/"ab"cd""#).is_err());
}

#[test]
fn parse_rejects_space_in_opaque_value() {
    assert!(ETag::parse(r#""bad value""#).is_err());
}

#[test]
fn hashes_weak_etag() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().user_name("sebas@example.com").build()?;
    let etag = ETag::weak_sha256(&user)?;

    assert!(etag.is_weak());
    assert_eq!(etag.value().len(), 64);
    assert!(etag
        .value()
        .chars()
        .all(|character| matches!(character, '0'..='9' | 'a'..='f')));
    assert!(etag.to_string().starts_with("W/\""));
    Ok(())
}
