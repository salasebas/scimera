use scimera::v2::{
    error::PatchError, schema_free, AttributeType, Mutability, ResourceType, Schema,
    SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimStatus, ScimType, CORE_GROUP_SCHEMA,
    CORE_USER_SCHEMA, PATCH_OP_SCHEMA,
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
            .schema_attribute(list("title", AttributeType::String).build())
            .schema_attribute(
                SchemaAttribute::builder("holder", AttributeType::Complex)
                    .mutability(Mutability::ReadOnly)
                    .sub_attribute(list("notes", AttributeType::String).build())
                    .build(),
            )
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
fn a_remove_inside_a_protected_attribute_returns_mutability() -> TestResult {
    let original = labeled_user(json!({"codes": ["x"], "holder": {"notes": ["a", "b"]}}));
    for path in ["holder.notes", r#"holder.notes[value eq "a"]"#] {
        rejects(
            Mode::Registry,
            &original,
            &operation("remove", &format!("{LABELS}:{path}")),
            ScimType::Mutability,
        )?;
    }
    Ok(())
}

#[test]
fn a_remove_from_items_of_a_protected_list_returns_mutability() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(LABELS)
            .schema_attribute(
                SchemaAttribute::builder("badges", AttributeType::Complex)
                    .multi_valued(true)
                    .mutability(Mutability::ReadOnly)
                    .sub_attribute(SchemaAttribute::builder("label", AttributeType::String).build())
                    .build(),
            )
            .build()?,
    )?;
    let original = labeled_user(json!({"badges": [{"label": "a"}]}));
    let mut target = original.clone();
    let path = format!(r#"{LABELS}:badges[label eq "a"].label"#);
    let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": [operation("remove", &path)]});
    let error = Scim::new(registry)
        .patch(body.to_string())?
        .apply(&mut target)
        .err()
        .ok_or("removed a read-only label")?;
    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(target, original);
    Ok(())
}

