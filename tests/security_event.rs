use scimera::v2::security_event::{
    ProvisioningEventPayload, SecurityEventAudience, SecurityEventClaims, SecurityEventMap,
    SecurityEventPayload, SCIM_EVENT_URI_FEED_ADD, SCIM_EVENT_URI_MISC_ASYNC_RESPONSE,
    SCIM_EVENT_URI_PROVISIONING_CREATE_FULL, SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE,
};
use scimera::v2::{error::RedactedJsonError, ScimError, ScimStatus, ScimType};
use serde_json::json;
use std::error::Error as _;

#[test]
fn security_event_feed_add_fixture_deserializes_and_validates(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims =
        SecurityEventClaims::from_json_str(include_str!("../fixtures/rfc9967/feed_add.json"))?;

    claims.validate()?;

    assert!(matches!(
        claims.events.get(SCIM_EVENT_URI_FEED_ADD),
        Some(SecurityEventPayload::FeedAdd(_))
    ));
    Ok(())
}

#[test]
fn security_event_provisioning_full_fixture_requires_data() -> Result<(), Box<dyn std::error::Error>>
{
    let claims = SecurityEventClaims::from_json_str(include_str!(
        "../fixtures/rfc9967/provisioning_create_full.json"
    ))?;

    claims.validate()?;

    let Some(SecurityEventPayload::ProvisioningCreateFull(payload)) =
        claims.events.get(SCIM_EVENT_URI_PROVISIONING_CREATE_FULL)
    else {
        return Err(std::io::Error::other("missing create full payload").into());
    };
    assert_eq!(
        payload.data.as_ref().and_then(|data| data.get("userName")),
        Some(&json!("jdoe"))
    );
    Ok(())
}

#[test]
fn security_event_provisioning_notice_fixture_accepts_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_str(include_str!(
        "../fixtures/rfc9967/provisioning_patch_notice.json"
    ))?;

    claims.validate()?;

    let Some(SecurityEventPayload::ProvisioningPatchNotice(payload)) =
        claims.events.get(SCIM_EVENT_URI_PROVISIONING_PATCH_NOTICE)
    else {
        return Err(std::io::Error::other("missing patch notice payload").into());
    };
    let Some(attributes) = payload.attributes.as_ref() else {
        return Err(std::io::Error::other("missing notice attributes").into());
    };
    assert_eq!(attributes.first().map(String::as_str), Some("members"));
    Ok(())
}

#[test]
fn security_event_async_response_fixture_reuses_bulk_operation_shape(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_str(include_str!(
        "../fixtures/rfc9967/async_response_error.json"
    ))?;

    claims.validate()?;

    let Some(SecurityEventPayload::AsyncResponse(payload)) =
        claims.events.get(SCIM_EVENT_URI_MISC_ASYNC_RESPONSE)
    else {
        return Err(std::io::Error::other("missing async response payload").into());
    };
    assert_eq!(payload.status, "400");
    assert_eq!(
        payload
            .response
            .as_ref()
            .and_then(|response| response.get("scimType")),
        Some(&json!("invalidSyntax"))
    );
    Ok(())
}

#[test]
fn security_event_audience_accepts_single_or_multiple_values(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_value(json!({
        "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
        "sub_id": {
            "format": "scim",
            "uri": "/Users/2b2f880af6674ac284bae9381673d462",
            "userName": "jdoe"
        },
        "events": {
            "urn:ietf:params:scim:event:feed:remove": {}
        },
        "iat": 1458505044,
        "iss": "https://scim.example.com",
        "aud": "https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"
    }))?;

    claims.validate()?;

    assert!(matches!(claims.aud, SecurityEventAudience::Single(_)));
    Ok(())
}

