use scimera::v2::error::{BulkError, OperationPhase};
use scimera::v2::{
    Bulk, BulkFailure, BulkMethod, BulkOperation, BulkOperationResponse, BulkRequest, BulkResponse,
    BulkSuccess, ErrorResponse, Scim, ScimLimits, ScimStatus, ScimType, BULK_REQUEST_SCHEMA,
    BULK_RESPONSE_SCHEMA,
};
use serde_json::{json, Value};

#[test]
fn plans_bulk_dependencies() -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = Scim::default().bulk(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
            "Operations": [
                {
                    "method": "POST",
                    "bulkId": "user1",
                    "path": "/Users",
                    "data": {"userName": "sebas@example.com"}
                },
                {
                    "method": "POST",
                    "bulkId": "group1",
                    "path": "/Groups",
                    "data": {"members": [{"value": "bulkId:user1"}]}
                }
            ]
        })
        .to_string(),
    )?;

    let mut ids = Vec::new();
    let mut references = 0;
    while let Some(step) = bulk.next_step() {
        ids.push(step.operation().bulk_id.clone());
        references += step.references().len();
        step.record(Ok(BulkSuccess::new(201)));
    }
    assert_eq!(ids, [Some("user1".to_owned()), Some("group1".to_owned())]);
    assert_eq!(references, 1);
    Ok(())
}

#[test]
fn bulk_request_validation_accepts_valid_message() -> Result<(), Box<dyn std::error::Error>> {
    Scim::default().bulk(
        json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}},
            {"method": "PUT", "path": "/Users/1", "version": "W/\"abc\"", "data": {"userName": "updated@example.com"}},
            {"method": "PATCH", "path": "/Users/1", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}},
            {"method": "DELETE", "path": "/Users/2", "version": "W/\"def\""}
        ]
    })
        .to_string(),
    )?;
    Ok(())
}

#[test]
fn bulk_request_validation_accepts_standard_resource_targets(
) -> Result<(), Box<dyn std::error::Error>> {
    Scim::default().bulk_tolerant(
        json!({
        "Operations": [
            {"method": "POST", "bulkId": "schema1", "path": "/Schemas", "data": {"id": "urn:example:schemas:Custom"}},
            {"method": "PUT", "path": "/ResourceTypes/Custom", "data": {"name": "Custom"}}
        ]
    })
        .to_string(),
    )?;
    Ok(())
}

#[test]
fn bulk_request_strict_helpers_reject_missing_schemas() {
    let result = Scim::default().bulk(json!({"Operations": []}).to_string());

    assert!(result.is_err());
}

#[test]
fn bulk_request_tolerant_helpers_fill_only_absent_schemas() -> Result<(), Box<dyn std::error::Error>>
{
    let body = r#"{"Operations":[{"method":"POST","bulkId":"user1","path":"/Users","data":{"userName":"a@example.com"}}]}"#;

    assert!(Scim::default().bulk(body).is_err());
    Scim::default().bulk_tolerant(body)?;
    Ok(())
}

#[test]
fn bulk_request_json_helpers_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest {
        schemas: vec![BULK_REQUEST_SCHEMA.to_owned()],
        fail_on_errors: None,
        operations: vec![BulkOperation {
            method: BulkMethod::Post,
            bulk_id: Some("user1".to_owned()),
            version: None,
            path: "/Users".to_owned(),
            data: Some(json!({"userName": "a@example.com"})),
        }],
    };
    let value = request.to_json_value()?;

    assert_eq!(value["schemas"][0], BULK_REQUEST_SCHEMA);
    assert!(request.to_json_string()?.contains(BULK_REQUEST_SCHEMA));
    Scim::default().bulk(request.to_json_string()?)?;
    Ok(())
}

