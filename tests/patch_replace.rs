//! PATCH replace, RFC 7644 section 3.5.2.3, and unassigned values, RFC 7643 section 2.5.

use scimera::v2::{
    error::{MutabilityError, PatchError, SchemaError},
    schema_free, AttributeType, Group, Mutability, Resource, ResourceType, ResourceTypeExtension,
    Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimType, User, CORE_GROUP_SCHEMA,
    CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const BADGE_SCHEMA: &str = "urn:example:params:scim:schemas:extension:badge:2.0:User";

fn patch_body(operations: &Value) -> String {
    json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string()
}

fn patched(scim: &Scim, resource: &Value, operations: &Value) -> Result<Value, ScimError> {
    let mut patched = resource.clone();
    let result = scim.patch(patch_body(operations))?.apply(&mut patched);
    if result.is_err() {
        assert_eq!(&patched, resource, "a failed PATCH must not change");
    }
    result.map(|()| patched)
}

fn patched_typed<T>(
    resource: &Value,
    operations: &Value,
) -> Result<Value, Box<dyn std::error::Error>>
where
    T: Resource + serde::de::DeserializeOwned + serde::Serialize,
{
    let mut typed: T = serde_json::from_value(resource.clone())?;
    Scim::default()
        .patch(patch_body(operations))?
        .apply(&mut typed)?;
    Ok(serde_json::to_value(typed)?)
}

fn patched_schema_free(resource: &Value, operations: &Value) -> Result<Value, ScimError> {
    let mut patched = resource.clone();
    schema_free::apply_patch(
        &Scim::default().patch(patch_body(operations))?,
        &mut patched,
    )?;
    Ok(patched)
}

fn assert_scim_type(result: Result<Value, ScimError>, expected: ScimType, case: &Value) {
    let scim_type = result.map_err(|error| error.scim_type());
    assert_eq!(scim_type, Err(Some(expected)), "{case}");
}

fn stored_user() -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "id": "usr_1",
        "userName": "bjensen",
        "nickName": "Babs",
        "name": {"formatted": "Barbara Jensen", "familyName": "Jensen", "givenName": "Barbara"},
        "emails": [
            {"type": "work", "value": "work@example.com", "display": "Work"},
            {"type": "home", "value": "home@example.com"}
        ],
        ENTERPRISE_USER_SCHEMA: {
            "costCenter": "4130",
            "department": "Tours",
            "manager": {"value": "26", "$ref": "../Users/26", "displayName": "John Smith"}
        }
    })
}

fn stored_group() -> Value {
    json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "id": "grp_1",
        "displayName": "Guides",
        "members": [
            {"value": "old-1", "type": "User", "display": "One"},
            {"value": "old-2", "type": "User", "display": "Two"}
        ]
    })
}

fn badge_attributes() -> Vec<SchemaAttribute> {
    vec![
        SchemaAttribute::builder("label", AttributeType::String).build(),
        SchemaAttribute::builder("serial", AttributeType::String)
            .mutability(Mutability::Immutable)
            .build(),
        SchemaAttribute::builder("issued", AttributeType::Complex)
            .sub_attribute(SchemaAttribute::builder("site", AttributeType::String).build())
            .sub_attribute(
                SchemaAttribute::builder("lot", AttributeType::String)
                    .mutability(Mutability::Immutable)
                    .build(),
            )
            .build(),
        SchemaAttribute::builder("doors", AttributeType::String)
            .multi_valued(true)
            .build(),
        SchemaAttribute::builder("zones", AttributeType::String)
            .multi_valued(true)
            .mutability(Mutability::Immutable)
            .build(),
    ]
}

fn badge_registry(
    extra: impl IntoIterator<Item = SchemaAttribute>,
) -> Result<SchemaRegistry, ScimError> {
    let mut registry = SchemaRegistry::scim_v2();
    let schema = badge_attributes()
        .into_iter()
        .chain(extra)
        .fold(Schema::builder(BADGE_SCHEMA), |schema, attribute| {
            schema.schema_attribute(attribute)
        })
        .build()?;
    registry.register_schema(schema)?;
    Ok(registry)
}

fn badge_user(badge: &Value) -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, BADGE_SCHEMA],
        "userName": "bjensen",
        BADGE_SCHEMA: badge
    })
}

