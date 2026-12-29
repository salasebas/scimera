use scimera::v2::{
    error::{MutabilityError, PatchError, SchemaError},
    AttributeType, Group, Resource, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError,
    ScimStatus, ScimType, User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const BADGE: &str = "urn:example:params:scim:schemas:extension:badge:2.0:User";

fn patch(operations: Value) -> String {
    json!({"schemas": [PATCH_OP_SCHEMA], "Operations": operations}).to_string()
}

fn rejects_removal<T: Resource + Clone + PartialEq>(
    scim: &Scim,
    original: T,
    path: &str,
) -> TestResult {
    let mut target = original.clone();
    let mut operations = vec![
        json!({"op": "add", "path": "externalId", "value": "changed"}),
        json!({"op": "remove", "path": path}),
    ];
    if matches!(path, "userName" | "displayName") {
        operations.push(json!({"op": "add", "path": path, "value": "restored"}));
    }
    let request = scim.patch(patch(Value::Array(operations)))?;
    let error = request
        .apply(&mut target)
        .err()
        .ok_or_else(|| format!("removed {path}"))?;
    assert!(target == original, "partial change after removing {path}");
    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::Mutability), "{path}");
    let ScimError::Patch(PatchError::Mutability { context, source }) = error else {
        return Err(format!("unexpected error for {path}").into());
    };
    assert_eq!(context.index, 1);
    assert!(matches!(
        *source,
        ScimError::Schema(SchemaError::Mutability(MutabilityError::Required { .. }))
    ));
    Ok(())
}

#[test]
fn required_removal_aborts_the_operation_even_before_a_later_add() -> TestResult {
    let scim = Scim::default();
    let user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "ada"});
    let group = json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "Guides"});
    rejects_removal(
        &scim,
        serde_json::from_value::<User>(user.clone())?,
        "userName",
    )?;
    rejects_removal(&scim, user, "userName")?;
    rejects_removal(
        &scim,
        serde_json::from_value::<Group>(group.clone())?,
        "displayName",
    )?;
    rejects_removal(&scim, group, "displayName")
}

#[test]
fn remove_protects_required_children_and_the_last_required_record() -> TestResult {
    let code = SchemaAttribute::builder("code", AttributeType::String)
        .required(true)
        .build();
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(BADGE)
            .schema_attribute(
                SchemaAttribute::builder("holder", AttributeType::Complex)
                    .sub_attribute(code.clone())
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("badges", AttributeType::Complex)
                    .multi_valued(true)
                    .required(true)
                    .sub_attribute(code)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let user = json!({"schemas": [CORE_USER_SCHEMA, BADGE], "userName": "ada",
        BADGE: {"holder": {"code": "a"}, "badges": [{"code": "a"}, {"code": "b"}]}});
    for attr in [
        "holder.code",
        "badges",
        "badges[code pr]",
        r#"badges[code eq "a"].code"#,
    ] {
        let path = format!("{BADGE}:{attr}");
        rejects_removal(&scim, user.clone(), &path)?;
        rejects_removal(&scim, serde_json::from_value::<User>(user.clone())?, &path)?;
    }
    let unqualified = scim.patch(patch(json!([
        {"op": "remove", "path": "badges[code eq \"a\"]"}
    ])))?;
    let mut unchanged = user.clone();
    let error = unqualified
        .apply(&mut unchanged)
        .err()
        .ok_or("accepted an unqualified extension path")?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(unchanged, user);
    let mut target = user;
    scim.patch(patch(json!([
        {"op": "remove", "path": format!(r#"{BADGE}:badges[code eq "missing"].code"#)},
        {"op": "remove", "path": format!(r#"{BADGE}:badges[code eq "a"]"#)}
    ])))?
    .apply(&mut target)?;
    assert_eq!(target[BADGE]["badges"], json!([{"code": "b"}]));
    Ok(())
}

#[test]
fn filtered_remove_misses_allow_other_edits_on_an_incomplete_resource() -> TestResult {
    let mut user = json!({"schemas": [CORE_USER_SCHEMA], "nickName": "Ada",
        "emails": [{"type": "work", "value": "ada@example.com"}]});
    Scim::default()
        .patch(patch(json!([
            {"op": "remove", "path": "nickName"},
            {"op": "remove", "path": "emails[type eq \"home\"].value"},
            {"op": "remove", "path": "phoneNumbers[type eq \"home\"]"},
            {"op": "add", "path": "active", "value": true}
        ])))?
        .apply(&mut user)?;
    assert_eq!(
        user,
        json!({"schemas": [CORE_USER_SCHEMA], "active": true,
        "emails": [{"type": "work", "value": "ada@example.com"}]})
    );
    Ok(())
}

#[test]
fn a_filtered_remove_cannot_succeed_at_an_unverified_location() -> TestResult {
    let group = json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "Guides",
        "members": [{"value": "a"}]});
    let scim = Scim::default();
    let mut target = group.clone();
    let wrong_schema = scim.patch(patch(json!([
        {"op": "remove", "path": format!(r#"{CORE_USER_SCHEMA}:emails[type eq "work"]"#)}
    ])))?;
    let error = wrong_schema
        .apply(&mut target)
        .err()
        .ok_or("accepted User path on Group")?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(target, group);

    let unverified = scim.patch(patch(json!([
        {"op": "remove", "path": "Members[value eq \"a\"]"}
    ])))?;
    let error = scimera::v2::schema_free::apply_patch(&unverified, &mut target)
        .err()
        .ok_or("accepted an unresolved schema-free path")?;
    assert_eq!(error.scim_type(), Some(ScimType::NoTarget));
    assert_eq!(target, group);
    Ok(())
}

#[test]
fn a_filtered_remove_cannot_treat_an_array_parent_as_an_absent_list() -> TestResult {
    let members = SchemaAttribute::builder("members", AttributeType::Complex)
        .multi_valued(true)
        .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
        .build();
    let teams = SchemaAttribute::builder("teams", AttributeType::Complex)
        .multi_valued(true)
        .sub_attribute(members)
        .build();
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(BADGE).schema_attribute(teams).build()?,
    )?;
    let original = json!({"schemas": [CORE_USER_SCHEMA, BADGE], "userName": "ada",
        BADGE: {"teams": [{"members": [{"value": "a"}]}]}});
    let mut target = original.clone();
    let request = Scim::new(registry).patch(patch(json!([
        {"op": "add", "path": "active", "value": true},
        {"op": "remove", "path": format!(r#"{BADGE}:teams.members[value eq "a"]"#)}
    ])))?;
    let error = request
        .apply(&mut target)
        .err()
        .ok_or("skipped a nested list")?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    assert_eq!(target, original);
    Ok(())
}
