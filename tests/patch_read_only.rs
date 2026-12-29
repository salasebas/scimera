//! `readOnly` values in PATCH add and replace, RFC 7644 section 3.5.2.

use crate::patch_support::{badge_user, patch_body, patched, patched_schema_free, BADGE_SCHEMA};
use scimera::v2::{
    AttributeType, Group, Mutability, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError,
    ScimType, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const WRITES: [&str; 2] = ["add", "replace"];

fn assert_mutability(result: Result<Value, ScimError>, case: &Value) {
    let scim_type = result.map_err(|error| error.scim_type());
    assert_eq!(scim_type, Err(Some(ScimType::Mutability)), "{case}");
}

fn stored_user() -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
        "id": "usr_1",
        "userName": "bjensen",
        "nickName": "Babs",
        "groups": [
            {"value": "grp_1", "display": "Tours", "type": "direct"},
            {"value": "grp_2", "display": "Staff", "type": "indirect"}
        ],
        "meta": {
            "resourceType": "User",
            "created": "2026-01-01T00:00:00Z",
            "version": "W/\"1\""
        },
        ENTERPRISE_USER_SCHEMA: {
            "manager": {"value": "26", "$ref": "../Users/26", "displayName": "John Smith"}
        }
    })
}

fn write_forms(op: &str, name: &str, value: &Value) -> [Value; 2] {
    [
        json!({"op": op, "path": name, "value": value}),
        json!({"op": op, "value": {name: value}}),
    ]
}

fn badge_scim(attribute: SchemaAttribute) -> Result<Scim, ScimError> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(BADGE_SCHEMA)
            .schema_attribute(attribute)
            .build()?,
    )?;
    Ok(Scim::new(registry))
}

#[test]
fn a_group_rename_may_repeat_the_stored_id() -> TestResult {
    let group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "id": "abf4",
        "displayName": "Old"
    });
    let mut renamed = group.clone();
    renamed["displayName"] = json!("New");
    for op in WRITES {
        let rename = json!([{"op": op, "value": {"id": "abf4", "displayName": "New"}}]);
        assert_eq!(patched(&Scim::default(), &group, &rename)?, renamed);
        assert_eq!(patched_schema_free(&group, &rename)?, renamed);
        let mut typed: Group = serde_json::from_value(group.clone())?;
        Scim::default()
            .patch(patch_body(&rename))?
            .apply(&mut typed)?;
        assert_eq!(serde_json::to_value(typed)?, renamed);
    }
    Ok(())
}

#[test]
fn an_id_that_differs_rolls_back_the_rename() -> TestResult {
    let group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "id": "abf4",
        "displayName": "Old"
    });
    let mut without_id = group.clone();
    without_id
        .as_object_mut()
        .ok_or("group must be an object")?
        .remove("id");
    for op in WRITES {
        for (stored, id) in [
            (&group, json!("ABF4")),
            (&group, json!("other")),
            (&group, json!([])),
            (&group, Value::Null),
            (&without_id, json!("abf4")),
            (&without_id, json!([])),
        ] {
            let rename = json!([
                {"op": op, "value": {"displayName": "New"}},
                {"op": op, "value": {"id": id}}
            ]);
            assert_mutability(patched(&Scim::default(), stored, &rename), &rename);
            assert_mutability(patched_schema_free(stored, &rename), &rename);

            let mut typed: Group = serde_json::from_value(stored.clone())?;
            let error = Scim::default()
                .patch(patch_body(&rename))?
                .apply(&mut typed)
                .err()
                .ok_or("expected a mutability error")?;
            assert_eq!(error.scim_type(), Some(ScimType::Mutability), "{rename}");
            assert_eq!(&serde_json::to_value(typed)?, stored);
        }
    }
    Ok(())
}

#[test]
fn a_repeated_read_only_attribute_changes_nothing() -> TestResult {
    let user = stored_user();
    for op in WRITES {
        for (name, value) in [
            ("id", json!("usr_1")),
            ("meta", user["meta"].clone()),
            ("meta", json!({"version": "W/\"1\""})),
            ("meta.version", json!("W/\"1\"")),
            ("groups", user["groups"].clone()),
        ] {
            for operation in write_forms(op, name, &value) {
                let operations = json!([operation]);
                assert_eq!(patched(&Scim::default(), &user, &operations)?, user);
                assert_eq!(patched_schema_free(&user, &operations)?, user);
            }
        }
        for (name, value) in [
            (format!("{CORE_USER_SCHEMA}:id"), "usr_1"),
            ("groups[value eq \"grp_1\"].display".to_owned(), "Tours"),
        ] {
            let operations = json!([{"op": op, "path": name, "value": value}]);
            assert_eq!(patched(&Scim::default(), &user, &operations)?, user);
            assert_eq!(patched_schema_free(&user, &operations)?, user);
        }
    }
    Ok(())
}

