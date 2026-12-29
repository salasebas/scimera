use scimera::v2::{
    error::PatchError, schema_free, AttributeType, Mutability, Schema, SchemaAttribute,
    SchemaRegistry, Scim, ScimError, ScimStatus, ScimType, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const LABELS: &str = "urn:example:params:scim:schemas:extension:labels:2.0:User";

#[derive(Clone, Copy, Debug)]
enum Mode {
    Registry,
    SchemaFree,
}

fn scim() -> Result<Scim, ScimError> {
    let list = |name, kind| SchemaAttribute::builder(name, kind).multi_valued(true);
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(LABELS)
            .schema_attribute(list("tags", AttributeType::String).build())
            .schema_attribute(
                list("codes", AttributeType::String)
                    .case_exact(true)
                    .required(true)
                    .build(),
            )
            .schema_attribute(list("levels", AttributeType::Integer).build())
            .schema_attribute(
                list("badges", AttributeType::String)
                    .mutability(Mutability::Immutable)
                    .build(),
            )
            .build()?,
    )?;
    Ok(Scim::new(registry))
}

fn apply(mode: Mode, target: &mut Value, operations: &Value) -> Result<(), ScimError> {
    let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string();
    let patch = scim()?.patch(body)?;
    match mode {
        Mode::Registry => patch.apply(target),
        Mode::SchemaFree => schema_free::apply_patch(&patch, target),
    }
}

fn operation(op: &str, path: &str) -> Value {
    match op {
        "remove" => json!({"op": op, "path": path}),
        _ => json!({"op": op, "path": path, "value": "new"}),
    }
}

fn rejects(mode: Mode, original: &Value, operation: &Value, expected: ScimType) -> TestResult {
    let mut target = original.clone();
    let error = apply(mode, &mut target, &json!([operation]))
        .err()
        .ok_or_else(|| format!("{mode:?} accepted {operation}"))?;
    assert_eq!(
        (error.status(), error.scim_type()),
        (ScimStatus::BAD_REQUEST, Some(expected)),
        "{mode:?} {operation}"
    );
    assert_eq!(&target, original, "{mode:?} {operation}");
    Ok(())
}

fn user() -> Value {
    json!({"schemas": [CORE_USER_SCHEMA], "userName": "ada", "nickName": "Ada",
        "name": {"familyName": "J"}, "emails": [{"value": "ada@example.com", "type": "work"}]})
}

fn labeled_user(labels: Value) -> Value {
    json!({"schemas": [CORE_USER_SCHEMA, LABELS], "userName": "ada", LABELS: labels})
}

#[test]
fn a_path_that_the_schema_does_not_allow_returns_invalid_path() -> TestResult {
    let without_emails = json!({"schemas": [CORE_USER_SCHEMA], "userName": "ada"});
    for op in ["add", "replace", "remove"] {
        for path in ["emails.value", "emails.type"] {
            let operation = operation(op, path);
            rejects(Mode::Registry, &user(), &operation, ScimType::InvalidPath)?;
            rejects(
                Mode::Registry,
                &without_emails,
                &operation,
                ScimType::InvalidPath,
            )?;
        }
        for path in [
            "nickName.foo",
            r#"nickName[value eq "Ada"]"#,
            r#"name[familyName eq "J"]"#,
            r#"name[familyName eq "J"].givenName"#,
        ] {
            rejects(
                Mode::Registry,
                &user(),
                &operation(op, path),
                ScimType::InvalidPath,
            )?;
        }
    }
    Ok(())
}

#[test]
fn a_path_that_schema_free_data_does_not_have_returns_no_target() -> TestResult {
    for op in ["add", "replace", "remove"] {
        for path in [
            "emails.value",
            "emails.type",
            "nickName.foo",
            r#"nickName[value eq "Ada"]"#,
            r#"name[familyName eq "J"]"#,
            r#"name[familyName eq "J"].givenName"#,
            r#"name.familyName[value eq "J"]"#,
            r#"emails.value[type eq "work"]"#,
        ] {
            rejects(
                Mode::SchemaFree,
                &user(),
                &operation(op, path),
                ScimType::NoTarget,
            )?;
        }
    }
    Ok(())
}

