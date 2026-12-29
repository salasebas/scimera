//! RFC 7644 section 3.7: a bad operation becomes a result, and every result is reported.

use scimera::v2::{
    Bulk, BulkFailure, BulkOperationResponse, BulkResponse, BulkSuccess, Scim, ScimError,
    ScimStatus,
};
use serde_json::{json, Value};

const BASE_URL: &str = "https://example.com/v2";

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn bulk(body: &Value) -> Result<Bulk, ScimError> {
    Scim::default().bulk_tolerant(body.to_string(), BASE_URL)
}

fn post(id: &str) -> Value {
    json!({"method": "POST", "path": "/Users", "bulkId": id, "data": {"userName": id}})
}

fn run(mut bulk: Bulk) -> Result<(Vec<usize>, BulkResponse), ScimError> {
    let mut executed = Vec::new();
    while let Some(step) = bulk.next_step() {
        let index = step.index();
        executed.push(index);
        step.record(Ok(BulkSuccess::ok(format!(
            "https://example.com/v2/Users/{index}"
        ))));
    }
    Ok((executed, bulk.finish()?))
}

#[test]
fn a_bad_operation_becomes_a_result_and_the_rest_run() -> TestResult {
    let data = json!({"userName": "x"});
    for (name, bad, scim_type) in [
        (
            "path",
            json!({"method": "DELETE", "path": "/Users/1/extra"}),
            "invalidPath",
        ),
        ("missing path", json!({"method": "DELETE"}), "invalidSyntax"),
        (
            "path type",
            json!({"method": "DELETE", "path": 5}),
            "invalidSyntax",
        ),
        (
            "missing data",
            json!({"method": "PUT", "path": "/Users/1"}),
            "invalidValue",
        ),
        (
            "version",
            json!({"method": "PUT", "path": "/Users/1", "version": "x", "data": data}),
            "invalidValue",
        ),
        (
            "missing bulkId",
            json!({"method": "POST", "path": "/Users", "data": data}),
            "invalidValue",
        ),
        (
            "bulkId type",
            json!({"method": "POST", "path": "/Users", "bulkId": 5, "data": data}),
            "invalidSyntax",
        ),
        (
            "unknown reference",
            json!({"method": "DELETE", "path": "/Users/bulkId:none"}),
            "invalidValue",
        ),
        (
            "method",
            json!({"method": "GET", "path": "/Users/1"}),
            "invalidSyntax",
        ),
    ] {
        let batch = bulk(&json!({"Operations": [post("a"), bad, post("b")]}))
            .map_err(|error| format!("{name}: {error}"))?;
        let (executed, response) = run(batch)?;
        assert_eq!(executed, [0, 2], "{name}");
        let entry = &response.to_json_value()?["Operations"][1];
        assert_eq!(entry["method"], bad["method"], "{name}");
        assert_eq!(
            entry["location"].is_null(),
            bad["method"] == "POST",
            "{name}"
        );
        assert_eq!(entry["status"], "400", "{name}");
        assert_eq!(entry["response"]["status"], "400", "{name}");
        assert_eq!(entry["response"]["scimType"], scim_type, "{name}");
    }
    Ok(())
}

#[test]
fn a_bad_operation_counts_toward_fail_on_errors_in_its_turn() -> TestResult {
    let bad = json!({"method": "DELETE", "path": "/Users/1/extra"});
    let batch = bulk(&json!({"failOnErrors": 1, "Operations": [post("a"), bad, post("b")]}))?;
    let (executed, response) = run(batch)?;
    assert_eq!(executed, [0]);
    assert_eq!(response.operations.len(), 2);
    assert_eq!(response.operations[1].status, "400");
    Ok(())
}

#[test]
fn a_success_without_a_location_is_an_output_error() -> TestResult {
    let mut batch = bulk(&json!({"Operations": [post("a")]}))?;
    batch
        .next_step()
        .ok_or("step")?
        .record(Ok(BulkSuccess::new(201)));
    let error = batch.finish().err().ok_or("accepted no location")?;
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    Ok(())
}