#[test]
fn bulk_request_tolerant_with_limits_rejects_payload_size_before_deserialize(
) -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_bulk_payload_size: 8,
        ..ScimLimits::default()
    };

    let error = Scim::default()
        .with_limits(limits)
        .bulk_tolerant(br#"{"Operations":[]}"#)
        .err()
        .ok_or("expected size limit error")?;

    assert_bulk_payload_limit(&error, br#"{"Operations":[]}"#.len(), 8);
    Ok(())
}

#[test]
fn bulk_request_tolerant_helpers_do_not_hide_wrong_schemas(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}}
        ]
    });
    let error = Scim::default()
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected wrong schema error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn rejects_non_exact_bulk_operation_paths() -> Result<(), Box<dyn std::error::Error>> {
    for body in [
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "/Users//", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users/1/extra", "data": {"userName": "updated@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PATCH", "path": "/Users/1/extra", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/1/extra"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Bulk/../../Users/1"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users//1"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/./1"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/../Groups/1"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users/1/", "data": {"userName": "updated@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/1 "}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/."}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/.."}
            ]
        }),
    ] {
        let error = Scim::default()
            .bulk_tolerant(body.to_string())
            .err()
            .ok_or("expected invalid BulkRequest path error")?;

        assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    }
    Ok(())
}

#[test]
fn bulk_request_validation_rejects_invalid_versions() -> Result<(), Box<dyn std::error::Error>> {
    for body in [
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users/1", "version": "not-an-etag", "data": {"userName": "updated@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PATCH", "path": "/Users/1", "version": "\"bad\u{0001}\"", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/2", "version": "W/not-quoted"}
            ]
        }),
    ] {
        let error = Scim::default()
            .bulk_tolerant(body.to_string())
            .err()
            .ok_or("expected invalid BulkRequest version error")?;

        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    }
    Ok(())
}

#[test]
fn bulk_request_validation_rejects_wrong_schema_empty_operations_and_empty_path(
) -> Result<(), Box<dyn std::error::Error>> {
    let wrong_schema = json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}}
        ]
    });
    assert_eq!(
        Scim::default()
            .bulk(wrong_schema.to_string())
            .err()
            .ok_or("expected invalid schema error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let extra_schema = json!({
        "schemas": [BULK_REQUEST_SCHEMA, "urn:example:extra"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}}
        ]
    });
    assert_eq!(
        Scim::default()
            .bulk(extra_schema.to_string())
            .err()
            .ok_or("expected extra schema error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let duplicate_schema = json!({
        "schemas": [BULK_REQUEST_SCHEMA, BULK_REQUEST_SCHEMA],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}}
        ]
    });
    assert_eq!(
        Scim::default()
            .bulk(duplicate_schema.to_string())
            .err()
            .ok_or("expected duplicate schema error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let empty = json!({
        "Operations": []
    });
    assert_eq!(
        Scim::default()
            .bulk_tolerant(empty.to_string())
            .err()
            .ok_or("expected empty operations error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let empty_path = json!({
        "Operations": [
            {"method": "POST", "path": "", "data": {"userName": "sebas@example.com"}}
        ]
    });
    assert_eq!(
        Scim::default()
            .bulk_tolerant(empty_path.to_string())
            .err()
            .ok_or("expected invalid path error")?
            .scim_type(),
        Some(ScimType::InvalidPath)
    );
    Ok(())
}

#[test]
fn bulk_request_validation_rejects_invalid_operation_shapes(
) -> Result<(), Box<dyn std::error::Error>> {
    for body in [
        json!({
            "Operations": [
                {"method": "POST", "path": "/Users", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "/Users/1", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "Users", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "/Users?startIndex=1", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "/Users#fragment", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users/1"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users", "data": {"userName": "updated@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/1", "data": {"ignored": true}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "bulkId": "", "path": "/Users/1"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "/Users", "version": "W/\"abc\"", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "duplicate", "path": "/Users", "data": {"userName": "a@example.com"}},
                {"method": "POST", "bulkId": "duplicate", "path": "/Users", "data": {"userName": "b@example.com"}}
            ]
        }),
    ] {
        let error = Scim::default()
            .bulk_tolerant(body.to_string())
            .err()
            .ok_or("expected invalid BulkRequest error")?;
        assert!(
            matches!(
                error.scim_type(),
                Some(ScimType::InvalidValue | ScimType::InvalidPath)
            ),
            "unexpected error: {error:?}"
        );
    }
    Ok(())
}

#[test]
fn bulk_request_validation_rejects_non_standard_operation_paths(
) -> Result<(), Box<dyn std::error::Error>> {
    for body in [
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "internal", "path": "/internal", "data": {"userName": "sebas@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/internal/admin/reset/all"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PATCH", "path": "/internal/admin", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/Users/1/roles"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users/.search", "data": {"userName": "updated@example.com"}}
            ]
        }),
        json!({
            "Operations": [
                {"method": "DELETE", "path": "/ServiceProviderConfig"}
            ]
        }),
        json!({
            "Operations": [
                {"method": "PUT", "path": "/Users/1/", "data": {"userName": "updated@example.com"}}
            ]
        }),
    ] {
        assert_eq!(
            Scim::default()
                .bulk_tolerant(body.to_string())
                .err()
                .ok_or("expected invalid BulkRequest path")?
                .scim_type(),
            Some(ScimType::InvalidPath)
        );
    }
    Ok(())
}

