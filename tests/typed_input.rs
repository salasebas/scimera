use scimera::v2::{
    decode_unvalidated,
    error::{AttributeError, JsonError, SchemaError},
    AttributeType, BulkSuccess, Group, Mutability, Resource, Schema, SchemaAttribute,
    SchemaRegistry, Scim, ScimError, ScimType, User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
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
    post.record(Ok(BulkSuccess::created("/1")));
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

#[test]
fn typed_input_never_drops_an_attribute_that_a_custom_registry_declares() -> TestResult {
    for required in [false, true] {
        assert_middle_initial_is_not_dropped(required)?;
    }
    Ok(())
}

fn assert_middle_initial_is_not_dropped(required: bool) -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    let mut schema = registry.get(CORE_USER_SCHEMA).ok_or("User schema")?.clone();
    schema
        .attributes
        .iter_mut()
        .find(|attribute| attribute.name == "name")
        .ok_or("name attribute")?
        .sub_attributes
        .push(
            SchemaAttribute::builder("middleInitial", AttributeType::String)
                .required(required)
                .build(),
        );
    registry.register_schema(schema)?;
    let scim = Scim::new(registry);

    let resource = user("name", json!({"middleInitial": SECRET}));
    for result in read::<Value>(&scim, "/Users", &resource)? {
        assert_eq!(result?, resource);
    }
    for result in read::<User>(&scim, "/Users", &resource)? {
        let error = result.err().ok_or("User cannot hold middleInitial")?;
        assert!(
            matches!(
                &error,
                ScimError::Schema(SchemaError::RegistryFault { subject })
                    if subject == "User.name.middleInitial"
            ),
            "{error:?}"
        );
        assert_eq!(error.status().as_u16(), 500);
        assert!(!format!("{error:?} {error}").contains(SECRET));
    }

    if required {
        return Ok(());
    }
    let unassigned = user("name", json!({"givenName": "Ada", "middleInitial": null}));
    for result in read::<User>(&scim, "/Users", &unassigned)? {
        assert_eq!(
            result?.name.and_then(|name| name.given_name),
            Some("Ada".into())
        );
    }
    Ok(())
}

#[test]
fn an_empty_read_only_list_is_unassigned() -> TestResult {
    let resource = user("groups", json!([]));
    for result in read::<Value>(&Scim::default(), "/Users", &resource)? {
        result?;
    }
    for result in read::<User>(&Scim::default(), "/Users", &resource)? {
        result?;
    }

    let resource = user("groups", json!([{"value": "1"}]));
    for result in read::<User>(&Scim::default(), "/Users", &resource)? {
        let error = result.err().ok_or("groups are read-only")?;
        assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    }
    Ok(())
}

