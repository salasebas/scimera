use scimera::v2::{
    error::{AttributeError, SchemaError},
    Group, Resource, Scim, ScimError, User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SECRET: &str = "rejected-value-sentinel";

fn user(attribute: &str, value: Value) -> Value {
    let mut user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "ada"});
    if attribute == ENTERPRISE_USER_SCHEMA {
        user["schemas"] = json!([CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA]);
    }
    user[attribute] = value;
    user
}

/// Reads `resource` through every call that accepts a create or replace body.
fn read<T: Resource>(
    scim: &Scim,
    endpoint: &str,
    resource: &Value,
) -> Result<Vec<Result<T, ScimError>>, Box<dyn std::error::Error>> {
    let body = resource.to_string();
    let mut results = vec![scim.create(&body), scim.replace(&body)];
    let mut bulk = scim.bulk(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:BulkRequest"],
            "Operations": [
                {"method": "POST", "path": endpoint, "bulkId": "a", "data": resource},
                {"method": "PUT", "path": format!("{endpoint}/1"), "data": resource}
            ]
        })
        .to_string(),
    )?;
    let post = bulk.next_step().ok_or("POST step")?;
    results.push(post.create());
    post.record(Ok(scimera::v2::BulkSuccess::created("/1")));
    results.push(bulk.next_step().ok_or("PUT step")?.replace());
    Ok(results)
}

fn assert_unknown<T: Resource>(endpoint: &str, resource: &Value, expected: &str) -> TestResult {
    for (call, result) in read::<T>(&Scim::default(), endpoint, resource)?
        .into_iter()
        .enumerate()
    {
        let error = result.err().ok_or(format!("{expected}: call {call}"))?;
        assert!(
            matches!(
                &error,
                ScimError::Schema(SchemaError::Attribute(AttributeError::Unknown { path }))
                    if path == expected
            ),
            "{expected}: {error:?}"
        );
        let wire = serde_json::to_string(&error.to_error_response())?;
        assert!(wire.contains(r#""scimType":"invalidValue""#), "{wire}");
        for text in [format!("{error:?}"), error.to_string(), wire] {
            assert!(!text.contains(SECRET), "{text}");
        }
    }
    Ok(())
}

#[test]
fn unknown_sub_attributes_fail_alike_for_typed_and_generic_targets() -> TestResult {
    let users = [
        (
            user("name", json!({"givenName": "Ada", "middleInitial": SECRET})),
            format!("{CORE_USER_SCHEMA}.name.middleInitial"),
        ),
        (
            user("emails", json!([{"value": "a@b.c", "label": SECRET}])),
            format!("{CORE_USER_SCHEMA}.emails.label"),
        ),
        (
            user(ENTERPRISE_USER_SCHEMA, json!({"badge": SECRET})),
            format!("{ENTERPRISE_USER_SCHEMA}.badge"),
        ),
        (
            user(
                ENTERPRISE_USER_SCHEMA,
                json!({"manager": {"value": "1", "badge": SECRET}}),
            ),
            format!("{ENTERPRISE_USER_SCHEMA}.manager.badge"),
        ),
    ];
    for (resource, path) in &users {
        assert_unknown::<Value>("/Users", resource, path)?;
        assert_unknown::<User>("/Users", resource, path)?;
    }

    let group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Admins",
        "members": [{"value": "1", "label": SECRET}]
    });
    let path = format!("{CORE_GROUP_SCHEMA}.members.label");
    assert_unknown::<Value>("/Groups", &group, &path)?;
    assert_unknown::<Group>("/Groups", &group, &path)
}

#[test]
fn name_components_of_the_schema_survive_typed_and_generic_input() -> TestResult {
    let resource = user("name", json!({"givenName": "Ada", "middleName": "M"}));
    for result in read::<User>(&Scim::default(), "/Users", &resource)? {
        assert_eq!(result?.to_json_value()?, resource);
    }
    for result in read::<Value>(&Scim::default(), "/Users", &resource)? {
        assert_eq!(result?, resource);
    }
    Ok(())
}