#[test]
fn replace_keeps_what_the_value_does_not_name() -> TestResult {
    let user = stored_user();
    let mut expected = user.clone();
    expected["name"]["familyName"] = json!("New");
    let by_path = json!([{"op": "replace", "path": "name", "value": {"familyName": "New"}}]);
    let pathless = json!([{"op": "replace", "value": {"name": {"familyName": "New"}}}]);
    for operations in [by_path, pathless] {
        assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
        assert_eq!(patched_typed::<User>(&user, &operations)?, expected);
        assert_eq!(patched_schema_free(&user, &operations)?, expected);
    }

    let mut expected = user.clone();
    expected[ENTERPRISE_USER_SCHEMA]["manager"]["value"] = json!("27");
    let manager = format!("{ENTERPRISE_USER_SCHEMA}:manager");
    for operations in [
        json!([{"op": "replace", "path": manager, "value": {"value": "27"}}]),
        json!([{"op": "replace", "path": ENTERPRISE_USER_SCHEMA, "value": {"manager": {"value": "27"}}}]),
        json!([{"op": "replace", "value": {ENTERPRISE_USER_SCHEMA: {"manager": {"value": "27"}}}}]),
    ] {
        assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
        assert_eq!(patched_typed::<User>(&user, &operations)?, expected);
    }
    Ok(())
}

#[test]
fn filtered_replace_merges_every_matching_record() -> TestResult {
    let user = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen",
        "emails": [
            {"type": "work", "value": "a@example.com", "display": "A"},
            {"type": "home", "value": "b@example.com", "primary": true},
            {"type": "work", "value": "c@example.com"}
        ]
    });
    let mut expected = user.clone();
    expected["emails"][0]["display"] = json!("New");
    expected["emails"][2]["display"] = json!("New");
    let operations = json!([
        {"op": "replace", "path": "emails[type eq \"work\"]", "value": {"display": "New"}}
    ]);
    assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
    assert_eq!(patched_schema_free(&user, &operations)?, expected);

    let mut expected = user.clone();
    expected["emails"][0]["primary"] = json!(true);
    expected["emails"][1]["primary"] = json!(false);
    let operations = json!([
        {"op": "replace", "path": "emails[value eq \"a@example.com\"]", "value": {"primary": true}}
    ]);
    assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
    Ok(())
}

#[test]
fn replace_of_a_list_discards_every_stored_item() -> TestResult {
    let members = json!([
        {"value": "2819c223", "$ref": "https://example.com/v2/Users/2819c223", "display": "Babs Jensen"},
        {"value": "08e1d05d", "$ref": "https://example.com/v2/Users/08e1d05d", "display": "James Smith"}
    ]);
    let group = stored_group();
    let mut empty_group = group.clone();
    empty_group
        .as_object_mut()
        .ok_or("group must be an object")?
        .remove("members");
    let shorter = json!([group["members"][1]]);

    for stored in [&group, &empty_group] {
        for list in [&members, &group["members"], &shorter] {
            let mut expected = stored.clone();
            expected["members"] = list.clone();
            for operations in [
                json!([{"op": "replace", "path": "members", "value": list}]),
                json!([{"op": "replace", "value": {"members": list}}]),
            ] {
                assert_eq!(patched(&Scim::default(), stored, &operations)?, expected);
                assert_eq!(patched_typed::<Group>(stored, &operations)?, expected);
            }
        }
        for cleared in [json!([]), Value::Null] {
            let operations = json!([{"op": "replace", "path": "members", "value": cleared}]);
            assert_eq!(patched(&Scim::default(), stored, &operations)?, empty_group);
            assert_eq!(patched_typed::<Group>(stored, &operations)?, empty_group);
        }
    }
    Ok(())
}

