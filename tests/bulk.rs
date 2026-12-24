use scimera::v2::error::{BulkError, OperationPhase};
use scimera::v2::{
    BulkOperationResponse, BulkPlanner, BulkRequest, BulkResponse, ScimLimits, ScimStatus,
    ScimType, BULK_REQUEST_SCHEMA, BULK_RESPONSE_SCHEMA,
};
use serde_json::json;

#[test]
fn plans_bulk_dependencies() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value(json!({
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
    }))?;

    let plan = BulkPlanner::new(request).resolve_dependencies()?;
    let operations = plan.operations();
    assert_eq!(operations[0].bulk_id.as_deref(), Some("user1"));
    assert_eq!(operations[1].bulk_id.as_deref(), Some("group1"));
    assert_eq!(plan.dependencies().len(), 1);
    Ok(())
}

#[test]
fn bulk_request_validation_accepts_valid_message() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}},
            {"method": "PUT", "path": "/Users/1", "version": "W/\"abc\"", "data": {"userName": "updated@example.com"}},
            {"method": "PATCH", "path": "/Users/1", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}},
            {"method": "DELETE", "path": "/Users/2", "version": "W/\"def\""}
        ]
    }))?;

    request.validate()?;
    Ok(())
}

#[test]
fn bulk_request_validation_accepts_standard_resource_targets(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "schema1", "path": "/Schemas", "data": {"id": "urn:example:schemas:Custom"}},
            {"method": "PUT", "path": "/ResourceTypes/Custom", "data": {"name": "Custom"}}
        ]
    }))?;

    request.validate()?;
    Ok(())
}

#[test]
fn bulk_request_strict_helpers_reject_missing_schemas() {
    let result = BulkRequest::from_json_value(json!({
        "Operations": []
    }));

    assert!(result.is_err());
}

#[test]
fn bulk_request_tolerant_helpers_fill_only_absent_schemas() -> Result<(), Box<dyn std::error::Error>>
{
    let request = BulkRequest::from_json_str_tolerant(
        r#"{"Operations":[{"method":"POST","bulkId":"user1","path":"/Users","data":{"userName":"a@example.com"}}]}"#,
    )?;

    assert_eq!(request.schemas, vec![BULK_REQUEST_SCHEMA.to_owned()]);
    Ok(())
}

#[test]
fn bulk_request_json_helpers_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_slice(
        br#"{"schemas":["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],"Operations":[{"method":"POST","bulkId":"user1","path":"/Users","data":{"userName":"a@example.com"}}]}"#,
    )?;
    let value = request.to_json_value()?;

    assert_eq!(value["schemas"][0], BULK_REQUEST_SCHEMA);
    assert!(request.to_json_string()?.contains(BULK_REQUEST_SCHEMA));
    Ok(())
}

#[test]
fn bulk_request_tolerant_with_limits_rejects_payload_size_before_deserialize(
) -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_bulk_payload_size: 8,
        ..ScimLimits::default()
    };

    let error = BulkRequest::from_json_slice_tolerant_with_limits(br#"{"Operations":[]}"#, limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected size limit error"))?;

    assert_bulk_payload_limit(&error, br#"{"Operations":[]}"#.len(), 8);
    Ok(())
}

#[test]
fn bulk_request_tolerant_helpers_do_not_hide_wrong_schemas(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}}
        ]
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected wrong schema error"))?;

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
        let request = BulkRequest::from_json_value_tolerant(body)?;
        let error = request
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid BulkRequest path error"))?;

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
        let request = BulkRequest::from_json_value_tolerant(body)?;
        let error = request
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid BulkRequest version error"))?;

        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    }
    Ok(())
}