#[test]
fn response_validation_rejects_results_that_break_the_response_rules() -> TestResult {
    let url = "https://example.com/v2/Users/1";
    let error = |status: &str| json!({"schemas": ["urn:ietf:params:scim:api:messages:2.0:Error"], "status": status});
    let listed = json!([error("400")["schemas"], "400", null, null]);
    for (name, invalid) in [
        ("no location", json!({"method": "PUT", "status": "200"})),
        (
            "no bulkId",
            json!({"method": "POST", "location": url, "status": "201"}),
        ),
        (
            "blank bulkId",
            json!({"method": "POST", "bulkId": " ", "location": url, "status": "201"}),
        ),
        (
            "blank location",
            json!({"method": "PUT", "location": " ", "status": "200"}),
        ),
        (
            "Error as an array",
            json!({"method": "PUT", "location": url, "status": "400", "response": listed}),
        ),
        (
            "no error body",
            json!({"method": "PUT", "location": url, "status": "400"}),
        ),
        (
            "no Error",
            json!({"method": "PUT", "location": url, "status": "400", "response": {"hello": 1}}),
        ),
        (
            "status mismatch",
            json!({"method": "PUT", "location": url, "status": "409", "response": error("400")}),
        ),
        (
            "no body for 3xx",
            json!({"method": "PUT", "location": url, "status": "304"}),
        ),
        (
            "failed PUT without location",
            json!({"method": "PUT", "status": "400", "response": error("400")}),
        ),
    ] {
        let operation: BulkOperationResponse = serde_json::from_value(invalid)?;
        let error = BulkResponse::new(vec![operation])
            .validate()
            .err()
            .ok_or_else(|| format!("accepted {name}"))?;
        assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR, "{name}");
    }
    Ok(())
}

#[test]
fn fields_that_a_method_does_not_use_are_ignored() -> TestResult {
    let mut create = post("a");
    create["version"] = "not-an-etag".into();
    let delete = json!({"method": "DELETE", "path": "/Users/1", "data": {"ref": "bulkId:none"}});
    let mut batch = bulk(&json!({"Operations": [create, delete]}))?;
    for _ in 0..2 {
        let step = batch.next_step().ok_or("step")?;
        assert_eq!(step.operation().version, None);
        assert!(step.references().is_empty());
        assert_eq!(step.operation().data.is_some(), step.index() == 0);
        step.record(Ok(BulkSuccess::ok("https://example.com/v2/Users/1")));
    }
    batch.finish()?;
    Ok(())
}

#[test]
fn rfc_7644_section_3_7_response_examples_validate() -> TestResult {
    let user = |id: &str| format!("https://example.com/v2/Users/{id}");
    let error = |status: &str, detail: &str| {
        json!({"schemas": ["urn:ietf:params:scim:api:messages:2.0:Error"],
            "status": status, "detail": detail})
    };
    let changed = error("412", "Failed to update.  Resource changed on the server.");
    let mut syntax = error(
        "400",
        "Request is unparsable, syntactically incorrect, or violates schema.",
    );
    syntax["scimType"] = "invalidSyntax".into();
    let failed_post = json!({"method": "POST", "bulkId": "qwerty", "status": "400",
        "response": syntax});
    for operations in [
        json!([
            {"location": user("92b725cd"), "method": "POST", "bulkId": "qwerty",
                "version": "W/\"4weymrEsh5O6cAEK\"", "status": {"code": "201"}},
            {"location": "https://example.com/v2/Groups/e9e30dba", "method": "POST",
                "bulkId": "ytrewq", "version": "W/\"lha5bbazU3fNvfe5\"", "status": {"code": "201"}}
        ]),
        json!([
            {"location": user("92b725cd"), "method": "POST", "bulkId": "qwerty",
                "version": "W/\"oY4m4wn58tkVjJxK\"", "status": "201"},
            {"location": user("b7c14771"), "method": "PUT",
                "version": "W/\"huJj29dMNgu3WXPD\"", "status": "200"},
            {"location": user("5d8d29d3"), "method": "PATCH",
                "version": "W/\"huJj29dMNgu3WXPD\"", "status": "200"},
            {"location": user("e9025315"), "method": "DELETE", "status": "204"}
        ]),
        json!([failed_post]),
        json!([
            failed_post,
            {"location": user("b7c14771"), "method": "PUT", "status": "412", "response": changed},
            {"location": user("5d8d29d3"), "method": "PATCH", "status": "412", "response": changed},
            {"location": user("e9025315"), "method": "DELETE", "status": "404",
                "response": error("404", "Resource does not exist.")}
        ]),
    ] {
        let response: BulkResponse = serde_json::from_value(json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkResponse"],
            "Operations": operations
        }))?;
        response.validate()?;
        assert!(response.to_json_value()?["Operations"][0]["status"].is_string());
    }
    Ok(())
}