#[test]
fn an_assigned_immutable_value_accepts_only_itself() -> TestResult {
    let group = stored_group();
    for op in ["add", "replace"] {
        for operation in [
            json!({"op": op, "path": "members[value eq \"old-1\"].value", "value": "old-1"}),
            json!({"op": op, "path": "members[value eq \"old-1\"]", "value": {"value": "old-1"}}),
        ] {
            assert_eq!(
                patched(&Scim::default(), &group, &json!([operation]))?,
                group
            );
        }
        for value in [json!("new"), Value::Null] {
            for operation in [
                json!({"op": op, "path": "members[value eq \"old-1\"].value", "value": value}),
                json!({"op": op, "path": "members[value eq \"old-1\"]", "value": {"value": value}}),
            ] {
                assert_scim_type(
                    patched(&Scim::default(), &group, &json!([operation])),
                    ScimType::Mutability,
                    &operation,
                );
            }
        }

        let mut expected = group.clone();
        expected["members"][0]["$ref"] = json!("../Users/old-1");
        let absent = json!([
            {"op": op, "path": "members[value eq \"old-1\"]", "value": {"$ref": "../Users/old-1"}}
        ]);
        assert_eq!(patched(&Scim::default(), &group, &absent)?, expected);
    }

    let scim = Scim::new(badge_registry([])?);
    let user = badge_user(&json!({"serial": "A1", "zones": ["north"]}));
    for op in ["add", "replace"] {
        for (name, same, different) in [
            ("serial", json!("A1"), json!("B2")),
            ("zones", json!(["north"]), json!(["south"])),
        ] {
            let path = format!("{BADGE_SCHEMA}:{name}");
            for same in [
                json!([{"op": op, "path": path, "value": same}]),
                json!([{"op": op, "value": {BADGE_SCHEMA: {name: same}}}]),
            ] {
                assert_eq!(patched(&scim, &user, &same)?, user);
            }
            for value in [different, Value::Null] {
                let operations = json!([{"op": op, "path": path, "value": value}]);
                assert_scim_type(
                    patched(&scim, &user, &operations),
                    ScimType::Mutability,
                    &operations,
                );
            }
        }
    }
    Ok(())
}

#[test]
fn replace_equals_add_when_the_target_is_unassigned() -> TestResult {
    let scim = Scim::new(badge_registry([])?);
    for (name, value) in [
        ("label", json!("Front")),
        ("serial", json!("A1")),
        ("issued", json!({"site": "HQ", "lot": "7"})),
        ("doors", json!("lobby")),
        ("zones", json!(["north"])),
    ] {
        for stored in [json!({}), json!({name: null}), json!({name: []})] {
            let user = badge_user(&stored);
            let path = format!("{BADGE_SCHEMA}:{name}");
            let add = patched(
                &scim,
                &user,
                &json!([{"op": "add", "path": path, "value": value}]),
            )?;
            let written = &add[BADGE_SCHEMA][name];
            assert!(*written == value || *written == json!([value]), "{written}");
            for replace in [
                json!([{"op": "replace", "path": path, "value": value}]),
                json!([{"op": "replace", "path": BADGE_SCHEMA, "value": {name: value}}]),
                json!([{"op": "replace", "value": {BADGE_SCHEMA: {name: value}}}]),
            ] {
                assert_eq!(patched(&scim, &user, &replace)?, add);
            }
        }
    }

    let user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    let email = json!({"value": "a@example.com", "type": "work"});
    let expected = json!({
        "schemas": [CORE_USER_SCHEMA],
        "userName": "bjensen",
        "emails": [email]
    });
    let operations = json!([{"op": "replace", "path": "emails", "value": email}]);
    assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
    assert_eq!(patched_typed::<User>(&user, &operations)?, expected);
    Ok(())
}

#[test]
fn null_unassigns_and_a_missing_value_fails() -> TestResult {
    let user = stored_user();
    for op in ["add", "replace"] {
        for name in ["nickName", "emails", "name"] {
            let mut expected = user.clone();
            expected
                .as_object_mut()
                .ok_or("user must be an object")?
                .remove(name);
            for operations in [
                json!([{"op": op, "path": name, "value": null}]),
                json!([{"op": op, "value": {name: null}}]),
            ] {
                assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
                assert_eq!(patched_typed::<User>(&user, &operations)?, expected);
                assert_eq!(patched_schema_free(&user, &operations)?, expected);
                assert_eq!(
                    patched(&Scim::default(), &expected, &operations)?,
                    expected,
                    "null on an absent attribute"
                );
            }
        }

        let mut expected = user.clone();
        expected["name"]
            .as_object_mut()
            .ok_or("name must be an object")?
            .remove("givenName");
        for operations in [
            json!([{"op": op, "path": "name.givenName", "value": null}]),
            json!([{"op": op, "path": "name", "value": {"givenName": null}}]),
        ] {
            assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
            assert_eq!(patched_schema_free(&user, &operations)?, expected);
        }

        let missing = json!([{"op": op, "path": "nickName"}]);
        assert_scim_type(
            patched(&Scim::default(), &user, &missing),
            ScimType::InvalidValue,
            &missing,
        );
        let pathless_null = json!([{"op": op, "value": null}]);
        assert_scim_type(
            patched(&Scim::default(), &user, &pathless_null),
            ScimType::InvalidValue,
            &pathless_null,
        );
    }

    let bare = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    for path in [
        "name.givenName".to_owned(),
        format!("{ENTERPRISE_USER_SCHEMA}:department"),
        format!("{ENTERPRISE_USER_SCHEMA}:manager.value"),
        ENTERPRISE_USER_SCHEMA.to_owned(),
    ] {
        let operations = json!([{"op": "replace", "path": path, "value": null}]);
        assert_eq!(patched(&Scim::default(), &bare, &operations)?, bare);
    }
    Ok(())
}

