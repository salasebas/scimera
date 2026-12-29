//! One comparison rule for filters and sorting: RFC 7643 §2.5 and RFC 7644 §3.4.2.

use scimera::v2::{
    schema_free, AttributeType, Filter, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError,
    ScimType, SortOrder, SortSpec, User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
};
use serde_json::{json, Map, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXT: &str = "urn:example:params:scim:schemas:extension:types:2.0:User";
const OPERATORS: [&str; 9] = ["eq", "ne", "co", "sw", "ew", "gt", "ge", "lt", "le"];

/// Attribute name, type, and a literal of that type.
const TYPES: [(&str, AttributeType, &str); 7] = [
    ("text", AttributeType::String, r#""x""#),
    ("flag", AttributeType::Boolean, "false"),
    ("count", AttributeType::Integer, "0"),
    ("ratio", AttributeType::Decimal, "0.5"),
    ("at", AttributeType::DateTime, r#""2025-01-01T00:00:00Z""#),
    ("blob", AttributeType::Binary, r#""TWFu""#),
    (
        "link",
        AttributeType::Reference,
        r#""https://example.com/a""#,
    ),
];

/// Registers each type once as a singular attribute and once as a list.
fn scim() -> Result<Scim, ScimError> {
    let mut schema = Schema::builder(EXT);
    for (name, attribute_type, _) in TYPES {
        schema = schema
            .schema_attribute(SchemaAttribute::builder(name, attribute_type).build())
            .schema_attribute(
                SchemaAttribute::builder(format!("{name}s"), attribute_type)
                    .multi_valued(true)
                    .build(),
            );
    }
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(schema.build()?)?;
    Ok(Scim::new(registry))
}

fn user(members: Value) -> Value {
    let mut user = json!({"schemas": [CORE_USER_SCHEMA, EXT], "userName": "ada"});
    if let (Some(user), Value::Object(members)) = (user.as_object_mut(), members) {
        user.extend(members);
    }
    user
}

fn extended(name: &str, value: Option<Value>) -> Value {
    let members: Map<_, _> = value
        .into_iter()
        .map(|value| (name.to_owned(), value))
        .collect();
    user(json!({ EXT: members }))
}

fn eval(scim: &Scim, filter: &str, resource: &Value) -> Result<bool, ScimError> {
    scim.matches(&filter.parse::<Filter>()?, resource)
}

/// The match, or `None` for `invalidFilter`. Any other error fails the test.
fn outcome(result: Result<bool, ScimError>) -> Result<Option<bool>, ScimError> {
    match result {
        Ok(matched) => Ok(Some(matched)),
        Err(error) if error.scim_type() == Some(ScimType::InvalidFilter) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Tests whether RFC 7644 §3.4.2.2 defines `op` for the type and literal.
fn supports(attribute_type: AttributeType, op: &str, literal: &str) -> bool {
    use AttributeType::{Binary, DateTime, Decimal, Integer, Reference, String};
    match op {
        "eq" | "ne" => true,
        _ if literal == "null" => false,
        "co" | "sw" | "ew" => matches!(attribute_type, String | Binary | Reference),
        _ => matches!(attribute_type, String | Decimal | Integer | DateTime),
    }
}

fn sorted_ids(scim: &Scim, path: &str, resources: Vec<Value>) -> Result<Vec<String>, ScimError> {
    Ok(ids(&scim.query([("sortBy", path)])?.select(resources)?))
}

fn ids(resources: &[Value]) -> Vec<String> {
    resources
        .iter()
        .filter_map(|resource| resource["id"].as_str().map(ToOwned::to_owned))
        .collect()
}

#[test]
fn unassigned_states_give_the_same_row_for_every_operator_and_type() -> TestResult {
    let scim = scim()?;
    for (name, attribute_type, typed_literal) in TYPES {
        for name in [name.to_owned(), format!("{name}s")] {
            let path = format!("{EXT}:{name}");
            let states = [
                ("absent", extended(&name, None)),
                ("null", extended(&name, Some(Value::Null))),
                ("[]", extended(&name, Some(json!([])))),
            ];
            for (state, resource) in &states {
                for (literal, op) in [typed_literal, "null"]
                    .into_iter()
                    .flat_map(|literal| OPERATORS.map(|op| (literal, op)))
                {
                    let filter = format!("{path} {op} {literal}");
                    let expected = match (op, literal) {
                        ("eq", literal) => literal == "null",
                        ("ne", literal) => literal != "null",
                        _ => false,
                    };
                    assert_eq!(
                        outcome(eval(&scim, &filter, resource))?,
                        supports(attribute_type, op, literal).then_some(expected),
                        "{state}: {filter}"
                    );
                    assert_eq!(
                        schema_free::matches(&filter.parse()?, resource)?,
                        expected,
                        "schema-free, {state}: {filter}"
                    );
                }
                for filter in [
                    format!("{path} pr"),
                    format!("not ({path} ne {typed_literal})"),
                ] {
                    assert!(!eval(&scim, &filter, resource)?, "{state}: {filter}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn presence_needs_a_non_empty_value() -> TestResult {
    let scim = scim()?;
    for (filter, members, present) in [
        ("title pr", json!({"title": ""}), false),
        ("emails pr", json!({"emails": [null]}), false),
        ("emails pr", json!({"emails": [{}]}), false),
        ("name pr", json!({"name": {"familyName": null}}), false),
        (
            "emails[value pr]",
            json!({"emails": [{"value": ""}]}),
            false,
        ),
        ("title pr", json!({"title": " "}), true),
        ("active pr", json!({"active": false}), true),
        ("emails pr", json!({"emails": [null, {"value": "a"}]}), true),
        ("name pr", json!({"name": {"familyName": "x"}}), true),
    ] {
        let resource = user(members);
        assert_eq!(
            eval(&scim, filter, &resource)?,
            present,
            "{filter}: {resource}"
        );
        assert_eq!(
            schema_free::matches(&filter.parse()?, &resource)?,
            present,
            "schema-free, {filter}: {resource}"
        );
    }
    let zero = extended("count", Some(json!(0)));
    assert!(eval(&scim, &format!("{EXT}:count pr"), &zero)?);
    Ok(())
}

#[test]
fn numbers_compare_by_exact_value() -> TestResult {
    let scim = scim()?;
    let ascending = [
        json!(i64::MIN),
        json!(i64::MIN + 1),
        json!(-1),
        json!(0),
        json!(9_007_199_254_740_992_u64),
        json!(9_007_199_254_740_993_u64),
        json!(i64::MAX),
        json!(i64::MAX.unsigned_abs() + 1),
        json!(u64::MAX - 1),
        json!(u64::MAX),
    ];
    let mixed = [
        json!(-0.5),
        json!(0),
        json!(1e-17),
        json!(9_007_199_254_740_991.5),
        json!(9_007_199_254_740_993_u64),
        json!(9_007_199_254_740_994.0),
        json!(u64::MAX),
        json!(18_446_744_073_709_551_616.0),
        json!(1e300),
    ];
    for (name, values) in [("count", &ascending[..]), ("ratio", &mixed[..])] {
        for (left_rank, left) in values.iter().enumerate() {
            let resource = extended(name, Some(left.clone()));
            for (right_rank, right) in values.iter().enumerate() {
                for (op, expected) in [
                    ("eq", left_rank == right_rank),
                    ("ne", left_rank != right_rank),
                    ("gt", left_rank > right_rank),
                    ("ge", left_rank >= right_rank),
                    ("lt", left_rank < right_rank),
                    ("le", left_rank <= right_rank),
                ] {
                    let filter = format!("{EXT}:{name} {op} {right}");
                    assert_eq!(
                        eval(&scim, &filter, &resource)?,
                        expected,
                        "{left}: {filter}"
                    );
                    assert_eq!(
                        schema_free::matches(&filter.parse()?, &resource)?,
                        expected,
                        "schema-free, {left}: {filter}"
                    );
                }
            }
        }

        let mut resources = values
            .iter()
            .enumerate()
            .rev()
            .map(|(rank, value)| {
                let mut resource = extended(name, Some(value.clone()));
                resource["id"] = json!(rank.to_string());
                resource
            })
            .collect::<Vec<_>>();
        let expected = (0..values.len())
            .map(|rank| rank.to_string())
            .collect::<Vec<_>>();
        let path = format!("{EXT}:{name}");
        assert_eq!(sorted_ids(&scim, &path, resources.clone())?, expected);
        schema_free::sort(&mut resources, &SortSpec::new(&path, SortOrder::Ascending)?)?;
        assert_eq!(ids(&resources), expected, "schema-free");
    }
    let whole = extended("ratio", Some(json!(3.0)));
    assert!(eval(&scim, &format!("{EXT}:ratio eq 3"), &whole)?);
    Ok(())
}

#[test]
fn sorting_places_every_unassigned_state_last() -> TestResult {
    let scim = scim()?;
    for (name, _, literal) in TYPES {
        for name in [name.to_owned(), format!("{name}s")] {
            let literal = serde_json::from_str::<Value>(literal)?;
            let value = if name.ends_with('s') {
                json!([null, literal])
            } else {
                literal
            };
            let resources = [
                ("absent", None),
                ("null", Some(Value::Null)),
                ("[]", Some(json!([]))),
                ("assigned", Some(value)),
            ]
            .map(|(id, value)| {
                let mut resource = extended(&name, value);
                resource["id"] = json!(id);
                resource
            });
            assert_eq!(
                sorted_ids(&scim, &format!("{EXT}:{name}"), resources.to_vec())?,
                ["assigned", "absent", "null", "[]"],
                "{name}"
            );
        }
    }
    Ok(())
}

/// Sets `value` at a dotted path, wrapping it for a multi-valued parent.
fn resource_with(schema: &Schema, path: &[&SchemaAttribute], value: Value) -> Value {
    let nested = path.iter().rev().fold(value, |value, attribute| {
        let value = if attribute.multi_valued {
            json!([value])
        } else {
            value
        };
        json!({ attribute.name.clone(): value })
    });
    let mut resource = match schema.id.as_str() {
        ENTERPRISE_USER_SCHEMA => json!({ ENTERPRISE_USER_SCHEMA: nested }),
        _ => nested,
    };
    if path[0].name != "schemas" {
        resource["schemas"] = match schema.id.as_str() {
            ENTERPRISE_USER_SCHEMA => json!([CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA]),
            id => json!([id]),
        };
    }
    resource
}

#[test]
fn every_evaluator_follows_the_standard_metadata() -> TestResult {
    let scim = Scim::default();
    let mut strings = 0;
    let mut dates = 0;
    for id in [CORE_USER_SCHEMA, CORE_GROUP_SCHEMA, ENTERPRISE_USER_SCHEMA] {
        let schema = scim.registry().get(id).ok_or("missing standard schema")?;
        let paths = schema.attributes.iter().flat_map(|attribute| {
            std::iter::once(vec![attribute]).chain(
                attribute
                    .sub_attributes
                    .iter()
                    .map(move |sub_attribute| vec![attribute, sub_attribute]),
            )
        });
        for path in paths {
            let attribute = path[path.len() - 1];
            let names = path
                .iter()
                .map(|part| part.name.as_str())
                .collect::<Vec<_>>();
            if names == ["schemas"] || names.contains(&"$ref") {
                continue;
            }
            let dotted = if id == ENTERPRISE_USER_SCHEMA {
                format!("{id}:{}", names.join("."))
            } else {
                names.join(".")
            };
            // Each pair holds a stored value and a literal that differ only in form.
            let (stored, literal, equal) = match attribute.attribute_type {
                AttributeType::String | AttributeType::Reference | AttributeType::Binary => {
                    strings += 1;
                    ("TWFu", "twfu", !attribute.case_exact)
                }
                AttributeType::DateTime => {
                    dates += 1;
                    ("2025-01-01T01:00:00+01:00", "2025-01-01T00:00:00Z", true)
                }
                _ => continue,
            };
            let resource = resource_with(schema, &path, json!(stored));
            let filter = format!("{dotted} eq \"{literal}\"").parse::<Filter>()?;
            assert_eq!(
                scim.matches(&filter, &resource)?,
                equal,
                "registry: {filter}"
            );

            if let ([list, item], true) = (names.as_slice(), path[0].multi_valued) {
                let base = dotted.strip_suffix(&format!(".{item}")).ok_or(*list)?;
                let bracket = format!("{base}[{item} eq \"{literal}\"]").parse::<Filter>()?;
                assert_eq!(scim.matches(&bracket, &resource)?, equal, "{bracket}");
                if attribute.attribute_type != AttributeType::DateTime {
                    assert_eq!(
                        schema_free::matches(&bracket, &resource)?,
                        equal,
                        "schema-free: {bracket}"
                    );
                }
            }

            // Equal keys keep the input order. Different keys put "TWFu" first.
            let mut lower = resource_with(schema, &path, json!(literal));
            let mut upper = resource;
            if names != ["id"] {
                lower["id"] = json!("literal");
                upper["id"] = json!("stored");
                let expected = if equal {
                    ["literal", "stored"]
                } else {
                    ["stored", "literal"]
                };
                assert_eq!(
                    sorted_ids(&scim, &dotted, vec![lower.clone(), upper.clone()])?,
                    expected,
                    "sort: {dotted}"
                );
                if attribute.attribute_type != AttributeType::DateTime {
                    let mut resources = vec![lower, upper.clone()];
                    let spec = SortSpec::new(&dotted, SortOrder::Ascending)?;
                    schema_free::sort(&mut resources, &spec)?;
                    assert_eq!(ids(&resources), expected, "schema-free sort: {dotted}");
                }
            }
            if attribute.attribute_type != AttributeType::DateTime {
                assert_eq!(
                    schema_free::matches(&filter, &upper)?,
                    equal,
                    "schema-free: {filter}"
                );
            }
            if id == CORE_USER_SCHEMA {
                let typed: User = serde_json::from_value(upper)?;
                assert_eq!(scim.matches(&filter, &typed)?, equal, "typed: {filter}");
            }
        }
    }
    assert!(
        strings > 40 && dates == 4,
        "{strings} strings, {dates} dates"
    );
    Ok(())
}

#[test]
fn a_list_matches_when_any_item_matches() -> TestResult {
    let scim = scim()?;
    // Each row holds the dotted `eq null`, the bracket `eq null`, the dotted `ne "x"`,
    // and the bracket `ne "x"`. Brackets select items, so an empty list never matches.
    for (emails, expected) in [
        (Value::Null, [true, false, true, false]),
        (json!([]), [true, false, true, false]),
        (json!([null]), [true, false, true, false]),
        (json!([{"type": "work"}]), [true, true, true, true]),
        (json!([{"value": null}]), [true, true, true, true]),
        (json!([{"value": "x"}]), [false, false, false, false]),
        (json!([null, {"value": "x"}]), [false, false, false, false]),
        (
            json!([{"value": "x"}, {"type": "work"}]),
            [true, true, true, true],
        ),
        (
            json!([{"value": "x"}, {"value": "y"}]),
            [false, false, true, true],
        ),
    ] {
        let resource = user(json!({ "emails": emails }));
        for (filter, expected) in [
            "emails.value eq null",
            "emails[value eq null]",
            r#"emails.value ne "x""#,
            r#"emails[value ne "x"]"#,
        ]
        .into_iter()
        .zip(expected)
        {
            assert_eq!(
                eval(&scim, filter, &resource)?,
                expected,
                "{filter}: {emails}"
            );
            assert_eq!(
                schema_free::matches(&filter.parse()?, &resource)?,
                expected,
                "schema-free, {filter}: {emails}"
            );
        }
    }
    Ok(())
}

#[test]
fn an_item_without_primary_is_not_primary() -> TestResult {
    let scim = scim()?;
    for (email, expected) in [
        (json!({"value": "a"}), [true, true, false, true]),
        (json!({"primary": null}), [true, true, false, true]),
        (json!({"primary": []}), [true, true, false, true]),
        (json!({"primary": false}), [true, true, false, true]),
        (json!({"primary": true}), [false, false, false, true]),
    ] {
        let resource = user(json!({ "emails": [email] }));
        for (test, expected) in ["eq false", "ne true", "eq null", "pr"]
            .into_iter()
            .zip(expected)
        {
            for filter in [
                format!("emails[primary {test}]"),
                format!("emails.primary {test}"),
            ] {
                assert_eq!(
                    eval(&scim, &filter, &resource)?,
                    expected,
                    "{filter}: {resource}"
                );
                assert_eq!(
                    schema_free::matches(&filter.parse()?, &resource)?,
                    expected,
                    "schema-free, {filter}: {resource}"
                );
            }
        }
    }
    let empty = user(json!({"emails": []}));
    assert!(!eval(&scim, "emails.primary eq false", &empty)?);
    assert!(!eval(&scim, "active eq false", &empty)?);

    let mut resources = [
        json!(null),
        json!([{"value": "a"}]),
        json!([{"primary": []}]),
        json!([{"primary": true}]),
    ]
    .into_iter()
    .zip(["none", "implicit", "empty", "primary"])
    .map(|(emails, id)| user(json!({"id": id, "emails": emails})))
    .rev()
    .collect::<Vec<_>>();
    let expected = ["empty", "implicit", "primary", "none"];
    assert_eq!(
        sorted_ids(&scim, "emails.primary", resources.clone())?,
        expected
    );
    schema_free::sort(
        &mut resources,
        &SortSpec::new("emails.primary", SortOrder::Ascending)?,
    )?;
    assert_eq!(ids(&resources), expected);
    Ok(())
}

#[test]
fn a_custom_primary_that_is_not_boolean_has_no_default() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(EXT)
            .schema_attribute(
                SchemaAttribute::builder("sites", AttributeType::Complex)
                    .multi_valued(true)
                    .sub_attribute(
                        SchemaAttribute::builder("primary", AttributeType::String).build(),
                    )
                    .sub_attribute(SchemaAttribute::builder("code", AttributeType::String).build())
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let resource = extended("sites", Some(json!([{"code": "a"}])));
    assert!(eval(
        &scim,
        &format!("{EXT}:sites[primary eq null]"),
        &resource
    )?);
    assert!(!eval(
        &scim,
        &format!("{EXT}:sites[primary pr]"),
        &resource
    )?);
    Ok(())
}

#[test]
fn binary_and_reference_values_always_compare_with_case() -> TestResult {
    let mut schema = Schema::builder(EXT);
    for (name, attribute_type) in [
        ("blob", AttributeType::Binary),
        ("link", AttributeType::Reference),
    ] {
        schema = schema.schema_attribute(
            SchemaAttribute::builder(name, attribute_type)
                .case_exact(false)
                .build(),
        );
    }
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(schema.build()?)?;
    let scim = Scim::new(registry);
    for name in ["blob", "link"] {
        let resource = extended(name, Some(json!("TWFu")));
        assert!(eval(
            &scim,
            &format!("{EXT}:{name} eq \"TWFu\""),
            &resource
        )?);
        assert!(!eval(
            &scim,
            &format!("{EXT}:{name} eq \"twfu\""),
            &resource
        )?);
    }
    Ok(())
}

#[test]
fn dates_without_a_zone_follow_the_xsd_order() -> TestResult {
    let scim = scim()?;
    let local = "2025-01-01T12:00:00";
    for (stored, literal, matching) in [
        (local, local, "eq ge le"),
        (local, "2025-01-01T12:00:00.5", "ne lt le"),
        (
            "2025-01-01T12:00:00.0000000001Z",
            "2025-01-01T12:00:00.0000000002Z",
            "ne lt le",
        ),
        (
            "2025-01-01T12:00:00.50Z",
            "2025-01-01T12:00:00.5Z",
            "eq ge le",
        ),
        (
            "1969-12-31T23:59:59.9Z",
            "1969-12-31T23:59:59.25Z",
            "ne gt ge",
        ),
        (local, "2025-01-02T02:00:00.0000000001Z", "ne lt le"),
        (local, "2025-01-01T12:00:00Z", "ne"),
        (local, "2025-01-02T02:00:00Z", "ne"),
        (local, "2025-01-02T02:00:01Z", "ne lt le"),
        (local, "2024-12-31T22:00:00Z", "ne"),
        (local, "2024-12-31T21:59:59Z", "ne gt ge"),
        ("2025-01-02T02:00:01Z", local, "ne gt ge"),
        ("2025-01-01T24:00:00Z", "2025-01-02T00:00:00Z", "eq ge le"),
        (
            "2025-01-01T24:00:00.0+01:00",
            "2025-01-01T23:00:00Z",
            "eq ge le",
        ),
    ] {
        let resource = extended("at", Some(json!(stored)));
        for op in ["eq", "ne", "gt", "ge", "lt", "le"] {
            let filter = format!("{EXT}:at {op} \"{literal}\"");
            assert_eq!(
                eval(&scim, &filter, &resource)?,
                matching.split(' ').any(|matching| matching == op),
                "{stored}: {filter}"
            );
        }
    }
    for literal in [
        "2025-01-01",
        "2025-01-01T24:00:01Z",
        "2025-01-01T24:00:00.5Z",
        "2025-01-01T12:00:00.Z",
        "2025-01-01T12:00:00.0.0Z",
        "2025.5-01-01T12:00:00Z",
        "12:00",
    ] {
        let filter = format!("{EXT}:at eq \"{literal}\"");
        assert_eq!(
            outcome(eval(&scim, &filter, &extended("at", None)))?,
            None,
            "{literal}"
        );
    }

    let resources = [
        ("next day", "2025-01-02T02:00:01Z"),
        ("local", local),
        ("before", "2025-01-01T11:00:00Z"),
        ("after", "2025-01-01T13:00:00Z"),
    ]
    .map(|(id, at)| {
        let mut resource = extended("at", Some(json!(at)));
        resource["id"] = json!(id);
        resource
    });
    assert_eq!(
        sorted_ids(&scim, &format!("{EXT}:at"), resources.to_vec())?,
        ["before", "local", "after", "next day"]
    );
    Ok(())
}

#[test]
fn filtered_patch_selects_stored_items_by_the_same_rule() -> TestResult {
    let scim = Scim::default();
    let untyped = &json!({"value": "a"});
    let work = &json!({"value": "b", "type": "work"});
    let primary = &json!({"value": "c", "type": "home", "primary": true});
    let emails = [untyped, work, primary];
    for (filter, kept) in [
        (r#"type ne "work""#, vec![work]),
        (r#"type pr and type ne "work""#, vec![untyped, work]),
        ("type eq null", vec![work, primary]),
        ("primary eq false", vec![primary]),
        ("not(primary eq true)", vec![primary]),
    ] {
        let patch = scim.patch(
            json!({
                "schemas": [PATCH_OP_SCHEMA],
                "Operations": [{"op": "remove", "path": format!("emails[{filter}]")}],
            })
            .to_string(),
        )?;
        let user = |emails: Vec<&Value>| json!({"schemas": [CORE_USER_SCHEMA], "userName": "ada", "emails": emails});
        let mut with_registry = user(emails.to_vec());
        patch.apply(&mut with_registry)?;
        assert_eq!(with_registry, user(kept.clone()), "{filter}");

        let null = Value::Null;
        let with_null = |emails: &[&Value]| user([&[&null], emails].concat());
        let mut without_registry = with_null(&emails);
        schema_free::apply_patch(&patch, &mut without_registry)?;
        assert_eq!(without_registry, with_null(&kept), "schema-free: {filter}");
    }
    Ok(())
}

#[test]
fn schema_free_patch_keeps_members_that_differ_in_case() -> TestResult {
    let patch = Scim::default().patch(
        json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [{"op": "remove", "path": r#"members[type eq null and value eq "a"]"#}],
        })
        .to_string(),
    )?;
    let group = |members: Value| json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "g", "members": members});
    let mut resource = group(json!([{"value": "a"}, {"value": "A"}, {"value": "B"}]));
    schema_free::apply_patch(&patch, &mut resource)?;
    assert_eq!(resource, group(json!([{"value": "A"}, {"value": "B"}])));
    Ok(())
}

#[test]
fn a_stored_value_of_the_wrong_type_is_a_server_fault() -> TestResult {
    let scim = scim()?;
    let corrupt_item = user(json!({"emails": ["legacy", {"type": "work"}]}));
    let corrupt_date = extended("at", Some(json!("not a date")));
    for (filter, resource) in [
        (r#"emails[type ne "work"]"#.to_owned(), &corrupt_item),
        (format!("{EXT}:at ne null"), &corrupt_date),
        (format!("{EXT}:at eq null"), &corrupt_date),
    ] {
        let error = eval(&scim, &filter, resource).err().ok_or("no error")?;
        assert_eq!(error.status().as_u16(), 500, "{filter}");
        assert_eq!(error.scim_type(), None, "{filter}");
    }

    assert!(!eval(&scim, r#"emails.type ne "work""#, &corrupt_item)?);
    let list_in_singular = user(json!({"id": "a", "emails": [{"value": ["a"]}]}));
    assert!(sorted_ids(&scim, "emails.value", vec![list_in_singular.clone()]).is_err());
    assert!(eval(&scim, r#"emails.value eq "a""#, &list_in_singular).is_err());

    let patch = scim.patch(
        json!({
            "schemas": [PATCH_OP_SCHEMA],
            "Operations": [{"op": "remove", "path": r#"emails[type ne "work"]"#}],
        })
        .to_string(),
    )?;
    let mut resource = corrupt_item.clone();
    assert!(patch.apply(&mut resource).is_err());
    assert_eq!(resource, corrupt_item);
    Ok(())
}

#[test]
fn a_list_inside_a_singular_attribute_sorts_like_any_list() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(EXT)
            .schema_attribute(
                SchemaAttribute::builder("profile", AttributeType::Complex)
                    .sub_attribute(
                        SchemaAttribute::builder("tags", AttributeType::String)
                            .multi_valued(true)
                            .build(),
                    )
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let mut resources = [
        ("null", json!(null)),
        ("empty", json!([])),
        ("nulls", json!([null])),
        ("b", json!([null, "b"])),
        ("a", json!(["a"])),
    ]
    .map(|(id, tags)| {
        let mut resource = extended("profile", Some(json!({ "tags": tags })));
        resource["id"] = json!(id);
        resource
    })
    .to_vec();
    let path = format!("{EXT}:profile.tags");
    let expected = ["a", "b", "null", "empty", "nulls"];
    assert_eq!(sorted_ids(&scim, &path, resources.clone())?, expected);
    schema_free::sort(&mut resources, &SortSpec::new(&path, SortOrder::Ascending)?)?;
    assert_eq!(ids(&resources), expected, "schema-free");
    Ok(())
}
