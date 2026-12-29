use std::collections::HashMap;

use iri_string::percent_encode::{decode::decode_whatwg_bytes, PercentEncodedForUri};
use scimera::v2::{BulkFailure, BulkMethod, BulkStep, BulkSuccess, ETag, Scim, ScimError, User};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut store = Store::default();
    let mut bulk = Scim::default().bulk(
        r#"{
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
            "Operations": [
                {
                    "method": "PATCH",
                    "path": "/Users/bulkId:ada",
                    "data": {
                        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
                        "Operations": [{"op": "replace", "path": "active", "value": true}]
                    }
                },
                {
                    "method": "POST",
                    "bulkId": "ada",
                    "path": "/Users",
                    "data": {
                        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
                        "userName": "ada@example.com"
                    }
                },
                {"method": "DELETE", "path": "/Users/unknown"}
            ]
        }"#,
        "https://example.com/scim/v2",
    )?;

    while let Some(mut step) = bulk.next_step() {
        let outcome = store.execute(&mut step);
        step.record(outcome);
    }
    let response = bulk.finish()?;

    let statuses: Vec<_> = response
        .operations
        .iter()
        .map(|o| o.status.as_str())
        .collect();
    assert_eq!(statuses, ["200", "201", "404"]);
    Ok(())
}

#[derive(Default)]
struct Store {
    users: HashMap<String, User>,
    created: HashMap<String, String>,
}

impl Store {
    fn execute(&mut self, step: &mut BulkStep<'_>) -> Result<BulkSuccess, BulkFailure> {
        step.resolve_references(|id| self.created.get(id).cloned())?;
        match step.method() {
            BulkMethod::Post => {
                let user: User = step.create()?;
                let id = format!("usr/{}", self.users.len() + 1);
                self.users.insert(id.clone(), user);
                if let Some(bulk_id) = &step.operation().bulk_id {
                    self.created.insert(bulk_id.clone(), id.clone());
                }
                Ok(BulkSuccess::created(location(&id)))
            }
            BulkMethod::Patch => {
                let id = target(step)?;
                let user = self
                    .users
                    .get_mut(&id)
                    .ok_or_else(|| ScimError::not_found("User"))?;
                step.patch()?.apply(user)?;
                let version = ETag::weak_sha256(user)?;
                Ok(BulkSuccess::ok(location(&id)).version(version))
            }
            BulkMethod::Delete => {
                let id = target(step)?;
                self.users
                    .remove(&id)
                    .ok_or_else(|| ScimError::not_found("User"))?;
                Ok(BulkSuccess::no_content(location(&id)))
            }
            BulkMethod::Put => Err(ScimError::not_found("User").into()),
        }
    }
}

fn target(step: &BulkStep<'_>) -> Result<String, ScimError> {
    let segment = step
        .operation()
        .path
        .strip_prefix("/Users/")
        .ok_or_else(|| ScimError::not_found("Resource"))?;
    decode_whatwg_bytes(segment.as_bytes())
        .into_string()
        .map_err(|_| ScimError::not_found("Resource"))
}

fn location(id: &str) -> String {
    format!(
        "https://example.com/scim/v2/Users/{}",
        PercentEncodedForUri::unreserve(id)
    )
}