#[test]
fn a_custom_resource_checks_the_schema_that_a_path_names() -> TestResult {
    let device = "urn:example:params:scim:schemas:core:2.0:Device";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(device)
            .schema_attribute(
                SchemaAttribute::builder("schemas", AttributeType::String)
                    .multi_valued(true)
                    .case_exact(true)
                    .required(true)
                    .build(),
            )
            .schema_attribute(SchemaAttribute::builder("emails", AttributeType::String).build())
            .build()?,
    )?;
    registry.register_resource_type(ResourceType {
        schema: device.into(),
        id: "Device".into(),
        name: "Device".into(),
        endpoint: "/Devices".into(),
        schema_extensions: vec![],
        ..ResourceType::user()
    })?;
    registry.register_optional_extension(
        device,
        Schema::builder(LABELS)
            .schema_attribute(SchemaAttribute::builder("tag", AttributeType::String).build())
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let original = json!({"schemas": [LABELS, device], "emails": "a", LABELS: {"tag": "a"}});
    let own_urn = format!(r#"{device}:schemas[value eq "{device}"]"#);
    let user_path = format!(r#"{CORE_USER_SCHEMA}:emails[value eq "a"]"#);
    for (operation, expected) in [
        (operation("remove", &user_path), ScimType::InvalidPath),
        (operation("remove", &own_urn), ScimType::Mutability),
        (operation("replace", &own_urn), ScimType::Mutability),
        (
            json!({"op": "add", "path": own_urn, "value": null}),
            ScimType::Mutability,
        ),
    ] {
        let mut target = original.clone();
        let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": [operation]});
        let error = scim
            .patch(body.to_string())?
            .apply(&mut target)
            .err()
            .ok_or_else(|| format!("accepted {body}"))?;
        assert_eq!(error.scim_type(), Some(expected), "{body}");
        assert_eq!(target, original, "{body}");
    }
    Ok(())
}

#[test]
fn an_unqualified_path_uses_the_core_attribute_over_an_extension_one() -> TestResult {
    let mut original = labeled_user(json!({"codes": ["x"], "title": ["a"]}));
    original["schemas"] = json!([LABELS, CORE_USER_SCHEMA]);
    original["title"] = json!("Ms");
    for op in ["add", "replace", "remove"] {
        rejects(
            Mode::Registry,
            &original,
            &operation(op, r#"title[value eq "a"]"#),
            ScimType::InvalidPath,
        )?;
    }
    Ok(())
}

#[test]
fn a_remove_under_a_null_parent_returns_no_target() -> TestResult {
    let mut original = user();
    original["name"] = json!(null);
    for mode in [Mode::Registry, Mode::SchemaFree] {
        rejects(
            mode,
            &original,
            &operation("remove", "name.familyName"),
            ScimType::NoTarget,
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

#[test]
fn a_filter_over_a_bad_value_from_an_earlier_operation_blames_the_request() -> TestResult {
    let original = user();
    let operations = json!([
        {"op": "add", "path": "emails", "value": {"value": 5}},
        {"op": "remove", "path": r#"emails[value eq "ada@example.com"]"#}
    ]);
    let mut target = original.clone();
    let error = apply(Mode::Registry, &mut target, &operations)
        .err()
        .ok_or("accepted a numeric email")?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Patch(PatchError::ResultValidation { .. })
    ));
    assert_eq!(target, original);

    let mut stored_fault = original;
    stored_fault["emails"][0]["value"] = json!(5);
    for operations in [
        json!([
            {"op": "add", "path": "nickName", "value": "A"},
            {"op": "remove", "path": r#"emails[value eq "ada@example.com"]"#}
        ]),
        json!([
            {"op": "replace", "path": r#"emails[type eq "work"].type"#, "value": "home"},
            {"op": "remove", "path": r#"emails[type eq "home" and value eq "a"]"#}
        ]),
    ] {
        let error = apply(Mode::Registry, &mut stored_fault.clone(), &operations)
            .err()
            .ok_or_else(|| format!("accepted {operations}"))?;
        assert_eq!(
            error.status(),
            ScimStatus::INTERNAL_SERVER_ERROR,
            "{operations}"
        );
    }
    Ok(())
}

#[test]
fn no_request_on_valid_stored_data_returns_a_server_error() -> TestResult {
    let scim = scim()?;
    let labels = json!({"tags": ["a", "b"], "levels": [1, 2]});
    let mut registered = labeled_user(labels.clone());
    let mut schema_free = labels;
    for (name, value) in user().as_object().ok_or("user is not an object")? {
        schema_free[name] = value.clone();
        if name != "schemas" {
            registered[name] = value.clone();
        }
    }
    registered[LABELS]["codes"] = json!(["x"]);
    registered["title"] = json!(null);
    registered["addresses"] = json!([{"type": "work", "country": null}]);
    schema_free["mixed"] = json!(["a", {"value": "a"}, ["a"], null]);

    let values = [
        json!("a"),
        json!(1),
        json!(null),
        json!({"value": 1}),
        json!(["a", {"value": 1}]),
    ];
    let suffixes = [
        "",
        ".value",
        r#"[value eq "a"]"#,
        r#"[value eq "a"].value"#,
        "[value eq 1]",
        "[not (value pr)]",
        r#"[type eq "work"].value"#,
    ];
    for base in [
        "nickName",
        "name",
        "title",
        "addresses",
        "emails",
        "tags",
        "levels",
        "mixed",
    ] {
        let extension = matches!(base, "tags" | "levels");
        for (mode, stored) in [
            (Mode::Registry, &registered),
            (Mode::SchemaFree, &schema_free),
        ] {
            let base = match mode {
                Mode::Registry if extension => format!("{LABELS}:{base}"),
                _ => base.to_owned(),
            };
            let write = |op: &str, path: &str, value: &Value| json!({"op": op, "path": path, "value": value});
            let mut requests = Vec::new();
            for suffix in suffixes {
                let path = format!("{base}{suffix}");
                requests.push(json!({"op": "remove", "path": path}));
                for value in &values {
                    requests.push(write("add", &path, value));
                    requests.push(write("replace", &path, value));
                }
            }
            for last in &requests {
                let earlier = values.iter().map(|value| Some(write("add", &base, value)));
                for first in earlier.chain([None]) {
                    let operations: Vec<_> = first.into_iter().chain([last.clone()]).collect();
                    let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations});
                    let patch = scim.patch(body.to_string())?;
                    let mut target = stored.clone();
                    let result = match mode {
                        Mode::Registry => patch.apply(&mut target),
                        Mode::SchemaFree => schema_free::apply_patch(&patch, &mut target),
                    };
                    if let Err(error) = result {
                        assert_ne!(
                            error.status(),
                            ScimStatus::INTERNAL_SERVER_ERROR,
                            "{mode:?} {body}"
                        );
                        assert!(error.scim_type().is_some(), "{mode:?} {body}");
                    }
                }
            }
        }
    }
    Ok(())
}