#[test]
fn failures_report_the_url_of_their_target() -> TestResult {
    let rejected = |path: &str| -> Result<Value, Box<dyn std::error::Error>> {
        let bulk = bulk(&json!({"Operations": [{"method": "PUT", "path": path}]}))?;
        Ok(bulk.finish()?.to_json_value()?["Operations"][0]["location"].take())
    };
    for (path, location) in [
        ("/Users/1", "https://example.com/v2/Users/1"),
        ("/Users/x%2Fy", "https://example.com/v2/Users/x%2Fy"),
        ("/Users/é", "https://example.com/v2/Users/%C3%A9"),
        ("Users/a b", "https://example.com/v2/Users/a%20b"),
        ("//evil.example/1", "https://example.com/v2//evil.example/1"),
        ("", "https://example.com/v2/"),
    ] {
        assert_eq!(rejected(path)?, location, "{path}");
    }

    let mut batch = bulk(&json!({"Operations": [
        post("a"),
        {"method": "DELETE", "path": "/Users/bulkId:a"},
        {"method": "DELETE", "path": "/Users/2"}
    ]}))?;
    let missing = || BulkFailure::from(ScimError::not_found("User"));
    let url = "https://example.com/v2/Users/1";
    batch
        .next_step()
        .ok_or("POST")?
        .record(Ok(BulkSuccess::created(url)));
    let mut delete = batch.next_step().ok_or("DELETE")?;
    delete.resolve_references(|_| Some("1".into()))?;
    delete.record(Err(missing()));
    let adapter_url = "https://eu.example.com/v2/Users/2";
    batch
        .next_step()
        .ok_or("second DELETE")?
        .record(Err(missing().location(adapter_url)));
    let response = batch.finish()?;
    let locations: Vec<_> = response
        .operations
        .iter()
        .map(|operation| operation.location.as_deref())
        .collect();
    assert_eq!(locations, [Some(url), Some(url), Some(adapter_url)]);
    Ok(())
}

#[test]
fn an_invalid_base_url_is_a_server_error() -> TestResult {
    let body = json!({"Operations": [post("a")]}).to_string();
    for base_url in [
        "",
        "/v2",
        "example.com",
        "https:/v2",
        "https://:443/v2",
        "https://h/v2?a=b",
        "https://h/v2#a",
    ] {
        let error = Scim::default()
            .bulk_tolerant(&body, base_url)
            .err()
            .ok_or_else(|| format!("accepted {base_url}"))?;
        assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    }
    Ok(())
}

#[test]
fn a_base_url_can_end_with_a_slash() -> TestResult {
    let body = json!({"Operations": [{"method": "PUT", "path": "/Users/1"}]});
    let batch = Scim::default().bulk_tolerant(body.to_string(), "https://h/v2/")?;
    let location = batch.finish()?.operations.remove(0).location;
    assert_eq!(location.as_deref(), Some("https://h/v2/Users/1"));
    Ok(())
}

#[test]
fn entries_follow_the_request_order() -> TestResult {
    let group = json!({"method": "POST", "path": "/Groups", "bulkId": "g",
        "data": {"members": [{"value": "bulkId:u"}]}});
    let bad = json!({"method": "DELETE", "path": "/Nowhere/1"});
    let batch = bulk(&json!({"Operations": [group, bad, post("u")]}))?;
    let (executed, response) = run(batch)?;
    assert_eq!(executed, [2, 0]);
    let ids: Vec<_> = response
        .operations
        .iter()
        .map(|operation| operation.bulk_id.as_deref())
        .collect();
    assert_eq!(ids, [Some("g"), None, Some("u")]);
    Ok(())
}

#[test]
fn a_reference_to_a_rejected_create_fails_only_its_own_operation() -> TestResult {
    let mut create = post("u");
    create["path"] = "/Nowhere".into();
    let delete = json!({"method": "DELETE", "path": "/Users/bulkId:u"});
    let mut batch = bulk(&json!({"Operations": [delete, create, post("b")]}))?;
    let mut step = batch.next_step().ok_or("dependent step")?;
    assert_eq!(step.index(), 0);
    let error = step.resolve_references(|_| None).err().ok_or("resolved")?;
    step.record(Err(error.into()));
    batch
        .next_step()
        .ok_or("last step")?
        .record(Ok(BulkSuccess::created("https://example.com/v2/Users/b")));
    let response = batch.finish()?;
    let statuses: Vec<_> = response.operations.iter().map(|o| &o.status).collect();
    assert_eq!(statuses, ["409", "400", "201"]);
    Ok(())
}

