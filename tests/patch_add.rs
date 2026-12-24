mod patch_support;

use patch_support::registry_with_license_extension;
use scimera::v2::{
    schema_free, AttributeType, Group, Member, Mutability, Patch, ResourceOperation, Schema,
    SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimType, User, CORE_GROUP_SCHEMA,
    CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Apply = fn(&Patch, &mut Value) -> Result<(), ScimError>;

const BABS: &str = "2819c223-7f76-453a-919d-413861904646";
const SECRET: &str = "correct horse battery staple";
const MODES: [(&str, Apply); 2] = [
    ("registry", |patch, target| patch.apply(target)),
    ("schema-free", schema_free::apply_patch),
];

fn patch(operations: Value) -> Result<Patch, ScimError> {
    Scim::default()
        .patch(json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string())
}

fn user(attributes: Value) -> Value {
    let mut user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "babs"});
    if let (Some(user), Value::Object(attributes)) = (user.as_object_mut(), attributes) {
        user.extend(attributes);
    }
    user
}

fn babs() -> Value {
    json!({
        "display": "Babs Jensen",
        "$ref": format!("https://example.com/v2/Users/{BABS}"),
        "value": BABS
    })
}

#[test]
fn repeating_the_rfc_member_add_changes_nothing() -> TestResult {
    let add = patch(json!([{"op": "add", "path": "members", "value": [babs()]}]))?;

    for (mode, apply) in MODES {
        let mut group = json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "Guides"});
        apply(&add, &mut group)?;
        let added = group.clone();
        assert_eq!(added["members"], json!([babs()]), "{mode}");
        apply(&add, &mut group)?;
        assert_eq!(group, added, "{mode}");
    }

    let mut group = Group::builder()
        .display_name("Guides")
        .user_member(BABS)
        .build();
    let original = group.clone();
    add.apply(&mut group)?;
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn member_identity_is_the_exact_resource_id() -> TestResult {
    let add = patch(json!([{"op": "add", "path": "members", "value": [
        {"value": "abc", "display": "Renamed", "type": "User"},
        {"value": "ABC"},
        {"value": "new"},
        {"value": "new"}
    ]}]))?;

    for (mode, apply) in MODES {
        let mut group = json!({
            "schemas": [CORE_GROUP_SCHEMA],
            "displayName": "Guides",
            "members": [{"value": "abc", "display": "Original"}]
        });
        apply(&add, &mut group)?;
        let expected = json!([
            {"value": "abc", "display": "Original"},
            {"value": "ABC"},
            {"value": "new"}
        ]);
        assert_eq!(group["members"], expected, "{mode}");
        apply(&add, &mut group)?;
        assert_eq!(group["members"], expected, "{mode}");
    }
    Ok(())
}