#[test]
fn filtered_null_removes_the_matching_records() -> TestResult {
    let user = stored_user();
    let mut expected = user.clone();
    expected["emails"] = json!([user["emails"][1]]);
    let operations = json!([{"op": "replace", "path": "emails[type eq \"work\"]", "value": null}]);
    assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
    Ok(())
}

#[test]
fn add_of_an_empty_list_keeps_the_stored_items() -> TestResult {
    let group = stored_group();
    let operations = json!([{"op": "add", "path": "members", "value": []}]);
    assert_eq!(patched(&Scim::default(), &group, &operations)?, group);
    Ok(())
}

#[test]
fn a_required_attribute_cannot_be_unassigned() -> TestResult {
    let scim = Scim::new(badge_registry([
        SchemaAttribute::builder("codes", AttributeType::String)
            .multi_valued(true)
            .required(true)
            .build(),
        SchemaAttribute::builder("holder", AttributeType::Complex)
            .sub_attribute(
                SchemaAttribute::builder("value", AttributeType::String)
                    .required(true)
                    .build(),
            )
            .build(),
    ])?);
    let user = badge_user(&json!({"codes": ["1"], "holder": {"value": "h"}}));
    for operation in [
        json!({"op": "add", "path": "userName", "value": null}),
        json!({"op": "replace", "path": "userName", "value": null}),
        json!({"op": "replace", "value": {"userName": null}}),
        json!({"op": "replace", "path": format!("{BADGE_SCHEMA}:codes"), "value": []}),
        json!({"op": "replace", "path": format!("{BADGE_SCHEMA}:codes"), "value": null}),
        json!({"op": "replace", "path": format!("{BADGE_SCHEMA}:holder.value"), "value": null}),
        json!({"op": "replace", "path": format!("{BADGE_SCHEMA}:holder"), "value": {"value": null}}),
    ] {
        let operations = json!([{"op": "replace", "path": "nickName", "value": "Babs"}, operation]);
        let error = patched(&scim, &user, &operations)
            .err()
            .ok_or_else(|| format!("{operation} must fail"))?;
        assert_eq!(error.scim_type(), Some(ScimType::Mutability), "{operation}");
        let ScimError::Patch(PatchError::Mutability { context, source }) = &error else {
            return Err(format!("{operation}: {error:?}").into());
        };
        assert_eq!(context.index, 1);
        assert!(matches!(
            **source,
            ScimError::Schema(SchemaError::Mutability(MutabilityError::Required { .. }))
        ));
    }

    let incomplete = json!({"schemas": [CORE_USER_SCHEMA], "nickName": "Babs"});
    let operations = json!([{"op": "replace", "path": "nickName", "value": null}]);
    assert_eq!(
        patched(&Scim::default(), &incomplete, &operations)?,
        json!({"schemas": [CORE_USER_SCHEMA]})
    );
    Ok(())
}

