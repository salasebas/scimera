use scimera::v2::{
    AttributeType, Filter, Schema, SchemaAttribute, SchemaRegistry, ScimError, ScimType,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const EXT: &str = "urn:example:params:scim:schemas:extension:2.0:User";

fn registry() -> Result<SchemaRegistry, Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let badge = |name: &str, sub: &str| {
        SchemaAttribute::builder(name, AttributeType::Complex)
            .multi_valued(true)
            .sub_attribute(
                SchemaAttribute::builder(sub, AttributeType::String)
                    .case_exact(true)
                    .build(),
            )
            .build()
    };
    registry.register_schema(
        Schema::builder(EXT)
            .name("Ext")
            .schema_attribute(badge("badges", "value"))
            .schema_attribute(badge("sites", "code"))
            .build()?,
    )?;
    Ok(registry)
}

fn user(extra: Value) -> Value {
    let mut user =
        json!({"schemas": ["urn:ietf:params:scim:schemas:core:2.0:User", EXT], "userName": "a"});
    if let (Some(user), Value::Object(extra)) = (user.as_object_mut(), extra) {
        user.extend(extra);
    }
    user
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Match(bool),
    InvalidFilter,
}
use Outcome::{InvalidFilter, Match};

fn outcome(result: Result<bool, ScimError>) -> Result<Outcome, ScimError> {
    match result {
        Ok(matched) => Ok(Match(matched)),
        Err(error) if error.scim_type() == Some(ScimType::InvalidFilter) => Ok(InvalidFilter),
        Err(error) => Err(error),
    }
}

fn check(filter: &str, resource: &Value, free: Outcome, with_registry: Outcome) -> TestResult {
    let parsed = Filter::parse(filter)?;
    assert_eq!(
        outcome(parsed.evaluate_json(resource))?,
        free,
        "free: {filter}"
    );
    assert_eq!(
        outcome(parsed.evaluate_json_with_registry(resource, &registry()?))?,
        with_registry,
        "registry: {filter}"
    );
    Ok(())
}

#[test]
fn figure_2_filters_select_the_same_users_in_both_modes() -> TestResult {
    let any = r#"(emails co "example.com" or emails.value co "example.org")"#;
    let employee = format!(r#"userType eq "Employee" and {any}"#);
    let negated = format!(r#"userType ne "Employee" and not {any}"#);
    for (user_type, address, employee_match, negated_match) in [
        ("Employee", "a@example.com", true, false),
        ("Employee", "a@other.test", false, false),
        ("Contractor", "a@example.com", false, false),
        ("Contractor", "a@other.test", false, true),
    ] {
        let resource = user(json!({"userType": user_type, "emails": [{"value": address}]}));
        check(
            &employee,
            &resource,
            Match(employee_match),
            Match(employee_match),
        )?;
        check(
            &negated,
            &resource,
            Match(negated_match),
            Match(negated_match),
        )?;
    }
    Ok(())
}

#[test]
fn every_operator_equals_the_explicit_value_path() -> TestResult {
    let resource = user(json!({
        "emails": [{"type": "home"}, {"value": "Ada@example.com"}, {"value": "b@x.org"}],
        "groups": [{"value": "G-1"}],
        EXT: {"badges": [{"value": "Gold"}]},
    }));
    let badges = format!("{EXT}:badges");
    let registry = registry()?;
    for path in ["emails", "groups", badges.as_str()] {
        for op in ["eq", "ne", "co", "sw", "ew", "gt", "ge", "lt", "le"] {
            for literal in [r#""ada@example.com""#, r#""g-1""#, r#""Gold""#, "null", "5"] {
                let bare = Filter::parse(&format!("{path} {op} {literal}"))?;
                let explicit = Filter::parse(&format!("{path}.value {op} {literal}"))?;
                assert_eq!(
                    outcome(bare.evaluate_json(&resource))?,
                    outcome(explicit.evaluate_json(&resource))?,
                    "free: {bare}"
                );
                assert_eq!(
                    outcome(bare.evaluate_json_with_registry(&resource, &registry))?,
                    outcome(explicit.evaluate_json_with_registry(&resource, &registry))?,
                    "registry: {bare}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn complex_values_without_a_value_sub_attribute_are_rejected() -> TestResult {
    let sites = format!(r#"{EXT}:sites co "x""#);
    let resource = user(json!({
        "name": {"familyName": "x"},
        "addresses": [{"locality": "x"}],
        EXT: {"sites": [{"code": "x"}]},
    }));
    for filter in [
        r#"name co "x""#,
        r#"addresses co "x""#,
        r#"not (addresses co "x")"#,
        sites.as_str(),
    ] {
        check(filter, &resource, InvalidFilter, InvalidFilter)?;
        check(
            filter,
            &user(json!({})),
            Match(filter.starts_with("not")),
            InvalidFilter,
        )?;
    }
    check(r#"addresses pr"#, &resource, Match(true), Match(true))
}

#[test]
fn items_without_value_do_not_match_when_the_type_is_known() -> TestResult {
    let resource = user(json!({"emails": [{"type": "work"}]}));
    check(r#"emails co "x""#, &resource, InvalidFilter, Match(false))?;
    check("emails pr", &resource, Match(true), Match(true))?;
    check(
        r#"emails co "x""#,
        &user(json!({"emails": []})),
        Match(false),
        Match(false),
    )
}

#[test]
fn mixed_arrays_are_rejected_in_any_order_without_a_registry() -> TestResult {
    let filter = Filter::parse(r#"emails co "x""#)?;
    for emails in [json!(["x", {"value": "x"}]), json!([{"value": "x"}, "x"])] {
        let resource = user(json!({"emails": emails}));
        assert_eq!(
            outcome(filter.evaluate_json(&resource))?,
            InvalidFilter,
            "{resource}"
        );
    }
    Ok(())
}