#[test]
fn bulk_request_validation_rejects_wrong_schema_empty_operations_and_empty_path(
) -> Result<(), Box<dyn std::error::Error>> {
    let wrong_schema = BulkRequest::from_json_value(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}}
        ]
    }))?;
    assert_eq!(
        wrong_schema
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let extra_schema = BulkRequest::from_json_value(json!({
        "schemas": [BULK_REQUEST_SCHEMA, "urn:example:extra"],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}}
        ]
    }))?;
    assert_eq!(
        extra_schema
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected extra schema error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let duplicate_schema = BulkRequest::from_json_value(json!({
        "schemas": [BULK_REQUEST_SCHEMA, BULK_REQUEST_SCHEMA],
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}}
        ]
    }))?;
    assert_eq!(
        duplicate_schema
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected duplicate schema error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let empty = BulkRequest::from_json_value_tolerant(json!({
        "Operations": []
    }))?;
    assert_eq!(
        empty
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected empty operations error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let empty_path = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "path": "", "data": {"userName": "sebas@example.com"}}
        ]
    }))?;
    assert_eq!(
        empty_path
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid path error"))?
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
        let request = BulkRequest::from_json_value_tolerant(body)?;
        let error = request
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid BulkRequest error"))?;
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
        let request = BulkRequest::from_json_value_tolerant(body)?;
        assert_eq!(
            request
                .validate()
                .err()
                .ok_or_else(|| std::io::Error::other("expected invalid BulkRequest path"))?
                .scim_type(),
            Some(ScimType::InvalidPath)
        );
    }
    Ok(())
}

#[test]
fn bulk_request_validation_enforces_operation_limit() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "user2", "path": "/Users", "data": {"userName": "b@example.com"}}
        ]
    }))?;
    let limits = ScimLimits {
        max_bulk_operations: 1,
        ..ScimLimits::default()
    };

    let error = request
        .validate_with_limits(limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected tooMany error"))?;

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
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "a", "path": "/Users", "data": {"ref": "bulkId:b"}},
            {"method": "POST", "bulkId": "b", "path": "/Users", "data": {"ref": "bulkId:a"}}
        ]
    }))?;

    let error = BulkPlanner::new(request)
        .resolve_dependencies()
        .err()
        .ok_or_else(|| std::io::Error::other("expected dependency cycle"))?;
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
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "a", "path": "/Users", "data": {"ref": "bulkId:b"}},
            {"method": "POST", "bulkId": "b", "path": "/Users", "data": {"ref": "bulkId:c"}},
            {"method": "POST", "bulkId": "c", "path": "/Users", "data": {"ref": "bulkId:b"}}
        ]
    }))?;

    let error = BulkPlanner::new(request)
        .resolve_dependencies()
        .err()
        .ok_or_else(|| std::io::Error::other("expected dependency cycle"))?;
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
                json!({"ref": format!("bulkId:u{}", index + 1)})
            } else {
                json!({})
            };
            json!({"method": "POST", "bulkId": format!("u{index}"), "path": "/Users", "data": data})
        })
        .collect::<Vec<_>>();
    let request = BulkRequest::from_json_value_tolerant(json!({"Operations": operations}))?;

    let plan = std::thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            BulkPlanner::new(request)
                .max_operations(OPERATIONS)
                .resolve_dependencies()
        })?
        .join()
        .map_err(|_| std::io::Error::other("planning thread panicked"))??;

    let planned = plan.operations();
    assert_eq!(planned.len(), OPERATIONS);
    for (position, operation) in planned.iter().enumerate() {
        let expected = format!("u{}", OPERATIONS - 1 - position);
        assert_eq!(operation.bulk_id.as_deref(), Some(expected.as_str()));
    }
    Ok(())
}

#[test]
fn planner_accepts_bulk_id_reference_in_standard_resource_path(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "sebas@example.com"}},
            {"method": "PATCH", "path": "/Users/bulkId:user1", "data": {"Operations": [{"op": "replace", "path": "active", "value": true}]}}
        ]
    }))?;

    let plan = BulkPlanner::new(request).resolve_dependencies()?;

    assert_eq!(plan.dependencies().len(), 1);
    assert_eq!(plan.dependencies()[0].bulk_id, "user1");
    Ok(())
}

