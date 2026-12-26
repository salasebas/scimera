#![cfg(feature = "http")]

use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use scimera::v2::http::{
    negotiate_scim_media_type, validate_request_content_type, BodyPresence, ConditionalHeaders,
    ConditionalRequestDecision, CurrentResource, ScimAsyncPreference, ScimHttpMethod,
};
use scimera::v2::{ETag, ScimError};

fn ows() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just(""), Just(" "), Just("\t"), Just(" \t")]
}

fn etag_opaque_value() -> impl Strategy<Value = String> {
    r"[\x21\x23-\x7E]{0,12}"
}

fn etag_header_item() -> impl Strategy<Value = String> {
    (any::<bool>(), etag_opaque_value(), ows(), ows()).prop_map(
        |(weak, value, leading, trailing)| {
            let tag = if weak {
                format!("W/\"{value}\"")
            } else {
                format!("\"{value}\"")
            };
            format!("{leading}{tag}{trailing}")
        },
    )
}

fn conditional_header_list() -> impl Strategy<Value = String> {
    prop::collection::vec(etag_header_item(), 1..6).prop_map(|items| items.join(","))
}

fn valid_content_type() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("application/scim+json"),
        Just("Application/Scim+Json"),
        Just("application/scim+json; charset=utf-8"),
        Just("application/scim+json; charset=UTF-8"),
        Just(" application/scim+json ; charset = utf-8 "),
    ]
}

fn unsupported_media_range() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("text/plain"),
        Just("application/xml"),
        Just("application/scim+xml"),
        Just("image/png"),
        Just("application/octet-stream; q=0.5"),
    ]
}

fn evaluate(
    if_match: Option<&str>,
    if_none_match: Option<&str>,
) -> Result<ConditionalRequestDecision, ScimError> {
    ConditionalHeaders {
        if_match,
        if_none_match,
    }
    .evaluate(ScimHttpMethod::Get, CurrentResource::Missing)
}

fn validate_content_type(value: &str) -> Result<(), ScimError> {
    validate_request_content_type(BodyPresence::Present, Some(value))
}

fn to_test_error(error: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn conditional_etag_lists_accept_valid_strong_and_weak_tags(header in conditional_header_list()) {
        evaluate(Some(&header), None).map_err(to_test_error)?;
        evaluate(None, Some(&header)).map_err(to_test_error)?;
    }

    #[test]
    fn every_ascii_etag_character_round_trips_in_lists(value in etag_opaque_value()) {
        let alphabet: String = (b'!'..=b'~').filter(|&byte| byte != b'"').map(char::from).collect();
        let tag = ETag::strong(format!("{value}{alphabet}")).map_err(to_test_error)?;
        let list = format!(r#", W/"old", {tag}, "last", "#);
        let headers = ConditionalHeaders { if_match: Some(&list), if_none_match: None };
        prop_assert_eq!(
            headers.evaluate(ScimHttpMethod::Put, CurrentResource::Tagged(&tag)).map_err(to_test_error)?,
            ConditionalRequestDecision::Proceed
        );
    }

    #[test]
    fn scim_content_type_accepts_supported_application_scim_json_forms(value in valid_content_type()) {
        validate_content_type(value).map_err(to_test_error)?;
    }

    #[test]
    fn accept_header_rejects_unsupported_only_media_ranges(values in prop::collection::vec(unsupported_media_range(), 1..5)) {
        let header = values.join(", ");

        prop_assert!(negotiate_scim_media_type(Some(&header)).is_err(), "{header:?} should be rejected");
    }

    #[test]
    fn accept_order_does_not_change_the_selected_type(
        scim in 0..=999u16, json in 0..=999u16, wildcard in 0..=999u16,
    ) {
        let left = format!("application/scim+json;q=0.{scim:03}");
        let right = format!("application/json;q=0.{json:03}");
        let other = format!("*/*;q=0.{wildcard:03}");
        let expected = match (scim, json) {
            (0, 0) => Err(406),
            _ if json > scim => Ok("application/json"),
            _ => Ok("application/scim+json"),
        };
        for header in [format!("{left}, {right}, {other}"), format!("{other}, {right}, {left}")] {
            let result = negotiate_scim_media_type(Some(&header)).map_err(|err| err.status().as_u16());
            prop_assert_eq!(result, expected, "{}", header);
        }
    }

    #[test]
    fn respond_async_prefer_accepts_valid_wait_values(wait in 0u64..600) {
        let header = format!("respond-async, wait={wait}");
        let preference = ScimAsyncPreference::parse(Some(&header)).map_err(to_test_error)?;

        prop_assert!(preference.respond_async);
        prop_assert_eq!(preference.wait, Some(wait));
    }
}

#[test]
fn conditional_headers_reject_control_characters() {
    for value in [
        "W/\"v1\rbad\"",
        "W/\"v1\nbad\"",
        "W/\"v1\r\nX: yes\"",
        "\rW/\"v1\"",
        "W/\"v1\"\n",
    ] {
        assert!(
            evaluate(Some(value), None).is_err(),
            "{value:?} should be rejected"
        );
        assert!(
            evaluate(None, Some(value)).is_err(),
            "{value:?} should be rejected"
        );
    }
}

#[test]
fn scim_content_type_rejects_unsupported_forms() {
    for value in ["text/plain", "application/scim+xml"] {
        assert!(
            validate_content_type(value).is_err(),
            "{value:?} should be rejected"
        );
    }
}

#[test]
fn prefer_rejects_control_characters() {
    for value in ["respond-async\r\nSet-Txn: bad", "handling=lenient\u{0000}"] {
        assert!(
            ScimAsyncPreference::parse(Some(value)).is_err(),
            "{value:?} should be rejected"
        );
    }
}

#[test]
fn prefer_ignores_unusable_wait_without_retrying_duplicates() -> Result<(), ScimError> {
    for item in [
        "wait",
        "wait=",
        "wait=-1",
        "wait=+1",
        "wait=1.5",
        "wait=soon",
        r#"wait="10""#,
        "wait=18446744073709551616",
    ] {
        let header = format!("{item}, wait=5, respond-async");
        let preference = ScimAsyncPreference::parse(Some(&header))?;
        assert_eq!(preference.wait, None, "{item}");
        assert!(preference.respond_async, "{item}");
    }
    Ok(())
}
