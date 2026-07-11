use scim_rs::v2::{
    BulkOperationResponse, BulkPlanner, BulkRequest, BulkResponse, ScimLimits, ScimType,
    BULK_REQUEST_SCHEMA, BULK_RESPONSE_SCHEMA,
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

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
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

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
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

    let result = BulkPlanner::new(request).resolve_dependencies();
    assert!(result.is_err());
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

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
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

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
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

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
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

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn fallible_build_response_rejects_malformed_status() -> Result<(), Box<dyn std::error::Error>> {
    let plan = plan_with_fail_on_errors(1)?;
    let error = plan
        .try_build_response(vec![response("POST", "not-a-status")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected malformed status error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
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
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let empty_method = BulkResponse::new(vec![response("", "201")]);
    assert_eq!(
        empty_method
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected empty method error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let bad_status = BulkResponse::new(vec![response("POST", "not-a-status")]);
    assert_eq!(
        bad_status
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected bad status error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let mut bad_version_response = response("PUT", "200");
    bad_version_response.version = Some("not-an-etag".to_owned());
    let bad_version = BulkResponse::new(vec![bad_version_response]);
    assert_eq!(
        bad_version
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected bad version error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );
    Ok(())
}

fn plan_with_fail_on_errors(
    fail_on_errors: usize,
) -> Result<scim_rs::v2::BulkPlan, Box<dyn std::error::Error>> {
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