#[test]
fn a_protected_attribute_inside_a_list_returns_mutability() -> TestResult {
    let group = json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "Guides",
        "members": [{"value": "a"}]});
    for op in ["add", "replace", "remove"] {
        rejects(
            Mode::Registry,
            &group,
            &operation(op, "members.value"),
            ScimType::Mutability,
        )?;
    }
    Ok(())
}

#[test]
fn stored_data_that_contradicts_its_schema_stays_a_server_fault() -> TestResult {
    let mut scalar_list = user();
    scalar_list["emails"] = json!("ada@example.com");
    let mut scalar_object = user();
    scalar_object["name"] = json!("Ada");
    let scalar_labels = labeled_user(json!({"tags": "a", "codes": ["a"]}));
    let labels = format!(r#"{LABELS}:tags[value eq "a"]"#);
    for (original, op, path) in [
        (&scalar_list, "add", "emails"),
        (&scalar_list, "add", r#"emails[type eq "work"].value"#),
        (&scalar_list, "replace", r#"emails[type eq "work"].value"#),
        (&scalar_list, "remove", r#"emails[type eq "work"]"#),
        (&scalar_object, "add", "name.givenName"),
        (&scalar_object, "remove", "name.givenName"),
        (&scalar_labels, "replace", labels.as_str()),
        (&scalar_labels, "remove", labels.as_str()),
    ] {
        let mut target = original.clone();
        let error = apply(Mode::Registry, &mut target, &json!([operation(op, path)]))
            .err()
            .ok_or_else(|| format!("accepted {op} {path}"))?;
        assert_eq!(
            (error.status(), error.scim_type()),
            (ScimStatus::INTERNAL_SERVER_ERROR, None),
            "{op} {path}"
        );
        assert!(
            matches!(error, ScimError::Patch(PatchError::ExistingTarget { .. })),
            "{op} {path}"
        );
        assert_eq!(&target, original, "{op} {path}");
    }
    Ok(())
}

#[test]
fn a_schema_free_target_that_is_not_an_object_stays_a_server_fault() -> TestResult {
    for op in ["add", "remove"] {
        for path in ["nickName", "name.familyName", r#"emails[type eq "work"]"#] {
            let mut target = json!("not a resource");
            let error = apply(Mode::SchemaFree, &mut target, &json!([operation(op, path)]))
                .err()
                .ok_or_else(|| format!("accepted {op} {path}"))?;
            assert_eq!(
                error.status(),
                ScimStatus::INTERNAL_SERVER_ERROR,
                "{op} {path}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_filter_on_value_selects_items_of_a_simple_list() -> TestResult {
    let labels = json!({"tags": ["a", "B", "a"], "codes": ["x", "X"], "levels": [1, 2, 3]});
    for (operation, attribute, expected) in [
        (
            json!({"op": "remove", "path": r#"tags[value eq "a"]"#}),
            "tags",
            json!(["B"]),
        ),
        (
            json!({"op": "remove", "path": r#"tags[value eq "b"]"#}),
            "tags",
            json!(["a", "a"]),
        ),
        (
            json!({"op": "remove", "path": r#"tags[not (value eq "a")]"#}),
            "tags",
            json!(["a", "a"]),
        ),
        (
            json!({"op": "remove", "path": "levels[value ge 2]"}),
            "levels",
            json!([1]),
        ),
        (
            json!({"op": "remove", "path": r#"tags[value eq "missing"]"#}),
            "tags",
            json!(["a", "B", "a"]),
        ),
        (
            json!({"op": "replace", "path": r#"tags[value eq "a"]"#, "value": "c"}),
            "tags",
            json!(["c", "B", "c"]),
        ),
        (
            json!({"op": "add", "path": r#"tags[value eq "b"]"#, "value": "c"}),
            "tags",
            json!(["a", "c", "a"]),
        ),
        (
            json!({"op": "replace", "path": "levels[value eq 2]", "value": null}),
            "levels",
            json!([1, 3]),
        ),
    ] {
        let mut resource = labels.clone();
        apply(Mode::SchemaFree, &mut resource, &json!([operation]))?;
        assert_eq!(resource[attribute], expected, "{operation}");

        let mut resource = labeled_user(labels.clone());
        apply(
            Mode::Registry,
            &mut resource,
            &json!([qualified(&operation)]),
        )?;
        assert_eq!(resource[LABELS][attribute], expected, "{operation}");
    }
    Ok(())
}

fn qualified(operation: &Value) -> Value {
    let mut operation = operation.clone();
    if let Some(path) = operation["path"].as_str() {
        operation["path"] = json!(format!("{LABELS}:{path}"));
    }
    operation
}

#[test]
fn a_simple_list_filter_follows_the_attribute_metadata() -> TestResult {
    let original = labeled_user(json!({"codes": ["x", "X"], "badges": ["b"]}));
    let mut target = original.clone();
    let remove = |path: &str| json!({"op": "remove", "path": format!("{LABELS}:{path}")});
    apply(
        Mode::Registry,
        &mut target,
        &json!([remove(r#"codes[value eq "x"]"#)]),
    )?;
    assert_eq!(target[LABELS]["codes"], json!(["X"]));

    for (path, expected) in [
        ("codes[value pr]", ScimType::Mutability),
        (r#"badges[value eq "b"]"#, ScimType::Mutability),
        (r#"codes[type eq "x"]"#, ScimType::InvalidFilter),
        ("codes[value eq 1]", ScimType::InvalidFilter),
        (r#"codes[value eq "x"].display"#, ScimType::InvalidPath),
    ] {
        rejects(Mode::Registry, &original, &remove(path), expected)?;
    }
    Ok(())
}

#[test]
fn a_write_to_selected_simple_items_needs_one_simple_value() -> TestResult {
    let labels = json!({"tags": ["a"], "codes": ["x"]});
    let write = |path: &str, value: Value| json!({"op": "replace", "path": path, "value": value});
    for value in [json!({"value": "c"}), json!(["c"])] {
        let operation = write(r#"tags[value eq "a"]"#, value);
        rejects(
            Mode::SchemaFree,
            &labels,
            &operation,
            ScimType::InvalidValue,
        )?;
        rejects(
            Mode::Registry,
            &labeled_user(labels.clone()),
            &qualified(&operation),
            ScimType::InvalidValue,
        )?;
    }
    rejects(
        Mode::Registry,
        &labeled_user(labels.clone()),
        &qualified(&write(r#"tags[value eq "a"]"#, json!(1))),
        ScimType::InvalidValue,
    )?;
    for (path, value) in [
        (r#"tags[value eq "missing"]"#, "c"),
        (r#"tags[type eq "a"]"#, "c"),
        (r#"tags[value eq "a"].display"#, "c"),
    ] {
        rejects(
            Mode::SchemaFree,
            &labels,
            &write(path, json!(value)),
            ScimType::NoTarget,
        )?;
    }
    Ok(())
}

#[test]
fn removing_the_last_simple_item_leaves_the_list_unassigned() -> TestResult {
    let mut resource = labeled_user(json!({"tags": ["a"], "codes": ["x"]}));
    apply(
        Mode::Registry,
        &mut resource,
        &json!([
            {"op": "remove", "path": format!(r#"{LABELS}:tags[value eq "a"]"#)},
            {"op": "add", "path": format!("{LABELS}:tags"), "value": "b"}
        ]),
    )?;
    assert_eq!(resource[LABELS]["tags"], json!(["b"]));
    Ok(())
}

#[test]
fn schemas_items_stay_protected_and_the_syntax_of_erratum_7122_stays_invalid() -> TestResult {
    let path = format!(r#"schemas[value eq "{LABELS}"]"#);
    let resource = labeled_user(json!({"codes": ["x"]}));
    for mode in [Mode::Registry, Mode::SchemaFree] {
        rejects(
            mode,
            &resource,
            &operation("remove", &path),
            ScimType::Mutability,
        )?;
        rejects(
            mode,
            &resource,
            &operation("remove", &format!(r#"{LABELS}:tags eq "a""#)),
            ScimType::InvalidPath,
        )?;
    }
    Ok(())
}
