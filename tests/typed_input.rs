use scimera::v2::{
    decode_unvalidated,
    error::{AttributeError, JsonError, SchemaError, SchemaSetError},
    AttributeType, BulkSuccess, Group, Mutability, Resource, ResourceType, Schema, SchemaAttribute,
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

fn read_every_way<T: Resource>(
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
    for (call, result) in read_every_way::<T>(&Scim::default(), endpoint, resource)?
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
    for result in read_every_way::<User>(&Scim::default(), "/Users", &resource)? {
        assert_eq!(result?.to_json_value()?, resource);
    }
    for result in read_every_way::<Value>(&Scim::default(), "/Users", &resource)? {
        assert_eq!(result?, resource);
    }
    Ok(())
}

fn scim_with_middle_initial(required: bool) -> Result<Scim, Box<dyn std::error::Error>> {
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
    Ok(Scim::new(registry))
}

#[test]
fn a_registered_attribute_without_a_typed_field_is_a_server_error() -> TestResult {
    let resource = user("name", json!({"middleInitial": SECRET}));
    for required in [false, true] {
        let scim = scim_with_middle_initial(required)?;
        for result in read_every_way::<Value>(&scim, "/Users", &resource)? {
            assert_eq!(result?, resource);
        }
        for result in read_every_way::<User>(&scim, "/Users", &resource)? {
            let error = result.err().ok_or("User has no middleInitial field")?;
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
    }
    Ok(())
}

#[test]
fn another_resource_type_is_a_client_error_for_a_typed_target() -> TestResult {
    const DEVICE: &str = "urn:example:params:scim:schemas:core:2.0:Device";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(DEVICE)
            .schema_attribute(
                SchemaAttribute::builder("schemas", AttributeType::String)
                    .multi_valued(true)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("name", AttributeType::Complex)
                    .sub_attribute(
                        SchemaAttribute::builder("assetTag", AttributeType::String).build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    registry.register_resource_type(ResourceType {
        schema: DEVICE.to_owned(),
        name: "Device".to_owned(),
        endpoint: "/Devices".to_owned(),
        ..ResourceType::user()
    })?;
    let scim = Scim::new(registry);

    let resource = json!({"schemas": [DEVICE], "name": {"assetTag": SECRET}});
    for result in read_every_way::<Value>(&scim, "/Devices", &resource)? {
        assert_eq!(result?, resource);
    }
    for result in read_every_way::<User>(&scim, "/Devices", &resource)? {
        let error = result.err().ok_or("a Device is not a User")?;
        assert!(
            matches!(
                &error,
                ScimError::Schema(SchemaError::SchemaSet(SchemaSetError::MissingRequired { expected }))
                    if expected == CORE_USER_SCHEMA
            ),
            "{error:?}"
        );
        assert_eq!(error.status().as_u16(), 400);
    }
    Ok(())
}

#[test]
fn a_null_attribute_without_a_typed_field_is_unassigned() -> TestResult {
    let scim = scim_with_middle_initial(false)?;
    let resource = user("name", json!({"givenName": "Ada", "middleInitial": null}));
    for result in read_every_way::<User>(&scim, "/Users", &resource)? {
        assert_eq!(
            result?.to_json_value()?,
            user("name", json!({"givenName": "Ada"}))
        );
    }
    Ok(())
}

#[test]
fn an_empty_read_only_list_is_unassigned() -> TestResult {
    let resource = user("groups", json!([]));
    for result in read_every_way::<Value>(&Scim::default(), "/Users", &resource)? {
        result?;
    }
    for result in read_every_way::<User>(&Scim::default(), "/Users", &resource)? {
        result?;
    }

    let resource = user("groups", json!([{"value": "1"}]));
    for result in read_every_way::<User>(&Scim::default(), "/Users", &resource)? {
        let error = result.err().ok_or("groups are read-only")?;
        assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    }
    Ok(())
}

fn writable_example(attributes: &[SchemaAttribute]) -> Value {
    let writable = attributes
        .iter()
        .filter(|attribute| attribute.mutability != Mutability::ReadOnly);
    writable
        .map(|attribute| {
            let value = match attribute.attribute_type {
                AttributeType::Complex => writable_example(&attribute.sub_attributes),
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
        Ok(writable_example(
            &scim.registry().get(schema).ok_or("schema")?.attributes,
        ))
    };
    let mut resource = writable(CORE_USER_SCHEMA)?;
    resource["schemas"] = json!([CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA]);
    resource[ENTERPRISE_USER_SCHEMA] = writable(ENTERPRISE_USER_SCHEMA)?;
    for result in read_every_way::<User>(&scim, "/Users", &resource)? {
        let user = result?;
        let mut document = user.to_json_value()?;
        document["password"] = json!(user.password);
        assert_eq!(document, resource);
    }

    let mut resource = writable(CORE_GROUP_SCHEMA)?;
    resource["schemas"] = json!([CORE_GROUP_SCHEMA]);
    for result in read_every_way::<Group>(&scim, "/Groups", &resource)? {
        assert_eq!(result?.to_json_value()?, resource);
    }
    Ok(())
}

#[test]
fn repeated_names_fail_before_one_copy_is_lost() -> TestResult {
    const TENANT: &str = "urn:example:params:scim:schemas:extension:tenant:2.0:User";

    fn assert_repeated<T: Resource>(scim: &Scim, body: &str) -> TestResult {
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

    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(TENANT)
            .attribute("code", AttributeType::String)
            .build()?,
    )?;
    let scim = Scim::new(registry);

    let user = |members: &str| {
        format!(r#"{{"schemas":["{CORE_USER_SCHEMA}","{TENANT}"],"userName":"ada",{members}}}"#)
    };
    let tenant = format!(r#""{TENANT}":{{"code":"a"}}"#);
    assert!(scim.create::<User>(user(&tenant)).is_ok());
    for repeated in [
        format!(r#"{tenant},"name":{{"givenName":"{SECRET}","givenName":"b"}}"#),
        format!(r#"{tenant},"name":{{"givenName":"{SECRET}","given\u004eame":"b"}}"#),
        format!(r#"{tenant},"emails":[{{"value":"{SECRET}","value":"b"}}]"#),
        format!(r#""{TENANT}":{{"unknown":"{SECRET}"}},{tenant}"#),
        format!(r#"{tenant},"urn:undeclared":{{"unknown":"{SECRET}"}},"urn:undeclared":{{}}"#),
    ] {
        let body = user(&repeated);
        assert_repeated::<Value>(&scim, &body)?;
        assert_repeated::<User>(&scim, &body)?;
    }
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
    for result in read_every_way::<Value>(&Scim::default(), "/Users", &resource)? {
        errors.push(result.err().ok_or("generic")?);
    }
    for result in read_every_way::<User>(&Scim::default(), "/Users", &resource)? {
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
