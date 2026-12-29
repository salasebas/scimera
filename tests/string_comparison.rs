use std::error::Error;

use proptest::prelude::*;
use scimera::v2::{
    schema_free, AttributeType, CompareOp, Filter, QueryFieldMapping, Schema, SchemaAttribute,
    SchemaRegistry, Scim, ScimError, ScimPath, ScimType, ScimValue, SortOrder, SortSpec,
    CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, PATCH_OP_SCHEMA,
    RESOURCE_TYPE_SCHEMA, SERVICE_PROVIDER_CONFIG_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn Error>>;

const BADGE: &str = "urn:example:params:scim:schemas:extension:badge:2.0:User";
const DEVICE: &str = "urn:example:params:scim:schemas:2.0:Device";

const EQUIVALENT_USER_NAMES: [(&str, &str); 3] = [
    ("JOSÉ", "josé"),
    ("jose\u{301}", "jos\u{E9}"),
    ("\u{FF41}\u{FF44}\u{FF41}", "ada"),
];

const OPERATORS: [CompareOp; 9] = [
    CompareOp::Eq,
    CompareOp::Ne,
    CompareOp::Co,
    CompareOp::Sw,
    CompareOp::Ew,
    CompareOp::Gt,
    CompareOp::Ge,
    CompareOp::Lt,
    CompareOp::Le,
];

fn user(user_name: &str) -> Value {
    json!({"schemas": [CORE_USER_SCHEMA], "userName": user_name})
}

fn compare(path: &str, op: CompareOp, value: &str) -> Result<Filter, ScimError> {
    Ok(Filter::Compare {
        path: ScimPath::parse(path)?,
        op,
        value: ScimValue::String(value.to_owned()),
    })
}

fn scim() -> Result<Scim, ScimError> {
    let name = || SchemaAttribute::builder("userName", AttributeType::String).build();
    let code = SchemaAttribute::builder("code", AttributeType::String)
        .case_exact(true)
        .build();
    let cost_center = SchemaAttribute::builder("cost$center", AttributeType::String).build();
    let mut registry = SchemaRegistry::scim_v2();
    let badge = Schema::builder(BADGE)
        .schema_attribute(name())
        .schema_attribute(code)
        .schema_attribute(cost_center)
        .build()?;
    registry.register_optional_extension(CORE_USER_SCHEMA, badge)?;
    registry.register_schema(Schema::builder(DEVICE).schema_attribute(name()).build()?)?;
    Ok(Scim::new(registry))
}

#[test]
fn equivalent_user_names_match_in_filters() -> TestResult {
    let scim = Scim::default();
    for (left, right) in EQUIVALENT_USER_NAMES {
        for (stored, literal) in [(left, right), (right, left)] {
            let resource = user(stored);
            let qualified = format!("{CORE_USER_SCHEMA}:userName");
            for path in ["userName", "USERNAME", &qualified] {
                for op in OPERATORS {
                    let filter = compare(path, op, literal)?;
                    let expected = !matches!(op, CompareOp::Ne | CompareOp::Gt | CompareOp::Lt);
                    assert_eq!(scim.matches(&filter, &resource)?, expected, "{filter}");
                    assert_eq!(
                        schema_free::matches(&filter, &resource)?,
                        expected,
                        "schema-free: {filter}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn equivalent_user_names_tie_when_sorted() -> TestResult {
    let scim = Scim::default();
    let spec = SortSpec::new("userName", SortOrder::Ascending)?;
    for (left, right) in EQUIVALENT_USER_NAMES {
        for pair in [[left, right], [right, left]] {
            let resources = pair.map(user).to_vec();
            let sorted = scim
                .query([("sortBy", "userName")])?
                .select(resources.clone())?;
            assert_eq!(sorted, resources, "a tie keeps the input order");
            let mut sorted = resources.clone();
            schema_free::sort(&mut sorted, &spec)?;
            assert_eq!(
                sorted, resources,
                "schema-free: a tie keeps the input order"
            );
        }
    }
    Ok(())
}

#[test]
fn a_query_mapping_produces_the_stored_key() -> TestResult {
    let scim = Scim::default();
    let path = ScimPath::parse("userName")?;
    let mapping = [QueryFieldMapping::new("userName", "user_name_key")?
        .comparison_keys(&scim, CORE_USER_SCHEMA)?];
    for (left, right) in EQUIVALENT_USER_NAMES {
        for (stored, literal) in [(left, right), (right, left)] {
            let mapped = compare("userName", CompareOp::Eq, literal)?
                .compile_mapped_filter(&mapping)?
                .ok_or("expected a mapped filter")?;
            let stored = scim.comparison_key(CORE_USER_SCHEMA, &path, stored)?;
            assert_eq!(mapped.value, ScimValue::String(stored.into_owned()));
        }
    }
    Ok(())
}

#[test]
fn a_query_mapping_refuses_attributes_without_a_key() -> TestResult {
    let scim = Scim::default();
    for path in ["password", "active", "emails", "unknown"] {
        let error = QueryFieldMapping::new(path, "field")?
            .comparison_keys(&scim, CORE_USER_SCHEMA)
            .err()
            .ok_or("the attribute has no key")?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter), "{path}");
    }
    Ok(())
}

#[test]
fn passwords_that_differ_in_case_stay_different() -> TestResult {
    let mut resource = user("ada");
    resource["password"] = json!("Sécret");
    for (literal, equal) in [("sécret", false), ("Sécret", true), ("Se\u{301}cret", true)] {
        let filter = compare("password", CompareOp::Eq, literal)?;
        assert_eq!(Scim::default().matches(&filter, &resource)?, equal);
        assert_eq!(schema_free::matches(&filter, &resource)?, equal);
    }
    Ok(())
}

#[test]
fn case_exact_values_are_composed_but_not_folded() -> TestResult {
    let scim = scim()?;
    let mut resource = user("ada");
    resource["externalId"] = json!("É1");
    resource[BADGE] = json!({"code": "É1"});
    for path in ["externalId", &format!("{BADGE}:code")] {
        for (literal, equal) in [("É1", true), ("E\u{301}1", true), ("é1", false)] {
            let filter = compare(path, CompareOp::Eq, literal)?;
            assert_eq!(scim.matches(&filter, &resource)?, equal, "{filter}");
        }
    }
    Ok(())
}

#[test]
fn only_the_user_name_of_a_user_follows_the_username_profile() -> TestResult {
    let scim = scim()?;
    let fullwidth = "\u{FF41}\u{FF44}\u{FF41}";
    let mut extended = user("ada");
    extended[BADGE] = json!({"userName": "ada"});
    let device = json!({"schemas": [DEVICE], "userName": "ada"});
    let extension_path = format!("{BADGE}:userName");
    for (path, resource, equal) in [
        ("userName", &extended, true),
        (extension_path.as_str(), &extended, false),
        ("userName", &device, false),
    ] {
        let filter = compare(path, CompareOp::Eq, fullwidth)?;
        assert_eq!(scim.matches(&filter, resource)?, equal, "{filter}");
        let ascii = compare(path, CompareOp::Eq, "ADA")?;
        assert!(scim.matches(&ascii, resource)?, "{ascii}");
    }
    Ok(())
}

#[test]
fn schema_free_follows_the_declared_schemas() -> TestResult {
    let fullwidth = compare("userName", CompareOp::Eq, "\u{FF41}\u{FF44}\u{FF41}")?;
    for (resource, equal) in [
        (
            json!({"schemas": [CORE_USER_SCHEMA, BADGE], "userName": "ada"}),
            true,
        ),
        (json!({"userName": "ada"}), true),
        (json!({"schemas": [], "userName": "ada"}), true),
        (json!({"schemas": [DEVICE], "userName": "ada"}), false),
    ] {
        assert_eq!(
            schema_free::matches(&fullwidth, &resource)?,
            equal,
            "{resource}"
        );
    }
    Ok(())
}

#[test]
fn sorting_uses_the_username_profile_only_for_users() -> TestResult {
    let scim = scim()?;
    for (schema, fullwidth_first) in [(CORE_USER_SCHEMA, true), (DEVICE, false)] {
        let named = |name: &str| json!({"schemas": [schema], "userName": name});
        let (z, fullwidth) = (named("z"), named("\u{FF41}da"));
        let mut expected = vec![z.clone(), fullwidth.clone()];
        if fullwidth_first {
            expected.reverse();
        }
        let resources = vec![z, fullwidth];
        let sorted = scim
            .query([("sortBy", "userName")])?
            .select(resources.clone())?;
        assert_eq!(sorted, expected, "{schema}");
        let mut sorted = resources;
        schema_free::sort(
            &mut sorted,
            &SortSpec::new("userName", SortOrder::Ascending)?,
        )?;
        assert_eq!(sorted, expected, "schema-free: {schema}");
    }
    Ok(())
}

#[test]
fn schema_free_references_and_binary_values_stay_unchanged() -> TestResult {
    let scim = Scim::default();
    let mut checked = 0;
    for id in [
        CORE_USER_SCHEMA,
        CORE_GROUP_SCHEMA,
        RESOURCE_TYPE_SCHEMA,
        SERVICE_PROVIDER_CONFIG_SCHEMA,
    ] {
        let schema = scim.registry().get(id).ok_or("missing standard schema")?;
        for attribute in &schema.attributes {
            let parts = std::iter::once((attribute, None)).chain(
                attribute
                    .sub_attributes
                    .iter()
                    .map(|part| (part, Some(&part.name))),
            );
            for (part, sub_name) in parts {
                let is_opaque = matches!(
                    part.attribute_type,
                    AttributeType::Reference | AttributeType::Binary
                );
                if !is_opaque {
                    continue;
                }
                checked += 1;
                let (path, stored) = match sub_name {
                    Some(name) => (format!("{}.{name}", attribute.name), json!({name: "é"})),
                    None => (attribute.name.clone(), json!("é")),
                };
                let stored = if attribute.multi_valued {
                    json!([stored])
                } else {
                    stored
                };
                let resource = json!({"schemas": [id], &attribute.name: stored});
                for (literal, equal) in [("é", true), ("e\u{301}", false), ("É", false)] {
                    let filter = compare(&path, CompareOp::Eq, literal)?;
                    assert_eq!(schema_free::matches(&filter, &resource)?, equal, "{filter}");
                }
            }
        }
    }
    assert!(checked >= 13, "{checked}");
    Ok(())
}

#[test]
fn a_password_has_no_query_key_whatever_its_type() -> TestResult {
    for attribute_type in [
        AttributeType::String,
        AttributeType::Binary,
        AttributeType::Reference,
    ] {
        let mut registry = SchemaRegistry::scim_v2();
        let password = SchemaAttribute::builder("password", attribute_type).build();
        registry.register_schema(
            Schema::builder(CORE_USER_SCHEMA)
                .schema_attribute(password)
                .build()?,
        )?;
        let mapping = QueryFieldMapping::new("password", "password_hash")?;
        assert!(
            mapping
                .comparison_keys(&Scim::new(registry), CORE_USER_SCHEMA)
                .is_err(),
            "{attribute_type:?}"
        );
    }
    Ok(())
}

#[test]
fn schema_free_prepares_a_password_only_for_users() -> TestResult {
    let filter = compare("password", CompareOp::Eq, "a b")?;
    for (schema, equal) in [(CORE_USER_SCHEMA, true), (DEVICE, false)] {
        let resource = json!({"schemas": [schema], "password": "a\u{A0}b"});
        assert_eq!(schema_free::matches(&filter, &resource)?, equal, "{schema}");
    }
    let folded = compare("password", CompareOp::Eq, "SECRET")?;
    let resource = json!({"schemas": [DEVICE], "password": "secret"});
    assert!(!schema_free::matches(&folded, &resource)?);
    Ok(())
}

#[test]
fn names_with_a_dollar_sign_follow_the_type_of_their_attribute() -> TestResult {
    let scim = scim()?;
    let manager = format!("{ENTERPRISE_USER_SCHEMA}:manager.$ref");
    let cost_center = format!("{BADGE}:cost$center");
    for (schema, path, resource, folds_case) in [
        (
            CORE_GROUP_SCHEMA,
            "members.$ref",
            json!({"schemas": [CORE_GROUP_SCHEMA], "members": [{"$ref": "É"}]}),
            false,
        ),
        (
            ENTERPRISE_USER_SCHEMA,
            &manager,
            json!({
                "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
                ENTERPRISE_USER_SCHEMA: {"manager": {"$ref": "É"}},
            }),
            false,
        ),
        (
            BADGE,
            &cost_center,
            json!({"schemas": [CORE_USER_SCHEMA, BADGE], BADGE: {"cost$center": "É"}}),
            true,
        ),
    ] {
        let mapping = [QueryFieldMapping::new(path, "key")?.comparison_keys(&scim, schema)?];
        let stored = scim.comparison_key(schema, &ScimPath::parse(path)?, "É")?;
        for (literal, equal) in [("É", true), ("é", folds_case), ("E\u{301}", folds_case)] {
            let filter = compare(path, CompareOp::Eq, literal)?;
            let mapped = filter
                .compile_mapped_filter(&mapping)?
                .ok_or("expected a mapped filter")?;
            assert_eq!(
                mapped.value == ScimValue::String(stored.to_string()),
                equal,
                "mapped: {filter}"
            );
            assert_eq!(scim.matches(&filter, &resource)?, equal, "{filter}");
            assert_eq!(
                schema_free::matches(&filter, &resource)?,
                equal,
                "schema-free: {filter}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_prohibited_code_point_never_equals_an_accepted_name() -> TestResult {
    let scim = Scim::default();
    for (rejected, accepted) in [("\u{212A}athy", "kathy"), ("ada\u{200B}", "ada")] {
        for (stored, literal) in [(rejected, accepted), (accepted, rejected)] {
            let resource = user(stored);
            let equal = compare("userName", CompareOp::Eq, literal)?;
            assert!(!scim.matches(&equal, &resource)?, "{equal}");
            assert!(scim.matches(&Filter::Not(Box::new(equal)), &resource)?);
            let itself = compare("userName", CompareOp::Eq, stored)?;
            assert!(scim.matches(&itself, &resource)?, "{itself}");
        }
    }
    Ok(())
}

#[test]
fn names_sort_by_the_code_points_of_their_keys() -> TestResult {
    let resources = ["\u{E9}va", "Zoe", "\u{FF41}da", "BOB"].map(user).to_vec();
    let sorted = Scim::default()
        .query([("sortBy", "userName")])?
        .select(resources)?;
    assert_eq!(sorted, ["\u{FF41}da", "BOB", "Zoe", "\u{E9}va"].map(user));
    Ok(())
}

fn patched(scim: &Scim, resource: &Value, operation: Value) -> Result<Value, ScimError> {
    let patch =
        scim.patch(json!({"schemas": [PATCH_OP_SCHEMA], "Operations": [operation]}).to_string())?;
    let mut resource = resource.clone();
    patch.apply(&mut resource)?;
    Ok(resource)
}

#[test]
fn a_filtered_patch_selects_only_equivalent_emails() -> TestResult {
    let scim = Scim::default();
    let with_emails = |emails: Value| {
        let mut user = user("ada");
        user["emails"] = emails;
        user
    };
    let composed = json!({"value": "JOSÉ@example.com"});
    let decomposed = json!({"value": "jose\u{301}@example.com"});
    let others = [
        json!({"value": "jose@example.com"}),
        json!({"value": "\u{FF4A}osé@example.com"}),
        json!({"value": "strasse@example.com"}),
        json!({"value": "straße@example.com"}),
    ];
    let mut emails = others.to_vec();
    emails.insert(1, composed.clone());
    emails.push(decomposed.clone());
    let stored = with_emails(json!(emails));
    let path = r#"emails[value eq "josé@example.com"]"#;

    let removed = patched(&scim, &stored, json!({"op": "remove", "path": path}))?;
    assert_eq!(removed, with_emails(json!(others)));

    let replaced = patched(
        &scim,
        &stored,
        json!({"op": "replace", "path": format!("{path}.type"), "value": "work"}),
    )?;
    for email in &mut emails {
        if *email == composed || *email == decomposed {
            email["type"] = json!("work");
        }
    }
    assert_eq!(replaced, with_emails(json!(emails)));
    Ok(())
}

#[test]
fn a_filtered_patch_keeps_members_and_photos_that_differ() -> TestResult {
    let scim = Scim::default();
    let group = |members: Value| json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "g", "members": members});
    let stored = group(json!([{"value": "É1"}, {"value": "é1"}, {"value": "E1"}]));
    assert_eq!(
        patched(
            &scim,
            &stored,
            json!({"op": "remove", "path": r#"members[value eq "é1"]"#})
        )?,
        group(json!([{"value": "É1"}, {"value": "E1"}]))
    );

    let photo = |name: &str| json!({"value": format!("https://example.com/{name}")});
    let with_photos = |photos: Value| {
        let mut user = user("ada");
        user["photos"] = photos;
        user
    };
    let stored = with_photos(json!([
        photo("%C3%89"),
        photo("%c3%89"),
        photo("a"),
        photo("A")
    ]));
    assert_eq!(
        patched(
            &scim,
            &stored,
            json!({"op": "remove", "path": "photos[value eq \"https://example.com/%c3%89\" or value eq \"https://example.com/A\"]"})
        )?,
        with_photos(json!([photo("%C3%89"), photo("a")]))
    );
    Ok(())
}

#[test]
fn adding_and_removing_a_member_agree_on_its_identity() -> TestResult {
    let scim = Scim::default();
    let group = |members: Value| json!({"schemas": [CORE_GROUP_SCHEMA], "displayName": "g", "members": members});
    let stored = group(json!([{"value": "É1", "display": "first"}]));
    for (value, added) in [("E\u{301}1", false), ("é1", true)] {
        let member = json!({"value": value, "display": "second"});
        let operation = json!({"op": "add", "path": "members", "value": [member]});
        let expected = if added {
            group(json!([{"value": "É1", "display": "first"}, member]))
        } else {
            stored.clone()
        };
        assert_eq!(patched(&scim, &stored, operation)?, expected, "{value}");
    }
    Ok(())
}

#[test]
fn an_add_skips_only_an_equivalent_value() -> TestResult {
    let scim = Scim::default();
    let mut stored = user("ada");
    stored["emails"] = json!([{"value": "josé@example.com"}]);
    for (value, added) in [
        ("JOSÉ@example.com", false),
        ("jose\u{301}@example.com", false),
        ("jose@example.com", true),
        ("\u{FF4A}osé@example.com", true),
    ] {
        let operation = json!({"op": "add", "path": "emails", "value": [{"value": value}]});
        let emails = patched(&scim, &stored, operation)?["emails"].clone();
        let mut expected = vec![json!({"value": "josé@example.com"})];
        if added {
            expected.push(json!({"value": value}));
        }
        assert_eq!(emails, json!(expected), "{value}");
    }
    Ok(())
}

#[test]
fn a_schema_free_add_keeps_every_different_text() -> TestResult {
    for (list, stored, incoming) in [
        (
            "photos",
            "https://example.org/é.png",
            "https://example.org/e\u{301}.png",
        ),
        ("emails", "josé@example.com", "jose\u{301}@example.com"),
    ] {
        let user = |items: Value| json!({"schemas": [CORE_USER_SCHEMA], list: items});
        let patch = Scim::default().patch(
            json!({
                "schemas": [PATCH_OP_SCHEMA],
                "Operations": [{"op": "add", "path": list, "value": [{"value": incoming}]}],
            })
            .to_string(),
        )?;
        let mut resource = user(json!([{"value": stored}]));
        schema_free::apply_patch(&patch, &mut resource)?;
        assert_eq!(
            resource,
            user(json!([{"value": stored}, {"value": incoming}])),
            "{list}"
        );
    }
    Ok(())
}

fn text() -> impl Strategy<Value = String> {
    let tricky = "aAkKsS \u{B7}\u{DF}\u{E9}\u{C9}\u{301}\u{3A3}\u{3C2}\u{3C3}\u{1E9E}\u{200B}\
        \u{212A}\u{3000}\u{5D0}\u{FF21}\u{FF41}\u{1F914}";
    proptest::collection::vec(
        proptest::sample::select(tricky.chars().collect::<Vec<_>>()),
        1..4,
    )
    .prop_map(String::from_iter)
}

fn store_matches(stored: &str, op: CompareOp, literal: &str) -> bool {
    match op {
        CompareOp::Eq => stored == literal,
        CompareOp::Ne => stored != literal,
        CompareOp::Co => stored.contains(literal),
        CompareOp::Sw => stored.starts_with(literal),
        CompareOp::Ew => stored.ends_with(literal),
        CompareOp::Gt => stored > literal,
        CompareOp::Ge => stored >= literal,
        CompareOp::Lt => stored < literal,
        CompareOp::Le => stored <= literal,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1_000))]

    #[test]
    fn filters_sorting_and_stores_agree(left in text(), right in text()) {
        let scim = Scim::default();
        for name in ["userName", "displayName", "externalId", "profileUrl"] {
            let path = ScimPath::parse(name)?;
            let resource = |value: &str| {
                let mut resource = user("ada");
                resource[name] = json!(value);
                resource
            };
            let stored = scim.comparison_key(CORE_USER_SCHEMA, &path, &left)?;
            let mapping = [QueryFieldMapping::new(name, name)?
                .operators(OPERATORS)
                .comparison_keys(&scim, CORE_USER_SCHEMA)?];
            for op in OPERATORS {
                if name == "profileUrl" && matches!(op, CompareOp::Gt | CompareOp::Ge | CompareOp::Lt | CompareOp::Le) {
                    continue;
                }
                let filter = compare(name, op, &right)?;
                let mapped = filter.compile_mapped_filter(&mapping)?.map(|mapped| mapped.value);
                let Some(ScimValue::String(literal)) = mapped else {
                    return Err(TestCaseError::fail("expected a mapped string"));
                };
                let expected = store_matches(&stored, op, &literal);
                prop_assert_eq!(scim.matches(&filter, &resource(&left))?, expected, "{}", &filter);
                prop_assert_eq!(schema_free::matches(&filter, &resource(&left))?, expected, "schema-free: {}", &filter);
            }
            let sorted = scim
                .query([("sortBy", name)])?
                .select(vec![resource(&left), resource(&right)])?;
            let right_first = scim.comparison_key(CORE_USER_SCHEMA, &path, &right)? < stored;
            prop_assert_eq!(&sorted[0], &resource(if right_first { &right } else { &left }));
        }
    }
}