#[test]
fn envelope_faults_reject_the_request() -> TestResult {
    let mut unnamed = post("a");
    unnamed["method"].take();
    let mut empty = post("a");
    empty["method"] = "".into();
    let mut bad_duplicate = post("a");
    bad_duplicate["path"] = "/Nowhere".into();
    for (name, body) in [
        ("no Operations", json!({})),
        ("empty Operations", json!({"Operations": []})),
        (
            "failOnErrors",
            json!({"failOnErrors": "1", "Operations": [post("a")]}),
        ),
        (
            "null schemas",
            json!({"schemas": null, "Operations": [post("a")]}),
        ),
        ("entry type", json!({"Operations": [post("a"), 5]})),
        (
            "entry as an array",
            json!({"Operations": [["DELETE", null, null, "/Users/1", null]]}),
        ),
        ("no method", json!({"Operations": [post("b"), unnamed]})),
        ("empty method", json!({"Operations": [post("b"), empty]})),
        (
            "duplicate bulkId",
            json!({"Operations": [post("a"), bad_duplicate]}),
        ),
    ] {
        let error = bulk(&body)
            .err()
            .ok_or_else(|| format!("accepted {name}"))?;
        assert_eq!(error.status(), ScimStatus::BAD_REQUEST, "{name}");
    }
    Ok(())
}

#[test]
fn a_repeated_field_rejects_its_operation() -> TestResult {
    let body = r#"{"schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"], "Operations": [
        {"method": "DELETE", "path": "/Users/1", "path": "/Users/2"},
        {"method": "DELETE", "path": "/Users/3"}
    ]}"#;
    let scim = Scim::default();
    for mut batch in [
        scim.bulk(body, BASE_URL)?,
        scim.bulk_tolerant(body, BASE_URL)?,
    ] {
        assert_eq!(batch.next_step().ok_or("step")?.index(), 1);
        assert_eq!(batch.rejections().len(), 1);
    }
    Ok(())
}

#[test]
fn a_repeated_method_rejects_its_operation_in_any_order() -> TestResult {
    for repeated in [
        r#""method": "DELETE", "method": null"#,
        r#""method": null, "method": "DELETE""#,
    ] {
        let body = format!(
            r#"{{"Operations": [{{{repeated}, "path": "/Users/1"}},
            {{"method": "DELETE", "path": "/Users/3"}}]}}"#
        );
        let (executed, response) = run(Scim::default().bulk_tolerant(body, BASE_URL)?)?;
        assert_eq!(executed, [1], "{repeated}");
        assert_eq!(response.operations[0].method, "DELETE");
        assert_eq!(response.operations[0].status, "400");
    }
    Ok(())
}

#[test]
fn a_body_that_is_not_a_utf_8_json_object_is_rejected() -> TestResult {
    let schema = "urn:ietf:params:scim:api:messages:2.0:BulkRequest";
    let delete = json!({"method": "DELETE", "path": "/Users/1", "extra": "!"});
    let valid = json!({"schemas": [schema], "Operations": [delete]}).to_string();
    let scim = Scim::default();
    assert!(scim.bulk(&valid, BASE_URL)?.next_step().is_some());

    let mut invalid_utf_8 = valid.into_bytes();
    for byte in &mut invalid_utf_8 {
        if *byte == b'!' {
            *byte = 0xff;
        }
    }
    let array = json!([[schema], null, [delete]]).to_string().into_bytes();
    for body in [invalid_utf_8, array] {
        for parsed in [
            scim.bulk(&body, BASE_URL),
            scim.bulk_tolerant(&body, BASE_URL),
        ] {
            let error = parsed.err().ok_or("accepted the body")?;
            assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
        }
    }
    Ok(())
}

#[test]
fn rejections_follow_the_request_order() -> TestResult {
    let unknown = json!({"method": "DELETE", "path": "/Users/bulkId:none"});
    let bad = json!({"method": "DELETE", "path": "/Nowhere/1"});
    let batch = bulk(&json!({"Operations": [unknown, bad]}))?;
    let rejections: Vec<_> = batch.rejections().iter().map(ToString::to_string).collect();
    assert_eq!(rejections.len(), 2);
    assert!(rejections[0].contains("index: 0"), "{rejections:?}");
    assert!(rejections[1].contains("index: 1"), "{rejections:?}");
    Ok(())
}

#[test]
fn a_status_outside_2xx_needs_a_response_body() -> TestResult {
    let url = "https://example.com/v2/Users/1";
    for (body, valid) in [(Value::Null, false), (json!({"moved": true}), true)] {
        let mut batch = bulk(&json!({"Operations": [post("a")]}))?;
        let outcome = BulkSuccess::new(304).location(url).response(body);
        batch.next_step().ok_or("step")?.record(Ok(outcome));
        assert_eq!(batch.finish().is_ok(), valid);
    }
    Ok(())
}