#[test]
fn null_clears_an_extension_unless_it_is_protected() -> TestResult {
    let scim = Scim::new(badge_registry([])?);
    let user = badge_user(&json!({"label": "Front", "issued": {"site": "HQ"}}));
    let cleared = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    let by_path = json!([{"op": "replace", "path": BADGE_SCHEMA, "value": null}]);
    let pathless = json!([{"op": "replace", "value": {BADGE_SCHEMA: null}}]);
    for operations in [&by_path, &pathless] {
        assert_eq!(patched(&scim, &user, operations)?, cleared);
        let mut declared_only = cleared.clone();
        declared_only["schemas"] = user["schemas"].clone();
        assert_eq!(patched(&scim, &declared_only, operations)?, cleared);
        for protected in [json!({"serial": "A1"}), json!({"issued": {"lot": "7"}})] {
            assert_scim_type(
                patched(&scim, &badge_user(&protected), operations),
                ScimType::Mutability,
                &protected,
            );
        }
    }

    let mut registry = badge_registry([])?;
    let mut user_type = ResourceType::user();
    user_type.schema_extensions.push(ResourceTypeExtension {
        schema: BADGE_SCHEMA.to_owned(),
        required: true,
    });
    registry.register_resource_type(user_type)?;
    assert_scim_type(
        patched(&Scim::new(registry), &user, &by_path),
        ScimType::Mutability,
        &by_path,
    );
    Ok(())
}

#[test]
fn a_path_qualified_with_another_resource_schema_is_rejected() {
    let group = stored_group();
    let name = format!("{CORE_USER_SCHEMA}:displayName");
    for value in [json!("New"), Value::Null] {
        for operation in [
            json!({"op": "replace", "path": name, "value": value}),
            json!({"op": "replace", "value": {CORE_USER_SCHEMA: {"displayName": value}}}),
        ] {
            assert_scim_type(
                patched(&Scim::default(), &group, &json!([operation])),
                ScimType::InvalidPath,
                &operation,
            );
        }
    }
}

#[test]
fn null_unassigns_a_member_of_a_complex_attribute_without_declared_members() -> TestResult {
    let scim = Scim::new(badge_registry([SchemaAttribute::builder(
        "details",
        AttributeType::Complex,
    )
    .build()])?);
    let user = badge_user(&json!({"details": {"status": "active", "label": "A"}}));
    let operations = json!([
        {"op": "replace", "path": format!("{BADGE_SCHEMA}:details"), "value": {"status": null}}
    ]);
    assert_eq!(
        patched(&scim, &user, &operations)?,
        badge_user(&json!({"details": {"label": "A"}}))
    );
    Ok(())
}

#[test]
fn a_value_without_a_definition_may_change_its_json_type() -> TestResult {
    let scim = Scim::new(badge_registry([SchemaAttribute::builder(
        "details",
        AttributeType::Complex,
    )
    .build()])?);
    let path = format!("{BADGE_SCHEMA}:details");
    for (op, stored, value) in [
        ("add", json!("active"), json!(["pending"])),
        ("replace", json!("active"), json!(["pending"])),
        ("replace", json!(["active"]), json!("pending")),
        ("replace", json!(["active"]), json!({"code": 1})),
        ("add", json!("active"), json!({})),
        ("replace", json!(["active"]), json!({})),
        ("add", Value::Null, json!({})),
        ("replace", Value::Null, json!({})),
    ] {
        let operations = json!([{"op": op, "path": path, "value": {"status": value}}]);
        assert_eq!(
            patched(
                &scim,
                &badge_user(&json!({"details": {"status": stored}})),
                &operations
            )?,
            badge_user(&json!({"details": {"status": value}}))
        );
        let operations = json!([{"op": op, "path": "status", "value": value}]);
        assert_eq!(
            patched_schema_free(&json!({"status": stored}), &operations)?,
            json!({"status": value})
        );
    }
    Ok(())
}

#[test]
fn a_single_complex_attribute_accepts_only_an_object() -> TestResult {
    let user = stored_user();
    let manager = format!("{ENTERPRISE_USER_SCHEMA}:manager");
    for value in [json!([]), json!("27"), json!([{"value": "27"}])] {
        let operations = json!([
            {"op": "replace", "path": manager, "value": value},
            {"op": "replace", "path": manager, "value": {"value": "27"}}
        ]);
        assert_scim_type(
            patched(&Scim::default(), &user, &operations),
            ScimType::InvalidValue,
            &operations,
        );
    }
    let operations = json!([{"op": "replace", "path": "nickName", "value": []}]);
    assert_scim_type(
        patched(&Scim::default(), &user, &operations),
        ScimType::InvalidValue,
        &operations,
    );
    Ok(())
}

