use scimera::v2::{BulkOperationResponse, BulkPlanner, BulkRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request = BulkRequest::from_json_str(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
            "Operations": [
                {
                    "method": "POST",
                    "bulkId": "user1",
                    "path": "/Users",
                    "data": {"userName": "ada@example.com"}
                },
                {
                    "method": "PATCH",
                    "path": "/Users/bulkId:user1",
                    "data": {
                        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
                        "Operations": [{"op": "replace", "path": "active", "value": true}]
                    }
                }
            ]
        }"#,
    )?;
    let plan = BulkPlanner::new(request)
        .max_operations(100)
        .resolve_dependencies()?;

    assert_eq!(plan.dependencies().len(), 1);

    let response = plan.try_build_response(vec![
        BulkOperationResponse {
            method: "POST".to_owned(),
            bulk_id: Some("user1".to_owned()),
            version: Some("W/\"1\"".to_owned()),
            location: Some("https://example.com/scim/v2/Users/2819c223".to_owned()),
            status: "201".to_owned(),
            response: None,
        },
        BulkOperationResponse {
            method: "PATCH".to_owned(),
            bulk_id: None,
            version: Some("W/\"2\"".to_owned()),
            location: Some("https://example.com/scim/v2/Users/2819c223".to_owned()),
            status: "200".to_owned(),
            response: None,
        },
    ])?;
    response.validate()?;

    Ok(())
}