#[test]
fn add_compares_the_value_and_its_type() -> TestResult {
    let stored = json!({"value": "a@example.com", "type": "work", "display": "Work"});
    let cases = [
        (json!({"value": "a@example.com", "type": "work"}), 1),
        (
            json!({"value": "a@example.com", "type": "work", "display": "New", "primary": false}),
            1,
        ),
        (json!({"value": "a@example.com", "type": "home"}), 2),
        (json!({"value": "a@example.com"}), 2),
        (json!({"value": "b@example.com", "type": "work"}), 2),
    ];

    for (mode, apply) in MODES {
        for (incoming, expected) in &cases {
            for operation in [
                json!({"op": "add", "path": "emails", "value": incoming}),
                json!({"op": "add", "value": {"emails": [incoming]}}),
            ] {
                let mut target = user(json!({"emails": [stored]}));
                apply(&patch(json!([operation]))?, &mut target)?;
                assert_eq!(target["emails"][0], stored, "{mode}: {operation}");
                assert_eq!(
                    target["emails"].as_array().map(Vec::len),
                    Some(*expected),
                    "{mode}: {operation}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn add_compares_every_field_of_an_element_without_a_value() -> TestResult {
    let stored = json!({"type": "work", "country": "US", "locality": "Hollywood"});
    let partial = json!({"type": "work", "country": "US"});

    for (mode, apply) in MODES {
        let mut target = user(json!({"addresses": [stored]}));
        let add = patch(json!([{"op": "add", "path": "addresses", "value": [
            {"locality": "Hollywood", "country": "US", "type": "work", "region": null},
            partial
        ]}]))?;
        apply(&add, &mut target)?;
        assert_eq!(target["addresses"], json!([stored, partial]), "{mode}");
    }
    Ok(())
}

#[test]
fn add_follows_case_exact_for_strings() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:tags:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("labels", AttributeType::String)
                    .multi_valued(true)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("keys", AttributeType::String)
                    .multi_valued(true)
                    .case_exact(true)
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("groups", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(
                        SchemaAttribute::builder("labels", AttributeType::String)
                            .multi_valued(true)
                            .build(),
                    )
                    .sub_attribute(
                        SchemaAttribute::builder("keys", AttributeType::String)
                            .multi_valued(true)
                            .case_exact(true)
                            .build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let mut target = json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "userName": "babs",
        urn: {
            "labels": ["Blue"],
            "keys": ["Blue"],
            "groups": [{"labels": ["Blue"], "keys": []}, {"keys": ["Blue"]}]
        }
    });
    let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": [
        {"op": "add", "value": {urn: {
            "labels": ["blue", "red"],
            "keys": ["blue", "Blue"],
            "groups": [{"labels": ["blue"]}, {"labels": [], "keys": ["blue"]}, {"keys": ["Blue"], "labels": null}]
        }}}
    ]});

    Scim::new(registry)
        .patch(body.to_string())?
        .apply(&mut target)?;

    assert_eq!(
        target[urn],
        json!({
            "labels": ["Blue", "red"],
            "keys": ["Blue", "blue"],
            "groups": [
                {"labels": ["Blue"], "keys": []},
                {"keys": ["Blue"]},
                {"labels": [], "keys": ["blue"]}
            ]
        })
    );
    Ok(())
}

#[test]
fn a_repeated_element_is_still_validated() -> TestResult {
    let mut group = json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "displayName": "Guides",
        "members": [{"value": "abc"}]
    });
    let original = group.clone();

    let error = patch(json!([
        {"op": "add", "path": "members", "value": {"value": "abc", "display": 7}}
    ]))?
    .apply(&mut group)
    .err()
    .ok_or("expected the wrong type to be rejected")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(group, original);
    Ok(())
}

#[test]
fn setting_primary_demotes_the_other_values() -> TestResult {
    let emails = json!([
        {"value": "a@example.com", "type": "work", "primary": true},
        {"value": "b@example.com", "type": "home"}
    ]);
    let promoted = json!([
        {"value": "a@example.com", "type": "work", "primary": false},
        {"value": "b@example.com", "type": "home", "primary": true}
    ]);
    let operations = [
        json!({"op": "add", "path": "emails", "value":
            {"value": "b@example.com", "type": "home", "primary": true}}),
        json!({"op": "add", "path": "emails[type eq \"home\"]", "value": {"primary": true}}),
        json!({"op": "add", "path": "emails[type eq \"home\"].primary", "value": true}),
        json!({"op": "replace", "path": "emails[type eq \"home\"].primary", "value": true}),
        json!({"op": "replace", "path": "emails[type eq \"home\"]", "value":
            {"value": "b@example.com", "type": "home", "primary": true}}),
    ];

    for (mode, apply) in MODES {
        for operation in &operations {
            let patch = patch(json!([operation]))?;
            let mut target = user(json!({"emails": emails}));
            for _ in 0..2 {
                apply(&patch, &mut target)?;
                assert_eq!(target["emails"], promoted, "{mode}: {operation}");
            }
        }

        let mut target = user(json!({"emails": emails}));
        let new = json!({"value": "c@example.com", "primary": true});
        apply(
            &patch(json!([{"op": "add", "path": "emails", "value": [new, new]}]))?,
            &mut target,
        )?;
        assert_eq!(target["emails"][0]["primary"], false, "{mode}");
        assert_eq!(target["emails"][2], new, "{mode}");
        assert_eq!(target["emails"].as_array().map(Vec::len), Some(3), "{mode}");
    }
    Ok(())
}