#[test]
fn security_event_full_rejects_payload_with_data_and_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_value_unvalidated(json!({
        "jti": "4d3559ec67504aaba65d40b0363faad8",
        "iat": 1458496404,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"],
        "sub_id": {
            "format": "scim",
            "uri": "/Users/44f6142df96bd6ab61e7521d9"
        },
        "events": {
            "urn:ietf:params:scim:event:prov:create:full": {
                "data": {"schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"]},
                "attributes": ["userName"]
            }
        }
    }))?;

    let error = claims
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected data and attributes validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_notice_rejects_payload_without_data_or_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_value_unvalidated(json!({
        "jti": "4d3559ec67504aaba65d40b0363faad8",
        "iat": 1458496404,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"],
        "sub_id": {
            "format": "scim",
            "uri": "/Users/44f6142df96bd6ab61e7521d9"
        },
        "events": {
            "urn:ietf:params:scim:event:prov:create:notice": {}
        }
    }))?;

    let error = claims
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing attributes validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_empty_payload_rejects_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_value_unvalidated(json!({
        "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
        "sub_id": {
            "format": "scim",
            "uri": "/Users/2b2f880af6674ac284bae9381673d462"
        },
        "events": {
            "urn:ietf:params:scim:event:feed:add": {
                "attributes": ["userName"]
            }
        },
        "iat": 1458505044,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"]
    }))?;

    let error = claims
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected empty payload validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_claims_reject_sub_claim() -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_value_unvalidated(json!({
        "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
        "sub": "2819c223-7f76-453a-919d-413861904646",
        "sub_id": {
            "format": "scim",
            "uri": "/Users/2819c223-7f76-453a-919d-413861904646"
        },
        "events": {
            "urn:ietf:params:scim:event:feed:add": {}
        },
        "iat": 1458505044,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"]
    }))?;

    let error = claims
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected sub claim validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_async_response_requires_txn_claim() -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_value_unvalidated(json!({
        "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
        "sub_id": {
            "format": "scim",
            "uri": "/Users/2819c223-7f76-453a-919d-413861904646"
        },
        "events": {
            "urn:ietf:params:scim:event:misc:asyncresp": {
                "method": "PUT",
                "version": "W/\"huJj29dMNgu3WXPD\"",
                "status": "200"
            }
        },
        "iat": 1458505044,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"]
    }))?;

    let error = claims
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing txn validation error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_map_rejects_known_uri_with_mismatched_payload_variant(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut events = SecurityEventMap::new();
    events.insert(
        SCIM_EVENT_URI_PROVISIONING_CREATE_FULL,
        SecurityEventPayload::ProvisioningCreateNotice(Box::new(ProvisioningEventPayload {
            attributes: Some(vec!["userName".to_owned()]),
            ..ProvisioningEventPayload::default()
        })),
    );

    let error = events
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected mismatched payload variant error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_checked_helpers_reject_invalid_claims_before_returning() {
    let result = SecurityEventClaims::from_json_value(json!({
        "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
        "sub": "2819c223-7f76-453a-919d-413861904646",
        "sub_id": {
            "format": "scim",
            "uri": "/Users/2819c223-7f76-453a-919d-413861904646"
        },
        "events": {
            "urn:ietf:params:scim:event:feed:add": {}
        },
        "iat": 1458505044,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"]
    }));

    assert!(result.is_err());
}

#[test]
fn security_event_unvalidated_helpers_allow_inspecting_invalid_claims(
) -> Result<(), Box<dyn std::error::Error>> {
    let claims = SecurityEventClaims::from_json_str_unvalidated(
        r#"{
          "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
          "sub": "2819c223-7f76-453a-919d-413861904646",
          "sub_id": {
            "format": "scim",
            "uri": "/Users/2819c223-7f76-453a-919d-413861904646"
          },
          "events": {
            "urn:ietf:params:scim:event:feed:add": {}
          },
          "iat": 1458505044,
          "iss": "https://scim.example.com",
          "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"]
        }"#,
    )?;

    assert!(claims.extra.contains_key("sub"));
    Ok(())
}

#[test]
fn security_event_payload_from_uri_value_validates_before_returning() {
    let result = SecurityEventPayload::from_uri_value(
        SCIM_EVENT_URI_FEED_ADD,
        json!({"attributes": ["userName"]}),
    );

    assert!(result.is_err());
}

#[test]
fn security_event_payload_from_uri_value_unvalidated_decodes_without_validation(
) -> Result<(), Box<dyn std::error::Error>> {
    let payload = SecurityEventPayload::from_uri_value_unvalidated(
        SCIM_EVENT_URI_FEED_ADD,
        json!({"attributes": ["userName"]}),
    )?;

    assert!(matches!(payload, SecurityEventPayload::FeedAdd(_)));
    Ok(())
}