#[test]
fn repeating_an_immutable_object_still_rejects_read_only_members() -> TestResult {
    let origin = |name: &str, multi_valued| {
        SchemaAttribute::builder(name, AttributeType::Complex)
            .multi_valued(multi_valued)
            .mutability(Mutability::Immutable)
            .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
            .sub_attribute(
                SchemaAttribute::builder("display", AttributeType::String)
                    .mutability(Mutability::ReadOnly)
                    .build(),
            )
            .build()
    };
    let scim = Scim::new(badge_registry([
        origin("origin", false),
        origin("origins", true),
    ])?);
    let named = json!({"value": "1", "display": "One"});
    let unnamed = json!({"value": "1"});
    for (name, named, unnamed) in [
        ("origin", named.clone(), unnamed.clone()),
        ("origins", json!([named]), json!([unnamed])),
    ] {
        let path = format!("{BADGE_SCHEMA}:{name}");
        let operations = json!([{"op": "replace", "path": path, "value": named}]);
        assert_scim_type(
            patched(&scim, &badge_user(&json!({name: named})), &operations),
            ScimType::Mutability,
            &operations,
        );
        let user = badge_user(&json!({name: unnamed}));
        let operations = json!([{"op": "replace", "path": path, "value": unnamed}]);
        assert_eq!(patched(&scim, &user, &operations)?, user);
    }
    Ok(())
}

#[test]
fn an_immutable_object_with_a_stored_null_accepts_its_own_state() -> TestResult {
    let origin = |name: &str, multi_valued| {
        SchemaAttribute::builder(name, AttributeType::Complex)
            .multi_valued(multi_valued)
            .mutability(Mutability::Immutable)
            .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
            .sub_attribute(SchemaAttribute::builder("display", AttributeType::String).build())
            .build()
    };
    let scim = Scim::new(badge_registry([
        origin("origin", false),
        origin("origins", true),
    ])?);
    let stored = json!({"value": null, "display": "One"});
    let user = badge_user(&json!({"origin": stored, "origins": [stored]}));
    let operations = |origin: Value, origins: Value| {
        json!([
            {"op": "replace", "path": format!("{BADGE_SCHEMA}:origin"), "value": origin},
            {"op": "replace", "path": format!("{BADGE_SCHEMA}:origins"), "value": origins}
        ])
    };

    let same = json!({"display": "One"});
    assert_eq!(
        patched(
            &scim,
            &user,
            &operations(json!({"value": null}), json!([same]))
        )?[BADGE_SCHEMA],
        json!({"origin": same, "origins": [same]})
    );
    for (name, value) in [
        ("origin", json!({"value": "1"})),
        ("origins", json!([{"value": "1", "display": "One"}])),
    ] {
        let path = format!("{BADGE_SCHEMA}:{name}");
        let operations = json!([{"op": "replace", "path": path, "value": value}]);
        assert_scim_type(
            patched(&scim, &user, &operations),
            ScimType::Mutability,
            &operations,
        );
    }
    Ok(())
}

#[test]
fn repeating_an_immutable_object_follows_the_rules_of_its_members() -> TestResult {
    let scim = Scim::new(badge_registry([SchemaAttribute::builder(
        "origin",
        AttributeType::Complex,
    )
    .mutability(Mutability::Immutable)
    .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
    .sub_attribute(SchemaAttribute::builder("display", AttributeType::String).build())
    .sub_attribute(
        SchemaAttribute::builder("labels", AttributeType::String)
            .multi_valued(true)
            .required(true)
            .build(),
    )
    .build()])?);
    let repeat = |origin: &Value| {
        patched(
            &scim,
            &badge_user(&json!({"origin": origin})),
            &json!([{"op": "replace", "path": format!("{BADGE_SCHEMA}:origin"), "value": origin}]),
        )
    };

    assert_eq!(
        repeat(&json!({"value": null, "display": "One", "labels": ["a"]}))?,
        badge_user(&json!({"origin": {"display": "One", "labels": ["a"]}}))
    );
    let empty_required = json!({"display": "One", "labels": []});
    assert_scim_type(
        repeat(&empty_required),
        ScimType::Mutability,
        &empty_required,
    );
    Ok(())
}