#[test]
fn add_treats_a_stored_null_as_absent() -> TestResult {
    let new = json!({"value": "a@example.com", "primary": true});
    let other = json!({"value": "b@example.com", "primary": true});

    for (mode, apply) in MODES {
        let mut target = user(json!({"emails": null}));
        let original = target.clone();
        let conflict = patch(json!([{"op": "add", "path": "emails", "value": [new, other]}]))?;
        assert!(apply(&conflict, &mut target).is_err(), "{mode}");
        assert_eq!(target, original, "{mode}");

        let repeated = patch(json!([{"op": "add", "path": "emails", "value": [new, new]}]))?;
        apply(&repeated, &mut target)?;
        assert_eq!(target["emails"], json!([new]), "{mode}");
    }
    Ok(())
}

#[test]
fn add_compares_every_nested_field() -> TestResult {
    let stored = json!({"value": "a", "detail": {"value": "x", "display": "old"}});
    let incoming = json!({"value": "a", "detail": {"value": "x", "display": "new"}});
    let mut target = json!({"items": [stored]});

    schema_free::apply_patch(
        &patch(json!([{"op": "add", "path": "items", "value": incoming}]))?,
        &mut target,
    )?;

    assert_eq!(target["items"], json!([stored, incoming]));
    Ok(())
}

#[test]
fn moving_primary_cannot_change_an_immutable_flag() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:badge:2.0:User";
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .schema_attribute(
                SchemaAttribute::builder("badges", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(SchemaAttribute::builder("id", AttributeType::String).build())
                    .sub_attribute(
                        SchemaAttribute::builder("primary", AttributeType::Boolean)
                            .mutability(Mutability::Immutable)
                            .build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let cases = [
        (json!([{"id": "a", "primary": false}]), "a"),
        (json!([{"id": "a", "primary": true}]), "b"),
    ];

    for (badges, added) in cases {
        let mut target = json!({
            "schemas": [CORE_USER_SCHEMA, urn],
            "userName": "babs",
            urn: {"badges": badges}
        });
        let original = target.clone();
        let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": [
            {"op": "add", "value": {urn: {"badges": [{"id": added, "primary": true}]}}}
        ]});
        let error = scim
            .patch(body.to_string())?
            .apply(&mut target)
            .err()
            .ok_or("expected the immutable flag to be protected")?;
        assert_eq!(error.scim_type(), Some(ScimType::Mutability), "{added}");
        assert_eq!(target, original, "{added}");
    }
    Ok(())
}

#[test]
fn members_of_other_resources_keep_their_type() -> TestResult {
    let mut target = json!({
        "schemas": ["urn:example:params:scim:schemas:core:2.0:Project"],
        "members": [{"value": "a", "type": "owner"}]
    });
    let add = patch(json!([
        {"op": "add", "path": "members", "value": {"value": "a", "type": "reviewer"}}
    ]))?;

    schema_free::apply_patch(&add, &mut target)?;

    assert_eq!(
        target["members"],
        json!([{"value": "a", "type": "owner"}, {"value": "a", "type": "reviewer"}])
    );
    Ok(())
}

#[test]
fn repeating_a_stored_primary_keeps_stored_duplicates() -> TestResult {
    let mut target = user(json!({"emails": [
        {"value": "a@example.com", "primary": false},
        {"value": "a@example.com", "primary": true}
    ]}));
    let original = target.clone();

    patch(json!([
        {"op": "add", "path": "emails", "value": {"value": "a@example.com", "primary": true}}
    ]))?
    .apply(&mut target)?;

    assert_eq!(target, original);
    Ok(())
}

#[test]
fn one_operation_cannot_set_two_primaries() -> TestResult {
    let operations = [
        json!({"op": "add", "path": "emails", "value": [
            {"value": "c@example.com", "primary": true},
            {"value": "d@example.com", "primary": true}
        ]}),
        json!({"op": "add", "path": "emails[value co \"example\"].primary", "value": true}),
    ];

    for (mode, apply) in MODES {
        for operation in &operations {
            let mut target = user(json!({"emails": [
                {"value": "a@example.com"},
                {"value": "b@example.com"}
            ]}));
            let original = target.clone();
            let error = apply(&patch(json!([operation]))?, &mut target)
                .err()
                .ok_or("expected two primaries to be rejected")?;
            assert_eq!(error.scim_type(), Some(ScimType::InvalidValue), "{mode}");
            assert_eq!(target, original, "{mode}");
        }
    }
    Ok(())
}

