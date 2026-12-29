//! RFC 7644 section 3.7: a bad operation becomes a result, and every result is reported.

use scimera::v2::{
    Bulk, BulkFailure, BulkOperationResponse, BulkResponse, BulkSuccess, Scim, ScimError,
    ScimStatus,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn bulk(body: &Value) -> Result<Bulk, ScimError> {
    Scim::default().bulk_tolerant(body.to_string())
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
    let mut problems = Vec::new();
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
        let batch = match bulk(&json!({"Operations": [post("a"), bad, post("b")]})) {
            Ok(batch) => batch,
            Err(error) => {
                problems.push(format!("{name} rejected the batch: {error}"));
                continue;
            }
        };
        let (executed, response) = run(batch)?;
        assert_eq!(executed, [0, 2], "{name}");
        let entry = &response.to_json_value()?["Operations"][1];
        assert_eq!(entry["method"], bad["method"], "{name}");
        assert_eq!(entry["status"], "400", "{name}");
        assert_eq!(entry["response"]["status"], "400", "{name}");
        assert_eq!(entry["response"]["scimType"], scim_type, "{name}");
    }
    assert!(problems.is_empty(), "{problems:#?}");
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
fn reports_every_recorded_result_up_to_the_error_limit() -> TestResult {
    let mut batch =
        bulk(&json!({"failOnErrors": 1, "Operations": [post("a"), post("b"), post("c")]}))?;
    batch
        .next_step()
        .ok_or("first step")?
        .record(Ok(BulkSuccess::created("https://example.com/v2/Users/a")));
    batch
        .next_step()
        .ok_or("second step")?
        .record(Err(BulkFailure::from(ScimError::not_unique("userName"))));
    assert!(batch.next_step().is_none());
    let response = batch.finish()?;
    let statuses: Vec<_> = response.operations.iter().map(|o| &o.status).collect();
    assert_eq!(statuses, ["201", "409"]);
    assert_eq!(response.operations[0].bulk_id.as_deref(), Some("a"));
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
    let mut accepted = Vec::new();
    for (name, invalid) in [
        ("no location", json!({"method": "PUT", "status": "200"})),
        (
            "no bulkId",
            json!({"method": "POST", "location": url, "status": "201"}),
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
        match BulkResponse::new(vec![operation]).validate() {
            Ok(()) => accepted.push(name),
            Err(error) => assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR, "{name}"),
        }
    }
    assert!(accepted.is_empty(), "accepted {accepted:?}");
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