#[test]
fn planner_rejects_unknown_bulk_id_references() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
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
    }))?;

    let error = BulkPlanner::new(request)
        .resolve_dependencies()
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown bulkId reference error"))?;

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

    let error = BulkRequest::from_json_slice_with_limits(br#"{"Operations":[]}"#, limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected size limit error"))?;

    assert_bulk_payload_limit(&error, br#"{"Operations":[]}"#.len(), 8);
    Ok(())
}

#[test]
fn planner_rejects_externally_reported_payload_size() -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_bulk_payload_size: 16,
        ..ScimLimits::default()
    };
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}}
        ]
    }))?;

    let error = BulkPlanner::new(request)
        .limits(limits)
        .payload_size_bytes(17)
        .resolve_dependencies()
        .err()
        .ok_or_else(|| std::io::Error::other("expected size limit error"))?;

    assert_bulk_payload_limit(&error, 17, 16);
    Ok(())
}

#[test]
fn build_response_honors_fail_on_errors_limit() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "failOnErrors": 1,
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "user2", "path": "/Users", "data": {"userName": "b@example.com"}},
            {"method": "POST", "bulkId": "user3", "path": "/Users", "data": {"userName": "c@example.com"}}
        ]
    }))?;
    let plan = BulkPlanner::new(request).resolve_dependencies()?;
    let responses = vec![
        response("POST", "201"),
        response("POST", "400"),
        response("POST", "201"),
    ];

    assert_eq!(plan.fail_on_errors(), Some(1));
    assert!(plan.should_stop_after_errors(&responses[..2]));
    let bulk_response = plan.build_response(responses);

    assert_eq!(bulk_response.operations.len(), 2);
    assert_eq!(bulk_response.operations[1].status, "400");
    Ok(())
}

#[test]
fn build_response_without_fail_on_errors_keeps_all_responses(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "user2", "path": "/Users", "data": {"userName": "b@example.com"}}
        ]
    }))?;
    let plan = BulkPlanner::new(request).resolve_dependencies()?;
    let bulk_response = plan.build_response(vec![response("POST", "400"), response("POST", "201")]);

    assert_eq!(bulk_response.operations.len(), 2);
    Ok(())
}

#[test]
fn fallible_fail_on_errors_rejects_malformed_status() -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan_with_fail_on_errors(1)?;
    let responses = vec![response("POST", "not-a-status")];
    let error = plan
        .try_should_stop_after_errors(&responses)
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed status error"))?;

    assert_internal_response_error(&error, 0);
    Ok(())
}

#[test]
fn fallible_build_response_rejects_malformed_status() -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan_with_fail_on_errors(1)?;
    let error = plan
        .try_build_response(vec![response("POST", "not-a-status")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed status error"))?;

    assert_internal_response_error(&error, 0);
    Ok(())
}

#[test]
fn infallible_fail_on_errors_counts_malformed_status_as_failure(
) -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan_with_fail_on_errors(1)?;
    let responses = vec![response("POST", "not-a-status"), response("POST", "201")];

    assert!(plan.should_stop_after_errors(&responses[..1]));
    let bulk_response = plan.build_response(responses);
    assert_eq!(bulk_response.operations.len(), 1);
    assert_eq!(bulk_response.operations[0].status, "not-a-status");
    Ok(())
}

#[test]
fn fail_on_errors_counts_standard_failure_statuses() -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan_with_fail_on_errors(1)?;
    for status in ["400", "409", "500"] {
        let responses = vec![response("POST", status)];
        assert!(
            plan.try_should_stop_after_errors(&responses)?,
            "{status} should count as failure"
        );
    }
    Ok(())
}

