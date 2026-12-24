use std::error::Error as _;

use scimera::v2::error::ETagError;
use scimera::v2::{ETag, ETagStrength, ScimError, ScimType, User};

struct FailingSerialize;

impl serde::Serialize for FailingSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Err(serde::ser::Error::custom("etag-hash-source-sentinel"))
    }
}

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
fn parse_syntax_error_is_a_redacted_invalid_value() -> Result<(), Box<dyn std::error::Error>> {
    let error = ETag::parse("raw-etag-sentinel")
        .err()
        .ok_or_else(|| std::io::Error::other("expected ETag syntax error"))?;

    assert!(matches!(error, ScimError::ETag(ETagError::Syntax)));
    assert_eq!(error.status().as_u16(), 400);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(error.public_detail(), "The ETag is invalid.");
    assert!(!error
        .to_error_response()
        .detail
        .unwrap_or_default()
        .contains("raw-etag-sentinel"));
    Ok(())
}

#[test]
fn opaque_error_is_structured_without_storing_the_rejected_value(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = ETag::strong("opaque-value-sentinel bad")
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid opaque ETag"))?;

    assert!(matches!(error, ScimError::ETag(ETagError::InvalidOpaque)));
    assert_eq!(error.status().as_u16(), 400);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(error.public_detail(), "The ETag is invalid.");
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("opaque-value-sentinel"));
    Ok(())
}

#[test]
fn lowercase_weak_marker_is_a_strength_constraint_error() -> Result<(), Box<dyn std::error::Error>>
{
    let error = ETag::parse(r#"w/"abc""#)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid ETag strength marker"))?;

    assert!(matches!(
        error,
        ScimError::ETag(ETagError::StrengthConstraint)
    ));
    assert_eq!(error.status().as_u16(), 400);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn hashes_weak_etag() -> Result<(), Box<dyn std::error::Error>> {
    let user = User::builder().user_name("sebas@example.com").build();
    let etag = ETag::weak_sha256(&user)?;

    assert_eq!(
        etag,
        ETag::weak("e953a04db9107fba406e5ee5f18229061d29656049cea607b690503ce546044d")?
    );
    Ok(())
}

#[test]
fn hash_serialization_failure_is_a_redacted_internal_error(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = ETag::weak_sha256(&FailingSerialize)
        .err()
        .ok_or_else(|| std::io::Error::other("expected ETag hash failure"))?;

    assert!(matches!(error, ScimError::ETag(ETagError::Hash { .. })));
    assert_eq!(error.status().as_u16(), 500);
    assert_eq!(error.scim_type(), None);
    assert_eq!(error.public_detail(), "An internal server error occurred.");
    assert!(!error
        .to_error_response()
        .detail
        .unwrap_or_default()
        .contains("etag-hash-source-sentinel"));
    assert!(error.source().is_some());
    Ok(())
}

#[test]
fn hash_serialization_failure_without_position_omits_it() -> Result<(), Box<dyn std::error::Error>>
{
    let error = ETag::weak_sha256(&std::collections::BTreeMap::from([((1, 2), true)]))
        .err()
        .ok_or_else(|| std::io::Error::other("expected ETag hash failure"))?;

    let ScimError::ETag(ETagError::Hash { source }) = error else {
        return Err(std::io::Error::other("expected typed ETag hash error").into());
    };
    assert_eq!((source.line(), source.column()), (None, None));
    assert_eq!(source.to_string(), "invalid JSON syntax");
    Ok(())
}

#[cfg(feature = "http")]
#[test]
fn header_emission_failure_is_a_redacted_internal_error() -> Result<(), Box<dyn std::error::Error>>
{
    let source = http::HeaderValue::from_bytes(b"bad\nheader")
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid HTTP header value"))?;
    let error = ScimError::from(ETagError::HeaderEmission { source });

    assert_eq!(error.status().as_u16(), 500);
    assert_eq!(error.scim_type(), None);
    assert_eq!(error.public_detail(), "An internal server error occurred.");
    Ok(())
}