#[test]
fn bulk_request_validation_enforces_operation_limit() -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "user2", "path": "/Users", "data": {"userName": "b@example.com"}}
        ]
    });
    let limits = ScimLimits {
        max_bulk_operations: 1,
        ..ScimLimits::default()
    };

    let error = Scim::default()
        .with_limits(limits)
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected tooMany error")?;

    assert_eq!(error.status(), ScimStatus::PAYLOAD_TOO_LARGE);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::OperationLimit {
            actual: 2,
            maximum: 1
        })
    ));
    Ok(())
}

#[test]
fn rejects_bulk_cycles() -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "Operations": [
            {"method": "POST", "bulkId": "a", "path": "/Users", "data": {"ref": "bulkId:b"}},
            {"method": "POST", "bulkId": "b", "path": "/Users", "data": {"ref": "bulkId:a"}}
        ]
    });

    let error = Scim::default()
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected dependency cycle")?;
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::DependencyCycle { ref indices })
            if indices == &[0, 1]
    ));
    Ok(())
}

#[test]
fn bulk_cycle_error_excludes_operations_leading_into_the_cycle(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "Operations": [
            {"method": "POST", "bulkId": "a", "path": "/Users", "data": {"ref": "bulkId:b"}},
            {"method": "POST", "bulkId": "b", "path": "/Users", "data": {"ref": "bulkId:c"}},
            {"method": "POST", "bulkId": "c", "path": "/Users", "data": {"ref": "bulkId:b"}}
        ]
    });

    let error = Scim::default()
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected dependency cycle")?;
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::DependencyCycle { ref indices })
            if indices == &[1, 2]
    ));
    Ok(())
}

#[test]
fn plans_long_dependency_chain_on_a_small_stack() -> Result<(), Box<dyn std::error::Error>> {
    const OPERATIONS: usize = 100_000;
    const STACK_BYTES: usize = 256 * 1024;

    let operations = (0..OPERATIONS)
        .map(|index| {
            let data = if index + 1 < OPERATIONS {
                format!(r#"{{"ref":"bulkId:u{}"}}"#, index + 1)
            } else {
                "{}".to_owned()
            };
            format!(r#"{{"method":"POST","bulkId":"u{index}","path":"/Users","data":{data}}}"#)
        })
        .collect::<Vec<_>>()
        .join(",");
    let body = format!(r#"{{"Operations":[{operations}]}}"#);
    let limits = ScimLimits {
        max_bulk_operations: OPERATIONS,
        max_bulk_payload_size: body.len(),
        ..ScimLimits::default()
    };

    let planned = std::thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            let mut bulk = Scim::default().with_limits(limits).bulk_tolerant(body)?;
            let mut planned = Vec::new();
            while let Some(step) = bulk.next_step() {
                planned.push(step.operation().bulk_id.clone());
                step.record(Ok(BulkSuccess::new(201)));
            }
            Ok::<_, scimera::v2::ScimError>(planned)
        })?
        .join()
        .map_err(|_| std::io::Error::other("planning thread panicked"))??;

    assert_eq!(planned.len(), OPERATIONS);
    for (position, bulk_id) in planned.iter().enumerate() {
        let expected = format!("u{}", OPERATIONS - 1 - position);
        assert_eq!(bulk_id.as_deref(), Some(expected.as_str()));
    }
    Ok(())
}

#[test]
fn planner_accepts_bulk_id_reference_in_standard_resource_path(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}},
            {"method": "PATCH", "path": "/Users/bulkId:user1", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}}
        ]
    });

    let mut bulk = Scim::default().bulk_tolerant(body.to_string())?;
    let mut references = Vec::new();
    while let Some(step) = bulk.next_step() {
        references.extend_from_slice(step.references());
        step.record(Ok(BulkSuccess::new(200)));
    }

    assert_eq!(references, ["user1"]);
    Ok(())
}