#[test]
fn fail_on_errors_ignores_standard_success_statuses() -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan_with_fail_on_errors(1)?;
    for status in ["200", "201", "204", "304"] {
        let responses = vec![response("POST", status)];
        assert!(
            !plan.try_should_stop_after_errors(&responses)?,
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
            .ok_or_else(|| std::io::Error::other("expected extra schema error"))?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );

    let empty_method = BulkResponse::new(vec![response("", "201")]);
    assert_eq!(
        empty_method
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected empty method error"))?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );

    let bad_status = BulkResponse::new(vec![response("POST", "not-a-status")]);
    assert_eq!(
        bad_status
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected bad status error"))?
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
            .ok_or_else(|| std::io::Error::other("expected bad version error"))?
            .status(),
        ScimStatus::INTERNAL_SERVER_ERROR
    );
    Ok(())
}

#[test]
fn bulk_raw_parsers_apply_default_payload_limits() -> Result<(), Box<dyn std::error::Error>> {
    let body = oversized_bulk_body(ScimLimits::default().max_bulk_payload_size);

    for error in [
        BulkRequest::from_json_str(&body).err(),
        BulkRequest::from_json_slice(body.as_bytes()).err(),
        BulkRequest::from_json_str_tolerant(&body).err(),
        BulkRequest::from_json_slice_tolerant(body.as_bytes()).err(),
    ] {
        let error = error.ok_or_else(|| std::io::Error::other("expected default payload limit"))?;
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

    for error in [
        BulkRequest::from_json_str_with_limits(body, limits).err(),
        BulkRequest::from_json_slice_with_limits(body.as_bytes(), limits).err(),
        BulkRequest::from_json_str_tolerant_with_limits(body, limits).err(),
        BulkRequest::from_json_slice_tolerant_with_limits(body.as_bytes(), limits).err(),
    ] {
        let error =
            error.ok_or_else(|| std::io::Error::other("expected explicit payload limit"))?;
        assert_bulk_payload_limit(&error, body.len(), body.len() - 1);
    }
    Ok(())
}

#[test]
fn duplicate_bulk_ids_preserve_origin_and_current_indices() -> Result<(), Box<dyn std::error::Error>>
{
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "secret-id", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "other", "path": "/Users", "data": {"userName": "b@example.com"}},
            {"method": "POST", "bulkId": "secret-id", "path": "/Users", "data": {"userName": "c@example.com"}}
        ]
    }))?;

    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected duplicate bulkId"))?;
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
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "DELETE", "path": "/Users/1", "data": {"unexpected": true}}
        ]
    }))?;

    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected operation validation error"))?;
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
            .ok_or_else(|| std::io::Error::other("expected malformed response field"))?;
        assert_internal_response_error(&error, 1);
        let wire = serde_json::to_string(&error.to_error_response())?;
        assert!(!wire.contains("secret"));
    }
    Ok(())
}

#[test]
fn fallible_response_build_rejects_method_order_and_count_as_internal(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "DELETE", "path": "/Users/1"}
        ]
    }))?;
    let plan = BulkPlanner::new(request).resolve_dependencies()?;

    let order_error = plan
        .try_build_response(vec![response("DELETE", "204"), response("POST", "201")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected response order error"))?;
    assert_internal_response_error(&order_error, 0);

    let count_error = plan
        .try_build_response(vec![response("POST", "201")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected response count error"))?;
    assert_internal_response_error(&count_error, 1);
    Ok(())
}

#[test]
fn fallible_response_build_preserves_successful_order() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "DELETE", "path": "/Users/1"}
        ]
    }))?;
    let plan = BulkPlanner::new(request).resolve_dependencies()?;
    let response =
        plan.try_build_response(vec![response("POST", "201"), response("DELETE", "204")])?;

    assert_eq!(response.operations.len(), 2);
    Ok(())
}

#[test]
fn fallible_response_build_accepts_fail_on_errors_truncation(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "failOnErrors": 1,
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}},
            {"method": "POST", "bulkId": "user2", "path": "/Users", "data": {"userName": "b@example.com"}}
        ]
    }))?;
    let plan = BulkPlanner::new(request).resolve_dependencies()?;
    let response = plan.try_build_response(vec![response("POST", "400")])?;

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

fn plan_with_fail_on_errors(
    fail_on_errors: usize,
) -> Result<scimera::v2::BulkPlan, Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_value_tolerant(json!({
        "failOnErrors": fail_on_errors,
        "Operations": [
            {"method": "POST", "bulkId": "user1", "path": "/Users", "data": {"userName": "a@example.com"}}
        ]
    }))?;
    Ok(BulkPlanner::new(request).resolve_dependencies()?)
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
