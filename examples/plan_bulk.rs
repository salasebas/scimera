use scim_rs::v2::bulk::BulkPlanner;
use scim_rs::v2::BulkRequest;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = serde_json::json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
        "Operations": [
            {
                "method": "POST",
                "bulkId": "user1",
                "path": "/Users",
                "data": {
                    "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
                    "userName": "sebas@example.com"
                }
            }
        ]
    });

    let request: BulkRequest = serde_json::from_value(body)?;
    let plan = BulkPlanner::new(request)
        .max_operations(100)
        .resolve_dependencies()?;

    for op in plan.operations() {
        println!("{op:?}");
    }

    Ok(())
}