#[test]
fn repeating_a_record_keeps_its_nested_lists() -> TestResult {
    let entries = |name: &str, mutability| {
        SchemaAttribute::builder(name, AttributeType::Complex)
            .multi_valued(true)
            .mutability(mutability)
            .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
            .sub_attribute(
                SchemaAttribute::builder("labels", AttributeType::String)
                    .multi_valued(true)
                    .required(true)
                    .build(),
            )
            .build()
    };
    let scim = Scim::new(badge_registry([
        entries("entries", Mutability::ReadWrite),
        entries("fixedEntries", Mutability::Immutable),
    ])?);
    let records = json!([{"value": "x", "labels": ["Blue", "blue"]}]);
    for name in ["entries", "fixedEntries"] {
        let stored = badge_user(&json!({name: records}));
        for op in ["add", "replace"] {
            let operations =
                json!([{"op": op, "path": format!("{BADGE_SCHEMA}:{name}"), "value": records}]);
            for user in [&stored, &badge_user(&json!({}))] {
                assert_eq!(patched(&scim, user, &operations)?, stored, "{operations}");
            }
        }
    }
    Ok(())
}

#[test]
fn a_stored_empty_list_without_a_definition_stays_a_list() -> TestResult {
    let scim = Scim::new(badge_registry([SchemaAttribute::builder(
        "open",
        AttributeType::Complex,
    )
    .build()])?);
    for op in ["add", "replace"] {
        let operations = json!([
            {"op": op, "path": format!("{BADGE_SCHEMA}:open"), "value": {"tags": "blue"}}
        ]);
        assert_eq!(
            patched(
                &scim,
                &badge_user(&json!({"open": {"tags": []}})),
                &operations
            )?,
            badge_user(&json!({"open": {"tags": ["blue"]}})),
            "{op}"
        );
        assert_eq!(
            patched_schema_free(
                &json!({"tags": []}),
                &json!([{"op": op, "path": "tags", "value": "blue"}])
            )?,
            json!({"tags": ["blue"]}),
            "{op}"
        );
    }
    Ok(())
}

#[test]
fn a_member_display_is_set_once() -> TestResult {
    let mut group = stored_group();
    group["members"] = json!([{"value": "old-1", "type": "User"}]);
    let mut named = group.clone();
    named["members"][0]["display"] = json!("One");
    let writes = |display: &str| {
        ["add", "replace"].map(|op| {
            [
                json!([{"op": op, "path": "members[value eq \"old-1\"]", "value": {"display": display}}]),
                json!([{"op": op, "path": "members[value eq \"old-1\"].display", "value": display}]),
            ]
        })
    };
    for operations in writes("One").as_flattened() {
        assert_eq!(patched(&Scim::default(), &group, operations)?, named);
        assert_eq!(patched(&Scim::default(), &named, operations)?, named);
    }
    for operations in writes("Two").as_flattened() {
        assert_scim_type(
            patched(&Scim::default(), &named, operations),
            ScimType::Mutability,
            operations,
        );
    }

    let mut cleared = named.clone();
    cleared
        .as_object_mut()
        .ok_or("group must be an object")?
        .remove("members");
    for value in [json!(null), json!([])] {
        for operations in [
            json!([{"op": "replace", "path": "members", "value": value}]),
            json!([{"op": "replace", "value": {"members": value}}]),
        ] {
            assert_eq!(patched(&Scim::default(), &named, &operations)?, cleared);
        }
    }
    Ok(())
}

#[test]
fn clearing_one_extension_does_not_hide_another_without_data() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        badge_registry([])?
            .get(BADGE_SCHEMA)
            .ok_or("badge must be registered")?
            .clone(),
    )?;
    let operations = json!([
        {"op": "replace", "path": BADGE_SCHEMA, "value": null},
        {"op": "add", "path": "schemas", "value": ENTERPRISE_USER_SCHEMA}
    ]);
    assert_scim_type(
        patched(
            &Scim::new(registry),
            &badge_user(&json!({"label": "Front"})),
            &operations,
        ),
        ScimType::InvalidValue,
        &operations,
    );
    Ok(())
}

#[test]
fn an_extension_cleared_in_the_request_needs_data_to_return() -> TestResult {
    let clear = json!({"op": "replace", "path": BADGE_SCHEMA, "value": null});
    let declare = json!({"op": "add", "path": "schemas", "value": BADGE_SCHEMA});
    let write = json!({"op": "add", "path": format!("{BADGE_SCHEMA}:label"), "value": "Back"});
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        badge_registry([])?
            .get(BADGE_SCHEMA)
            .ok_or("badge must be registered")?
            .clone(),
    )?;
    let scim = Scim::new(registry);
    let user = badge_user(&json!({"label": "Front"}));

    let without_data = json!([clear, declare]);
    assert_scim_type(
        patched(&scim, &user, &without_data),
        ScimType::InvalidValue,
        &without_data,
    );
    assert_eq!(
        patched(&scim, &user, &json!([clear, declare, write]))?,
        badge_user(&json!({"label": "Back"}))
    );
    Ok(())
}