#[test]
fn security_event_map_rejects_known_uri_with_unknown_payload_variant(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut events = SecurityEventMap::new();
    events.insert(
        SCIM_EVENT_URI_FEED_ADD,
        SecurityEventPayload::Unknown(Box::new(json!({}))),
    );

    let error = events
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected known URI unknown payload error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn security_event_map_accepts_unknown_object_payload_for_custom_uri(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut events = SecurityEventMap::new();
    events.insert(
        "urn:example:events:custom",
        SecurityEventPayload::Unknown(Box::new(json!({"custom": true}))),
    );

    events.validate()?;

    assert_eq!(events.len(), 1);
    Ok(())
}

#[test]
fn security_event_malformed_outer_json_is_invalid_syntax_and_redacted(
) -> Result<(), Box<dyn std::error::Error>> {
    let sentinel = "secret-event-sentinel";
    let input = format!(r#"{{"jti":"{sentinel}","events":{{"#);
    let error = SecurityEventClaims::from_json_str(&input)
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed JSON error"))?;

    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidSyntax));
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains(sentinel));
    Ok(())
}

#[test]
fn security_event_known_payload_decode_preserves_typed_source(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = SecurityEventClaims::from_json_value_unvalidated(json!({
        "jti": "6164f3bbf6ff41a88dc94f18cb0620e8",
        "iat": 1458505044,
        "iss": "https://scim.example.com",
        "aud": ["https://scim.example.com/Feeds/98d52461fa5bbc879593b7754"],
        "sub_id": {
            "format": "scim",
            "uri": "/Users/44f6142df96bd6ab61e7521d9"
        },
        "events": {
            "urn:ietf:params:scim:event:prov:create:full": {
                "attributes": "not-an-array"
            }
        }
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected payload decode error"))?;

    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        &error,
        ScimError::SecurityEvent(scimera::v2::error::SecurityEventError::PayloadDecode { .. })
    ));
    let source = error
        .source()
        .and_then(|source| source.downcast_ref::<RedactedJsonError>())
        .ok_or_else(|| std::io::Error::other("expected redacted JSON source"))?;
    assert_eq!(source.category(), serde_json::error::Category::Data);
    assert_eq!((source.line(), source.column()), (None, None));
    Ok(())
}

#[test]
fn security_event_payload_error_does_not_expose_uri_or_value(
) -> Result<(), Box<dyn std::error::Error>> {
    let sentinel_uri = "urn:example:secret:event";
    let sentinel_value = "secret-payload-sentinel";
    let error =
        SecurityEventPayload::from_uri_value_unvalidated(sentinel_uri, json!(sentinel_value))
            .err()
            .ok_or_else(|| std::io::Error::other("a scalar extension payload must fail"))?;
    let response = error.to_error_response();

    assert_eq!(response.scim_type.as_deref(), Some("invalidValue"));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains(sentinel_uri));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains(sentinel_value));
    Ok(())
}

#[test]
fn security_event_output_failure_is_internal() -> Result<(), Box<dyn std::error::Error>> {
    let source = serde_json::from_str::<serde_json::Value>("{")
        .err()
        .ok_or_else(|| std::io::Error::other("expected a serde error source"))?;
    let error: ScimError = scimera::v2::error::SecurityEventError::Output {
        source: source.into(),
    }
    .into();

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    Ok(())
}

#[test]
fn async_responses_need_an_error_body_only_for_failures() -> Result<(), Box<dyn std::error::Error>>
{
    let error = |status: &str| json!({"schemas": ["urn:ietf:params:scim:api:messages:2.0:Error"], "status": status});
    // RFC 9967 figures 14 to 19 omit location. A request outside Bulk has no bulkId.
    for (payload, valid) in [
        (
            json!({"method": "PUT", "version": "W/\"a\"", "status": "200"}),
            true,
        ),
        (json!({"method": "POST", "status": "201"}), true),
        (json!({"method": "DELETE", "status": "204"}), true),
        // Section 2.5.1.3: the statuses "typically" match.
        (
            json!({"method": "PUT", "status": "409", "response": error("400")}),
            true,
        ),
        (json!({"method": "PUT", "status": "400"}), false),
        (
            json!({"method": "PUT", "status": "400", "response": {"hello": 1}}),
            false,
        ),
        (
            json!({"method": "PUT", "status": "400", "response": error("200")}),
            false,
        ),
        (
            json!({"method": "PUT", "status": "400", "response": error("text")}),
            false,
        ),
        (
            json!({"method": "PUT", "status": "400", "response": error("+400")}),
            false,
        ),
    ] {
        let result = SecurityEventPayload::from_uri_value(
            SCIM_EVENT_URI_MISC_ASYNC_RESPONSE,
            payload.clone(),
        );
        assert_eq!(result.is_ok(), valid, "{payload}");
    }
    Ok(())
}