#[test]
fn filtered_add_without_a_match_returns_no_target() -> TestResult {
    for (mode, apply) in MODES {
        for mut target in [
            user(json!({})),
            user(json!({"emails": [{"value": "a@example.com", "type": "work"}]})),
        ] {
            let original = target.clone();
            let error = apply(
                &patch(json!([
                    {"op": "add", "path": "emails[type eq \"home\"].value", "value": "b@example.com"}
                ]))?,
                &mut target,
            )
            .err()
            .ok_or("expected no target")?;
            assert_eq!(error.scim_type(), Some(ScimType::NoTarget), "{mode}");
            assert_eq!(target, original, "{mode}");
        }
    }
    Ok(())
}

#[test]
fn unrelated_typed_patch_keeps_the_password() -> TestResult {
    let mut user = User::builder().user_name("babs").build();
    user.password = Some(SECRET.to_owned());

    patch(json!([{"op": "add", "path": "title", "value": "Guide"}]))?.apply(&mut user)?;
    assert_eq!(user.title.as_deref(), Some("Guide"));
    assert_eq!(user.password.as_deref(), Some(SECRET));
    assert!(!serde_json::to_string(&user)?.contains(SECRET));
    assert!(Scim::default()
        .validate(&user, ResourceOperation::Response)
        .is_err());

    let kept = user.clone();
    let error = patch(json!([
        {"op": "replace", "path": "password", "value": "changed"},
        {"op": "replace", "path": "active", "value": "not-a-boolean"}
    ]))?
    .apply(&mut user)
    .err()
    .ok_or("expected the wrong type to be rejected")?;
    assert_eq!(user, kept);
    assert!(!format!("{error:?} {error}").contains(SECRET));

    patch(json!([{"op": "replace", "path": "password", "value": "changed"}]))?.apply(&mut user)?;
    assert_eq!(user.password.as_deref(), Some("changed"));

    patch(json!([{"op": "remove", "path": "password"}]))?.apply(&mut user)?;
    assert_eq!(user.password, None);
    Ok(())
}