#[test]
fn a_group_rejects_a_user_extension_in_every_form() {
    let group = stored_group();
    let department = format!("{ENTERPRISE_USER_SCHEMA}:department");
    for op in ["add", "replace"] {
        for operation in [
            json!({"op": op, "path": ENTERPRISE_USER_SCHEMA, "value": {"department": "Sales"}}),
            json!({"op": op, "path": ENTERPRISE_USER_SCHEMA, "value": {}}),
            json!({"op": op, "path": ENTERPRISE_USER_SCHEMA, "value": null}),
            json!({"op": op, "path": department, "value": "Sales"}),
            json!({"op": op, "value": {ENTERPRISE_USER_SCHEMA: {"department": "Sales"}}}),
            json!({"op": op, "value": {department.as_str(): "Sales"}}),
        ] {
            assert_scim_type(
                patched(&Scim::default(), &group, &json!([operation])),
                ScimType::InvalidPath,
                &operation,
            );
        }
    }
}

#[test]
fn an_empty_extension_object_is_stored_and_keeps_stored_data() -> TestResult {
    let user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    let mut expected = user.clone();
    expected["schemas"] = json!([CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA]);
    expected[ENTERPRISE_USER_SCHEMA] = json!({});
    for op in ["add", "replace"] {
        for operation in [
            json!({"op": op, "value": {ENTERPRISE_USER_SCHEMA: {}}}),
            json!({"op": op, "path": ENTERPRISE_USER_SCHEMA, "value": {}}),
        ] {
            let operations = json!([operation]);
            assert_eq!(
                patched(&Scim::default(), &user, &operations)?,
                expected,
                "{operation}"
            );
            assert_eq!(
                patched(&Scim::default(), &stored_user(), &operations)?,
                stored_user(),
                "{operation}"
            );
        }
    }
    Ok(())
}

#[test]
fn null_cannot_unassign_schemas() {
    for op in ["add", "replace"] {
        for operation in [
            json!({"op": op, "path": "schemas", "value": null}),
            json!({"op": op, "value": {"schemas": null}}),
        ] {
            assert_scim_type(
                patched(&Scim::default(), &stored_user(), &json!([operation])),
                ScimType::Mutability,
                &operation,
            );
        }
    }
}

#[test]
fn replacing_a_list_rejects_two_primary_values() {
    let operations = json!([{"op": "replace", "path": "emails", "value": [
        {"value": "a@example.com", "primary": true},
        {"value": "b@example.com", "primary": true}
    ]}]);
    let absent = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    for user in [stored_user(), absent] {
        assert_scim_type(
            patched(&Scim::default(), &user, &operations),
            ScimType::InvalidValue,
            &user,
        );
        assert_scim_type(
            patched_schema_free(&user, &operations),
            ScimType::InvalidValue,
            &user,
        );
    }
}

#[test]
fn replacing_an_absent_list_skips_repeated_values_like_add() -> TestResult {
    let user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "bjensen"});
    let email = json!({"value": "a@example.com", "type": "work"});
    for op in ["add", "replace"] {
        let operations = json!([{"op": op, "path": "emails", "value": [email, email]}]);
        assert_eq!(
            patched(&Scim::default(), &user, &operations)?["emails"],
            json!([email]),
            "{op}"
        );
    }
    Ok(())
}

#[test]
fn read_only_values_are_rejected_and_kept() {
    let user = stored_user();
    let manager = format!("{ENTERPRISE_USER_SCHEMA}:manager");
    for operation in [
        json!({"op": "replace", "value": {"id": "usr_1"}}),
        json!({"op": "replace", "path": manager, "value": {"displayName": "John Smith"}}),
        json!({"op": "replace", "path": manager, "value": {"displayName": null}}),
        json!({"op": "replace", "path": manager, "value": null}),
        json!({"op": "replace", "path": ENTERPRISE_USER_SCHEMA, "value": null}),
    ] {
        assert_scim_type(
            patched(&Scim::default(), &user, &json!([operation])),
            ScimType::Mutability,
            &operation,
        );
    }
}