#[test]
fn planner_rejects_unknown_bulk_id_references() -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "Operations": [
            {
                "method": "POST",
                "bulkId": "group1",
                "path": "/Groups",
                "data": {
                    "displayName": "Team",
                    "members": [{"value": "bulkId:missing"}]
                }
            }
        ]
    });

    let error = Scim::default()
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected unknown bulkId reference error")?;

    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::UnknownBulkId { ref context })
            if context.index == 0 && context.phase == OperationPhase::Planning
    ));
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("missing"));
    Ok(())
}

#[test]
fn rejects_bulk_payload_size_before_deserialize() -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_bulk_payload_size: 8,
        ..ScimLimits::default()
    };

    let error = Scim::default()
        .with_limits(limits)
        .bulk(br#"{"Operations":[]}"#)
        .err()
        .ok_or("expected size limit error")?;

    assert_bulk_payload_limit(&error, br#"{"Operations":[]}"#.len(), 8);
    Ok(())
}

#[test]
fn build_response_honors_fail_on_errors_limit() -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = users(Some(1), 3)?;
    let mut outcomes = [
        Ok(BulkSuccess::new(201)),
        Err(failure("400")),
        Ok(BulkSuccess::new(201)),
    ]
    .into_iter();
    while let Some(step) = bulk.next_step() {
        step.record(outcomes.next().ok_or("expected another outcome")?);
    }
    assert_eq!(outcomes.len(), 1);
    let bulk_response = bulk.finish()?;

    assert_eq!(bulk_response.operations.len(), 2);
    assert_eq!(bulk_response.operations[1].status, "400");
    Ok(())
}

#[test]
fn build_response_without_fail_on_errors_keeps_all_responses(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = users(None, 2)?;
    record(&mut bulk, Err(failure("400")))?;
    record(&mut bulk, Ok(BulkSuccess::new(201)))?;
    let bulk_response = bulk.finish()?;

    assert_eq!(bulk_response.operations.len(), 2);
    Ok(())
}

#[test]
fn finish_rejects_malformed_status() -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = users(Some(1), 2)?;
    record(&mut bulk, Err(failure("not-a-status")))?;
    assert!(bulk.next_step().is_none());
    let error = bulk
        .finish()
        .err()
        .ok_or("expected malformed status error")?;

    assert_internal_response_error(&error, 0);
    Ok(())
}

#[test]
fn fail_on_errors_counts_standard_failure_statuses() -> Result<(), Box<dyn std::error::Error>> {
    for status in ["400", "409", "500"] {
        let mut bulk = users(Some(1), 2)?;
        record(&mut bulk, Err(failure(status)))?;
        assert!(
            bulk.next_step().is_none(),
            "{status} should count as failure"
        );
    }
    Ok(())
}

#[test]
fn fail_on_errors_ignores_standard_success_statuses() -> Result<(), Box<dyn std::error::Error>> {
    for status in [200, 201, 204, 304] {
        let mut bulk = users(Some(1), 2)?;
        record(&mut bulk, Ok(BulkSuccess::new(status)))?;
        assert!(
            bulk.next_step().is_some(),
            "{status} should not count as failure"
        );
    }
    Ok(())
}