#[test]
fn add_declares_a_registered_extension() -> TestResult {
    for operation in [
        json!({"op": "add", "path": "schemas", "value": [ENTERPRISE_USER_SCHEMA]}),
        json!({"op": "add", "value": {"schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA]}}),
    ] {
        let add = patch(json!([
            operation,
            {"op": "add", "path": format!("{ENTERPRISE_USER_SCHEMA}:department"), "value": "Tours"}
        ]))?;
        let mut target = user(json!({}));
        for _ in 0..2 {
            add.apply(&mut target)?;
            assert_eq!(
                target["schemas"],
                json!([CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA])
            );
            assert_eq!(target[ENTERPRISE_USER_SCHEMA]["department"], "Tours");
        }
    }
    Ok(())
}

#[test]
fn schemas_changes_that_would_break_the_resource_are_rejected() -> TestResult {
    let add = |value: &str| json!({"op": "add", "path": "schemas", "value": [value]});
    let cases = [
        (add("urn:example:unknown"), ScimType::InvalidValue),
        (add(CORE_GROUP_SCHEMA), ScimType::InvalidValue),
        (add(ENTERPRISE_USER_SCHEMA), ScimType::InvalidValue),
        (
            json!({"op": "add", "path": "schemas", "value": 7}),
            ScimType::InvalidValue,
        ),
        (
            json!({"op": "remove", "path": "schemas"}),
            ScimType::Mutability,
        ),
        (
            json!({"op": "replace", "path": "schemas", "value": [CORE_USER_SCHEMA]}),
            ScimType::Mutability,
        ),
        (
            json!({"op": "replace", "value": {CORE_USER_SCHEMA: {"schemas": []}}}),
            ScimType::Mutability,
        ),
    ];

    for (operation, expected) in cases {
        let mut target = user(json!({}));
        let original = target.clone();
        let error = patch(json!([operation]))?
            .apply(&mut target)
            .err()
            .ok_or_else(|| format!("expected {operation} to be rejected"))?;
        assert_eq!(error.scim_type(), Some(expected), "{operation}");
        assert_eq!(target, original, "{operation}");
    }

    let mut group = json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "Guides"});
    let error = patch(json!([add(ENTERPRISE_USER_SCHEMA)]))?
        .apply(&mut group)
        .err()
        .ok_or("expected a User extension to be rejected on a Group")?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn schema_free_patch_rejects_extension_writes() -> TestResult {
    let department = format!("{ENTERPRISE_USER_SCHEMA}:department");
    let operations = [
        json!({"op": "add", "path": department, "value": "Tours"}),
        json!({"op": "replace", "path": department, "value": "Tours"}),
        json!({"op": "add", "path": ENTERPRISE_USER_SCHEMA, "value": {"department": "Tours"}}),
        json!({"op": "add", "value": {ENTERPRISE_USER_SCHEMA: {"department": "Tours"}}}),
        json!({"op": "replace", "value": {ENTERPRISE_USER_SCHEMA: {"department": "Tours"}}}),
        json!({"op": "add", "value": {department.as_str(): "Tours"}}),
    ];

    for operation in operations {
        for mut target in [json!({"userName": "babs"}), user(json!({}))] {
            let original = target.clone();
            let patch = patch(json!([
                {"op": "add", "path": "title", "value": "Guide"},
                operation
            ]))?;
            let error = schema_free::apply_patch(&patch, &mut target)
                .err()
                .ok_or_else(|| format!("expected {operation} to be rejected"))?;
            assert_eq!(
                error.scim_type(),
                Some(ScimType::InvalidPath),
                "{operation}"
            );
            assert_eq!(target, original, "{operation}");
        }
    }
    Ok(())
}

#[test]
fn schema_free_patch_resolves_core_names_without_a_path() -> TestResult {
    let mut target = json!({"userName": "babs"});
    for op in ["add", "replace"] {
        schema_free::apply_patch(
            &patch(json!([{"op": op, "value": {format!("{CORE_USER_SCHEMA}:title"): op}}]))?,
            &mut target,
        )?;
        assert_eq!(target, json!({"userName": "babs", "title": op}));

        let protected =
            patch(json!([{"op": op, "value": {format!("{CORE_USER_SCHEMA}:id"): "x"}}]))?;
        let error = schema_free::apply_patch(&protected, &mut target)
            .err()
            .ok_or("expected id to stay protected")?;
        assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    }
    Ok(())
}

#[test]
fn repeating_an_extension_add_changes_nothing() -> TestResult {
    let urn = "urn:example:params:scim:schemas:extension:license:2.0:User";
    let body = json!({"schemas": [PATCH_OP_SCHEMA], "Operations": [
        {"op": "add", "value": {urn: {"licenses": [{"id": "a", "serial": "A", "primary": true}]}}}
    ]});
    let add = Scim::new(registry_with_license_extension(urn)?).patch(body.to_string())?;
    let mut user = User::builder().user_name("babs").build();

    add.apply(&mut user)?;
    let added = user.clone();
    add.apply(&mut user)?;

    assert_eq!(user, added);
    assert_eq!(
        user.extensions[urn]["licenses"].as_array().map(Vec::len),
        Some(1)
    );
    Ok(())
}

#[test]
fn typed_group_appends_only_new_members() -> TestResult {
    let mut group = Group::builder()
        .display_name("Guides")
        .user_member(BABS)
        .build();
    let stored = group.members[0].clone();

    patch(json!([{"op": "add", "path": "members", "value": [babs(), {"value": "new"}]}]))?
        .apply(&mut group)?;

    let expected: Member = serde_json::from_value(json!({"value": "new"}))?;
    assert_eq!(group.members, [stored, expected]);
    Ok(())
}