#[test]
fn a_changed_read_only_attribute_is_rejected() {
    let user = stored_user();
    for op in WRITES {
        for (name, value) in [
            ("meta", json!({"version": "W/\"2\""})),
            (
                "meta",
                json!({"location": "https://example.com/v2/Users/usr_1"}),
            ),
            ("meta", json!({"version": null})),
            ("meta", Value::Null),
            ("meta.version", json!("W/\"2\"")),
            ("groups", json!([{"value": "grp_3"}])),
            ("groups", json!([{"value": "grp_1", "display": "Other"}])),
            (
                "groups",
                json!([user["groups"][0], {"value": "grp_2", "display": "Staff", "type": "indirect", "$ref": []}]),
            ),
            ("groups", Value::Null),
        ] {
            for operation in write_forms(op, name, &value) {
                let operations = json!([operation]);
                assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
                assert_mutability(patched_schema_free(&user, &operations), &operations);
            }
        }
        let operations = json!([
            {"op": op, "path": "groups[value eq \"grp_1\"].display", "value": "Other"}
        ]);
        assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
        assert_mutability(patched_schema_free(&user, &operations), &operations);
    }
}

#[test]
fn a_null_does_not_hide_a_stored_read_only_value() {
    let user = stored_user();
    for op in WRITES {
        for path in [
            "groups[value eq \"grp_9\"].display",
            "groups.display",
            "ID",
            "meta.VERSION",
            "manager.displayName",
        ] {
            let operations = json!([{"op": op, "path": path, "value": null}]);
            assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
            if path != "manager.displayName" {
                assert_mutability(patched_schema_free(&user, &operations), &operations);
            }
        }
        for operation in write_forms(op, "manager", &json!({"displayName": null})) {
            let operations = json!([operation]);
            assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
        }
        let operations = json!([{"op": op, "value": {"meta": {"VERSION": null}}}]);
        assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
        assert_mutability(patched_schema_free(&user, &operations), &operations);
    }
}

#[test]
fn an_empty_value_repeats_an_absent_read_only_value() -> TestResult {
    let mut user = stored_user();
    user.as_object_mut()
        .ok_or("user must be an object")?
        .remove("groups");
    user[ENTERPRISE_USER_SCHEMA]["manager"] = json!({"value": "26"});
    let mut expected = user.clone();
    expected[ENTERPRISE_USER_SCHEMA]["manager"]["value"] = json!("27");
    let manager = json!({"value": "27", "displayName": null});
    for op in WRITES {
        for groups in [Value::Null, json!([])] {
            let operations = json!([
                {"op": op, "value": {
                    "groups": groups,
                    ENTERPRISE_USER_SCHEMA: {"manager": manager}
                }}
            ]);
            assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
        }
    }
    Ok(())
}

#[test]
fn a_replace_cannot_reorder_or_shorten_a_read_only_list() -> TestResult {
    let user = stored_user();
    let groups = &user["groups"];
    for value in [
        json!([groups[1], groups[0]]),
        json!([groups[0]]),
        json!([groups[0], groups[0], groups[1]]),
        json!([]),
    ] {
        for operation in write_forms("replace", "groups", &value) {
            let operations = json!([operation]);
            assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
        }
        for operation in write_forms("add", "groups", &value) {
            let operations = json!([operation]);
            assert_eq!(patched(&Scim::default(), &user, &operations)?, user);
        }
    }
    Ok(())
}

#[test]
fn an_add_to_a_read_only_list_compares_every_member_of_an_item() -> TestResult {
    let scim = badge_scim(
        SchemaAttribute::builder("awards", AttributeType::Complex)
            .multi_valued(true)
            .mutability(Mutability::ReadOnly)
            .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
            .sub_attribute(SchemaAttribute::builder("display", AttributeType::String).build())
            .build(),
    )?;
    let user = badge_user(&json!({"awards": [{"value": "1", "display": "One"}]}));
    let add = |award: Value| json!([{"op": "add", "path": format!("{BADGE_SCHEMA}:awards"), "value": award}]);
    assert_eq!(
        patched(&scim, &user, &add(json!({"value": "1", "display": "One"})))?,
        user
    );
    for award in [
        json!({"value": "1", "display": "Two"}),
        json!({"value": "1"}),
    ] {
        let operations = add(award);
        assert_mutability(patched(&scim, &user, &operations), &operations);
    }
    Ok(())
}

#[test]
fn a_manager_may_repeat_its_stored_display_name() -> TestResult {
    let user = stored_user();
    let manager = format!("{ENTERPRISE_USER_SCHEMA}:manager");
    let mut expected = user.clone();
    expected[ENTERPRISE_USER_SCHEMA]["manager"]["$ref"] = json!("https://example.com/Users/26");
    for op in WRITES {
        let write = |display_name: Value| {
            let value = json!({
                "value": "26",
                "$ref": "https://example.com/Users/26",
                "displayName": display_name
            });
            [
                json!([{"op": op, "path": manager, "value": value}]),
                json!([{"op": op, "value": {ENTERPRISE_USER_SCHEMA: {"manager": value}}}]),
            ]
        };
        for operations in write(json!("John Smith")) {
            assert_eq!(patched(&Scim::default(), &user, &operations)?, expected);
        }
        for operations in write(json!("Jane Doe"))
            .into_iter()
            .chain(write(Value::Null))
        {
            assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
        }

        let path = format!("{manager}.displayName");
        let same = json!([{"op": op, "path": path, "value": "John Smith"}]);
        assert_eq!(patched(&Scim::default(), &user, &same)?, user);
        let other = json!([{"op": op, "path": path, "value": "Jane Doe"}]);
        assert_mutability(patched(&Scim::default(), &user, &other), &other);
    }
    Ok(())
}