/// A writable example of every attribute that `attributes` declares.
fn example(attributes: &[SchemaAttribute]) -> Value {
    let writable = attributes
        .iter()
        .filter(|attribute| attribute.mutability != Mutability::ReadOnly);
    writable
        .map(|attribute| {
            let value = match attribute.attribute_type {
                AttributeType::Complex => example(&attribute.sub_attributes),
                AttributeType::Boolean => json!(true),
                AttributeType::Integer | AttributeType::Decimal => json!(1),
                AttributeType::DateTime => json!("2026-01-01T00:00:00Z"),
                AttributeType::Binary => json!("AAAA"),
                AttributeType::String | AttributeType::Reference => {
                    json!(attribute
                        .canonical_values
                        .first()
                        .map_or("a", String::as_str))
                }
            };
            let value = if attribute.multi_valued {
                json!([value])
            } else {
                value
            };
            (attribute.name.clone(), value)
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}

#[test]
fn typed_resources_hold_every_writable_attribute_of_the_standard_schemas() -> TestResult {
    let scim = Scim::default();
    let writable = |schema: &str| -> Result<Value, Box<dyn std::error::Error>> {
        Ok(example(
            &scim.registry().get(schema).ok_or("schema")?.attributes,
        ))
    };
    let mut resource = writable(CORE_USER_SCHEMA)?;
    resource["schemas"] = json!([CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA]);
    resource[ENTERPRISE_USER_SCHEMA] = writable(ENTERPRISE_USER_SCHEMA)?;
    for result in read::<User>(&scim, "/Users", &resource)? {
        result?;
    }

    let mut resource = writable(CORE_GROUP_SCHEMA)?;
    resource["schemas"] = json!([CORE_GROUP_SCHEMA]);
    for result in read::<Group>(&scim, "/Groups", &resource)? {
        assert_eq!(result?.to_json_value()?, resource);
    }
    Ok(())
}

#[test]
fn repeated_names_fail_before_one_copy_is_lost() -> TestResult {
    fn assert_repeated<T: Resource>(body: &str) -> TestResult {
        let scim = Scim::default();
        for result in [scim.create::<T>(body), scim.replace::<T>(body)] {
            let error = result.err().ok_or(format!("accepted {body}"))?;
            assert!(
                matches!(error, ScimError::Json(JsonError::Decode { .. })),
                "{error:?}"
            );
            assert_eq!(error.scim_type(), Some(ScimType::InvalidSyntax));
            assert!(!format!("{error:?} {error}").contains(SECRET));
        }
        Ok(())
    }

    let user = |members: &str| {
        format!(
            r#"{{"schemas":["{CORE_USER_SCHEMA}","{ENTERPRISE_USER_SCHEMA}"],"userName":"ada","{ENTERPRISE_USER_SCHEMA}":{{}},{members}}}"#
        )
    };
    for body in [
        user(&format!(
            r#""name":{{"givenName":"{SECRET}","givenName":"b"}}"#
        )),
        user(&format!(
            r#""name":{{"givenName":"{SECRET}","given\u004eame":"b"}}"#
        )),
        user(&format!(r#""emails":[{{"value":"{SECRET}","value":"b"}}]"#)),
        user(&format!(
            r#""urn:example:tenant":{{"unknown":"{SECRET}"}},"urn:example:tenant":{{}}"#
        )),
    ] {
        assert_repeated::<Value>(&body)?;
        assert_repeated::<User>(&body)?;
    }
    Ok(())
}

#[test]
fn a_repeated_extension_cannot_hide_an_unknown_attribute() -> TestResult {
    const TENANT: &str = "urn:example:params:scim:schemas:extension:tenant:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(TENANT)
            .attribute("code", AttributeType::String)
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let body = format!(
        r#"{{"schemas":["{CORE_USER_SCHEMA}","{TENANT}"],"userName":"ada","{TENANT}":{{"unknown":1}},"{TENANT}":{{"code":"a"}}}}"#
    );
    assert!(scim.create::<User>(&body).is_err());
    assert!(scim.create::<Value>(&body).is_err());
    Ok(())
}

#[test]
fn peer_decoding_still_accepts_unknown_sub_attributes() -> TestResult {
    let resource = user("name", json!({"givenName": "Ada", "middleInitial": "M"}));
    let peer: User = decode_unvalidated(resource.to_string())?;
    assert_eq!(
        peer.name.and_then(|name| name.given_name),
        Some("Ada".into())
    );
    Ok(())
}

#[test]
fn a_wrong_json_type_fails_alike_for_typed_and_generic_targets() -> TestResult {
    let resource = user("active", json!(SECRET));
    let mut errors = Vec::new();
    for result in read::<Value>(&Scim::default(), "/Users", &resource)? {
        errors.push(result.err().ok_or("generic")?);
    }
    for result in read::<User>(&Scim::default(), "/Users", &resource)? {
        errors.push(result.err().ok_or("typed")?);
    }
    for error in errors {
        assert!(
            matches!(
                &error,
                ScimError::Schema(SchemaError::Attribute(AttributeError::Type { path, .. }))
                    if *path == format!("{CORE_USER_SCHEMA}.active")
            ),
            "{error:?}"
        );
        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
        assert!(!format!("{error:?} {error}").contains(SECRET));
    }
    Ok(())
}