#[test]
fn bulk_response_validation_rejects_bad_shape() -> Result<(), Box<dyn std::error::Error>> {
    BulkResponse::new(vec![response("POST", "201")]).validate()?;

    let mut valid_version = response("PUT", "200");
    valid_version.version = Some("W/\"abc\"".to_owned());
    BulkResponse::new(vec![valid_version]).validate()?;

    let mut extra_schema = BulkResponse::new(vec![response("POST", "201")]);
    extra_schema.schemas = vec![
        BULK_RESPONSE_SCHEMA.to_owned(),
        "urn:example:extra".to_owned(),
    ];
    assert_eq!(
        extra_schema
            .validate()
            .err()
            .ok_or("expected extra schema error")?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );

    let empty_method = BulkResponse::new(vec![response("", "201")]);
    assert_eq!(
        empty_method
            .validate()
            .err()
            .ok_or("expected empty method error")?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );

    let bad_status = BulkResponse::new(vec![response("POST", "not-a-status")]);
    assert_eq!(
        bad_status
            .validate()
            .err()
            .ok_or("expected bad status error")?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );

    let mut bad_version_response = response("PUT", "200");
    bad_version_response.version = Some("not-an-etag".to_owned());
    let bad_version = BulkResponse::new(vec![bad_version_response]);
    assert_eq!(
        bad_version
            .validate()
            .err()
            .ok_or("expected bad version error")?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );
    Ok(())
}

#[test]
fn bulk_raw_parsers_apply_default_payload_limits() -> Result<(), Box<dyn std::error::Error>> {
    let body = oversized_bulk_body(ScimLimits::default().max_bulk_payload_size);

    for error in [
        Scim::default().bulk(&body).err(),
        Scim::default().bulk_tolerant(&body).err(),
    ] {
        let error = error.ok_or("expected default payload limit")?;
        assert_bulk_payload_limit(
            &error,
            body.len(),
            ScimLimits::default().max_bulk_payload_size,
        );
    }
    Ok(())
}

#[test]
fn bulk_raw_parsers_apply_explicit_payload_limits() -> Result<(), Box<dyn std::error::Error>> {
    let body = valid_bulk_body();
    let limits = ScimLimits {
        max_bulk_payload_size: body.len() - 1,
        ..ScimLimits::default()
    };

    let scim = Scim::default().with_limits(limits);

    for error in [scim.bulk(body).err(), scim.bulk_tolerant(body).err()] {
        let error = error.ok_or("expected explicit payload limit")?;
        assert_bulk_payload_limit(&error, body.len(), body.len() - 1);
    }
    Ok(())
}

#[test]
fn duplicate_bulk_ids_preserve_origin_and_current_indices() -> Result<(), Box<dyn std::error::Error>>
{
    let body = json!({
        "Operations": [
            {"method": "POST", "bulkId": "secret-id", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "other", "path": "/Users", "data": {"userName": "b@example.com"}},
            {"method": "POST", "bulkId": "secret-id", "path": "/Users", "data": {"userName": "c@example.com"}}
        ]
    });

    let error = Scim::default()
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected duplicate bulkId")?;
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::DuplicateBulkId {
            first_index: 0,
            ref context
        }) if context.index == 2
    ));
    assert!(!error
        .to_error_response()
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains("secret-id"));
    Ok(())
}

#[test]
fn operation_validation_preserves_zero_based_index_and_source(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "DELETE", "path": "/Users/1", "data": {"unexpected": true}}
        ]
    });

    let error = Scim::default()
        .bulk_tolerant(body.to_string())
        .err()
        .ok_or("expected operation validation error")?;
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::DataRule {
            ref context,
            ref source,
        }) if context.index == 1
            && context.phase == OperationPhase::RequestValidation
            && matches!(source.as_ref(), scimera::v2::ScimError::Schema(_))
    ));
    Ok(())
}

#[test]
fn malformed_response_fields_preserve_index_and_map_to_internal(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut invalid_method = response("POST", "201");
    invalid_method.method = "SECRET-METHOD".to_owned();

    let invalid_status = response("POST", "secret-status");

    let mut invalid_version = response("PUT", "200");
    invalid_version.version = Some("secret-version".to_owned());

    for malformed in [invalid_method, invalid_status, invalid_version] {
        let error = BulkResponse::new(vec![response("POST", "201"), malformed])
            .validate()
            .err()
            .ok_or("expected malformed response field")?;
        assert_internal_response_error(&error, 1);
        let wire = serde_json::to_string(&error.to_error_response())?;
        assert!(!wire.contains("secret"));
    }
    Ok(())
}