#[test]
fn clearing_a_container_keeps_its_read_only_members() {
    let user = stored_user();
    for path in [
        format!("{ENTERPRISE_USER_SCHEMA}:manager"),
        ENTERPRISE_USER_SCHEMA.to_owned(),
    ] {
        for op in WRITES {
            let operations = json!([{"op": op, "path": path, "value": null}]);
            assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
        }
    }
}

#[test]
fn remove_of_a_read_only_attribute_is_rejected() {
    let user = stored_user();
    for path in [
        "id".to_owned(),
        "meta".to_owned(),
        "groups".to_owned(),
        format!("{ENTERPRISE_USER_SCHEMA}:manager.displayName"),
    ] {
        let operations = json!([{"op": "remove", "path": path}]);
        assert_mutability(patched(&Scim::default(), &user, &operations), &operations);
    }
}

#[test]
fn a_list_item_may_repeat_a_read_only_member_only_with_its_whole_record() -> TestResult {
    let user = badge_user(&json!({"doors": [
        {"value": "1", "display": "Lobby", "level": "low"},
        {"value": "2"}
    ]}));
    let lobby = user[BADGE_SCHEMA]["doors"][0].clone();
    let path = format!("{BADGE_SCHEMA}:doors");
    for mutability in [Mutability::ReadWrite, Mutability::Immutable] {
        let member = |name: &str, mutability| {
            SchemaAttribute::builder(name, AttributeType::String)
                .mutability(mutability)
                .build()
        };
        let scim = badge_scim(
            SchemaAttribute::builder("doors", AttributeType::Complex)
                .multi_valued(true)
                .mutability(mutability)
                .sub_attribute(member("value", Mutability::ReadWrite))
                .sub_attribute(member("level", Mutability::ReadWrite))
                .sub_attribute(member("display", Mutability::ReadOnly))
                .sub_attribute(
                    SchemaAttribute::builder("tags", AttributeType::String)
                        .multi_valued(true)
                        .build(),
                )
                .build(),
        )?;
        for op in WRITES {
            let operations = json!([
                {"op": op, "path": path, "value": user[BADGE_SCHEMA]["doors"]}
            ]);
            assert_eq!(patched(&scim, &user, &operations)?, user);
            for door in [
                json!({"value": "1", "display": "Other", "level": "low"}),
                json!({"value": "1", "display": "Lobby", "level": "high"}),
                json!({"value": "1", "display": null, "level": "low"}),
                json!({"value": "1", "display": [], "level": "low"}),
                json!({"value": "2", "display": []}),
                json!({"value": "3", "display": "Lobby"}),
                json!({"value": "3", "display": null}),
            ] {
                let operations = json!([{"op": op, "path": path, "value": [door]}]);
                assert_mutability(patched(&scim, &user, &operations), &operations);
            }
        }
        let mut without_tags = user[BADGE_SCHEMA]["doors"].clone();
        without_tags[0]["tags"] = json!([]);
        let operations = json!([{"op": "replace", "path": path, "value": without_tags}]);
        assert_eq!(patched(&scim, &user, &operations)?, user);
        let twice = json!([{"op": "replace", "path": path, "value": [lobby, lobby]}]);
        assert_mutability(patched(&scim, &user, &twice), &twice);
        let mut expected = user.clone();
        expected[BADGE_SCHEMA]["doors"][0]["level"] = json!("high");
        let edit = |display: &str| {
            json!([{
                "op": "replace",
                "path": format!("{path}[value eq \"1\"]"),
                "value": {"display": display, "level": "high"}
            }])
        };
        if mutability == Mutability::ReadWrite {
            assert_eq!(patched(&scim, &user, &edit("Lobby"))?, expected);
            assert_mutability(patched(&scim, &user, &edit("Other")), &edit("Other"));
            let operations = json!([
                {"op": "replace", "path": path, "value": [{"value": "2", "level": null}]}
            ]);
            let unassigned = badge_user(&json!({"doors": [{"value": "2", "level": null}]}));
            assert_eq!(
                patched(&scim, &unassigned, &operations)?,
                badge_user(&json!({"doors": [{"value": "2"}]}))
            );
            let operations = json!([
                {"op": "replace", "path": path, "value": [{"value": "3"}, lobby]}
            ]);
            assert_eq!(
                patched(&scim, &user, &operations)?,
                badge_user(&json!({"doors": [{"value": "3"}, lobby]}))
            );
        }
    }
    Ok(())
}