#[test]
fn finish_rejects_missing_outcome_as_internal() -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = user_and_delete()?;
    record(&mut bulk, Ok(BulkSuccess::new(201)))?;
    assert!(bulk.next_step().is_some());
    assert!(bulk.next_step().is_none());

    let error = bulk.finish().err().ok_or("expected response count error")?;
    assert_internal_response_error(&error, 1);
    Ok(())
}

#[test]
fn finish_preserves_successful_order() -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = user_and_delete()?;
    record(&mut bulk, Ok(BulkSuccess::new(201)))?;
    record(&mut bulk, Ok(BulkSuccess::new(204)))?;
    let response = bulk.finish()?;

    assert_eq!(response.operations.len(), 2);
    assert_eq!(response.operations[0].method, "POST");
    assert_eq!(response.operations[1].method, "DELETE");
    Ok(())
}

#[test]
fn finish_accepts_fail_on_errors_truncation() -> Result<(), Box<dyn std::error::Error>> {
    let mut bulk = users(Some(1), 2)?;
    record(&mut bulk, Err(failure("400")))?;
    let response = bulk.finish()?;

    assert_eq!(response.operations.len(), 1);
    Ok(())
}

fn assert_bulk_payload_limit(error: &scimera::v2::ScimError, actual: usize, maximum: usize) {
    assert_eq!(error.status(), ScimStatus::PAYLOAD_TOO_LARGE);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::PayloadLimit {
            actual: observed,
            maximum: configured,
        }) if *observed == actual && *configured == maximum
    ));
}

fn assert_internal_response_error(error: &scimera::v2::ScimError, index: usize) {
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        scimera::v2::ScimError::Bulk(BulkError::ResponseValidation { context, .. })
            if context.index == index && context.phase == OperationPhase::ResponseValidation
    ));
}

fn valid_bulk_body() -> &'static str {
    r#"{"schemas":["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],"Operations":[{"method":"POST","bulkId":"user1","path":"/Users","data":{"userName":"a@example.com"}}]}"#
}

fn oversized_bulk_body(maximum: usize) -> String {
    format!(
        r#"{{"schemas":["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],"Operations":[],"padding":"{}"}}"#,
        "x".repeat(maximum)
    )
}

fn users(fail_on_errors: Option<usize>, count: usize) -> Result<Bulk, scimera::v2::ScimError> {
    let operations: Vec<Value> = (1..=count)
        .map(|n| {
            json!({"method": "POST", "bulkId": format!("user{n}"), "path": "/Users",
                "data": {"userName": format!("user{n}@example.com")}})
        })
        .collect();
    let mut body = json!({"Operations": operations});
    if let Some(limit) = fail_on_errors {
        body["failOnErrors"] = limit.into();
    }
    Scim::default().bulk_tolerant(body.to_string())
}

fn user_and_delete() -> Result<Bulk, scimera::v2::ScimError> {
    Scim::default().bulk_tolerant(
        json!({
            "Operations": [
                {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
                {"method": "DELETE", "path": "/Users/1"}
            ]
        })
        .to_string(),
    )
}

fn record(
    bulk: &mut Bulk,
    outcome: Result<BulkSuccess, BulkFailure>,
) -> Result<(), Box<dyn std::error::Error>> {
    bulk.next_step().ok_or("expected a step")?.record(outcome);
    Ok(())
}

fn failure(status: &str) -> BulkFailure {
    let mut error = ErrorResponse::new(ScimStatus::BAD_REQUEST, None, "failed");
    status.clone_into(&mut error.status);
    error.into()
}

fn response(method: &str, status: &str) -> BulkOperationResponse {
    BulkOperationResponse {
        method: method.to_owned(),
        bulk_id: None,
        version: None,
        location: None,
        status: status.to_owned(),
        response: None,
    }
}
