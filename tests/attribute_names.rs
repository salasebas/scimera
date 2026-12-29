use scimera::v2::{
    schema_free, AttributeType, Filter, PatchPath, Projection, ResourceOperation, ResourceType,
    Returned, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimPath, ScimStatus,
    ScimType, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;
type ParsePath<'a> = &'a dyn Fn(&str) -> Result<(), ScimError>;

const COST: &str = "urn:example:params:scim:schemas:extension:cost:2.0:User";
const COST_URL: &str = "https://example.com/schemas/cost";

fn attribute(name: &str, returned: Returned) -> SchemaAttribute {
    SchemaAttribute::builder(name, AttributeType::String)
        .returned(returned)
        .build()
}

fn complex(name: &str, sub_attributes: Vec<SchemaAttribute>) -> SchemaAttribute {
    sub_attributes
        .into_iter()
        .fold(
            SchemaAttribute::builder(name, AttributeType::Complex),
            |parent, sub_attribute| parent.sub_attribute(sub_attribute),
        )
        .build()
}

fn schema(urn: &str, attributes: Vec<SchemaAttribute>) -> Result<Schema, ScimError> {
    attributes
        .into_iter()
        .fold(Schema::builder(urn), |schema, attribute| {
            schema.schema_attribute(attribute)
        })
        .build()
}

fn extension_scim(urn: &str, attributes: Vec<SchemaAttribute>) -> Result<Scim, ScimError> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(CORE_USER_SCHEMA, schema(urn, attributes)?)?;
    Ok(Scim::new(registry))
}

fn custom_type_scim(urn: &str, custom: Vec<SchemaAttribute>) -> Result<Scim, ScimError> {
    let schemas = SchemaAttribute::builder("schemas", AttributeType::String)
        .multi_valued(true)
        .build();
    let mut attributes = vec![schemas, attribute("id", Returned::Always)];
    attributes.extend(custom);
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(schema(urn, attributes)?)?;
    let mut resource_type = ResourceType::user();
    resource_type.schema = urn.to_owned();
    resource_type.schema_extensions.clear();
    registry.register_resource_type(resource_type)?;
    Ok(Scim::new(registry))
}

fn user_with(urn: &str, extension: Value) -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, urn],
        "id": "2819c223",
        "userName": "ada",
        urn: extension
    })
}

fn group() -> Value {
    json!({
        "schemas": [CORE_GROUP_SCHEMA],
        "id": "grp-1",
        "displayName": "Tour Guides",
        "members": [
            {"value": "2", "$ref": "https://example.com/v2/Users/2"},
            {"value": "1", "$ref": "https://example.com/v2/Users/1"}
        ]
    })
}

fn failure<T>(result: Result<T, ScimError>) -> Result<ScimError, Box<dyn std::error::Error>> {
    result.err().ok_or_else(|| "expected an error".into())
}

#[test]
fn a_strictly_valid_resource_projects_without_selectors() -> TestResult {
    let nested = complex(
        "outer",
        vec![complex("middle", vec![attribute("leaf", Returned::Always)])],
    );
    for (urn, attributes, extension) in [
        (
            COST,
            vec![attribute("cost$center", Returned::Always)],
            json!({"cost$center": "42"}),
        ),
        (
            COST,
            vec![complex("owner", vec![attribute("$ref", Returned::Always)])],
            json!({"owner": {"$ref": "../Users/1"}}),
        ),
        (
            COST,
            vec![attribute("$id", Returned::Default)],
            json!({"$id": "42"}),
        ),
        (
            COST,
            vec![nested],
            json!({"outer": {"middle": {"leaf": "42"}}}),
        ),
        (
            COST_URL,
            vec![attribute("center", Returned::Always)],
            json!({"center": "42"}),
        ),
    ] {
        let case = format!("{urn} {extension}");
        let scim = extension_scim(urn, attributes)?;
        let user = user_with(urn, extension);
        scim.validate(&user, ResourceOperation::Response)?;

        let body = scim
            .project(&user, &Projection::default())
            .map_err(|error| format!("{case}: {error}"))?;
        assert_eq!(body, user, "{case}");
        scim.validate_response(&body, &Projection::default())?;
    }
    Ok(())
}

#[test]
fn a_request_only_attribute_stays_hidden_whatever_its_name() -> TestResult {
    for (urn, name) in [(COST, "cost$center"), (COST, "$id"), (COST_URL, "center")] {
        let scim = extension_scim(
            urn,
            vec![
                SchemaAttribute::builder(name, AttributeType::String)
                    .returned(Returned::Request)
                    .required(true)
                    .build(),
                attribute("site", Returned::Default),
            ],
        )?;
        let user = user_with(urn, json!({name: "42", "site": "MAD"}));

        let body = scim.project(&user, &Projection::default())?;
        assert_eq!(body, user_with(urn, json!({"site": "MAD"})), "{urn} {name}");
        scim.validate_response(&body, &Projection::default())?;

        let written = Projection::default().for_write(&user)?;
        assert_eq!(scim.project(&user, &written)?, user, "{urn} {name}");
    }
    Ok(())
}

#[test]
fn undeclared_extension_data_is_a_server_fault() -> TestResult {
    let registered = |urn| extension_scim(urn, vec![attribute("center", Returned::Request)]);
    for (urn, scim) in [
        (COST, registered(COST)?),
        (COST_URL, registered(COST_URL)?),
        ("cost/v1", registered("cost/v1")?),
        (COST_URL, Scim::default()),
    ] {
        let mut user = user_with(urn, json!({"center": "42"}));
        user["schemas"] = json!([CORE_USER_SCHEMA]);

        let error = failure(scim.project(&user, &Projection::default()))?;
        assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR, "{urn}");
    }
    Ok(())
}

#[test]
fn a_base_attribute_named_like_its_schema_keeps_its_returned_rule() -> TestResult {
    let badge = json!({"schemas": ["badge"], "id": "1", "badge": {"code": "B"}});
    for (returned, expected) in [
        (Returned::Request, json!({"schemas": ["badge"], "id": "1"})),
        (Returned::Default, badge.clone()),
    ] {
        let mut custom = complex("badge", vec![attribute("code", Returned::Default)]);
        custom.returned = returned;
        let scim = custom_type_scim("badge", vec![custom, attribute("code", Returned::Request)])?;
        scim.validate(&badge, ResourceOperation::Response)?;

        let body = scim.project(&badge, &Projection::default())?;
        assert_eq!(body, expected, "{returned:?}");
    }
    Ok(())
}

#[test]
fn a_base_attribute_with_a_colon_is_not_undeclared_extension_data() -> TestResult {
    let scim = custom_type_scim(COST, vec![attribute("cost:center", Returned::Default)])?;
    let badge = json!({"schemas": [COST], "id": "1", "cost:center": "42"});
    scim.validate(&badge, ResourceOperation::Response)?;

    assert_eq!(scim.project(&badge, &Projection::default())?, badge);
    Ok(())
}

#[test]
fn an_extension_named_like_its_attribute_keeps_every_returned_rule() -> TestResult {
    let scim = extension_scim(
        "cost$center",
        vec![
            attribute("cost$center", Returned::Default),
            attribute("code", Returned::Request),
        ],
    )?;
    let user = user_with("cost$center", json!({"cost$center": "42", "code": "A"}));
    scim.validate(&user, ResourceOperation::Response)?;

    let body = scim.project(&user, &Projection::default())?;
    assert_eq!(body, user_with("cost$center", json!({"cost$center": "42"})));
    Ok(())
}

#[test]
fn an_extension_attribute_does_not_declare_another_extension() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    for (urn, attribute) in [
        (COST, attribute(COST_URL, Returned::Default)),
        (COST_URL, attribute("center", Returned::Request)),
    ] {
        registry.register_optional_extension(CORE_USER_SCHEMA, schema(urn, vec![attribute])?)?;
    }
    let mut user = user_with(COST, json!({COST_URL: "42"}));
    user[COST_URL] = json!({"center": "42"});

    let error = failure(Scim::new(registry).project(&user, &Projection::default()))?;
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    Ok(())
}

#[test]
fn a_base_attribute_named_like_an_extension_keeps_both_returned_rules() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    let mut user_schema = registry
        .get(CORE_USER_SCHEMA)
        .ok_or("the User schema is registered")?
        .clone();
    user_schema.attributes.push(complex(
        COST_URL,
        vec![
            attribute("center", Returned::Default),
            attribute("code", Returned::Request),
            attribute("site", Returned::Default),
        ],
    ));
    registry.register_schema(user_schema)?;
    let extension = ["center", "code", "site"]
        .into_iter()
        .zip([Returned::Request, Returned::Default, Returned::Default])
        .map(|(name, returned)| attribute(name, returned))
        .collect();
    registry.register_optional_extension(CORE_USER_SCHEMA, schema(COST_URL, extension)?)?;
    let scim = Scim::new(registry);
    let user = user_with(
        COST_URL,
        json!({"center": "42", "code": "A", "site": "MAD"}),
    );
    scim.validate(&user, ResourceOperation::Response)?;

    let body = scim.project(&user, &Projection::default())?;
    assert_eq!(body, user_with(COST_URL, json!({"site": "MAD"})));
    Ok(())
}

#[test]
fn a_common_attribute_of_a_discovery_document_is_not_extension_data() -> TestResult {
    let resource_type = json!({
        "schemas": [RESOURCE_TYPE_SCHEMA],
        "id": "User",
        "externalId": "A",
        "name": "User",
        "endpoint": "/Users",
        "schema": CORE_USER_SCHEMA,
        "meta": {"resourceType": "ResourceType"}
    });
    for id in ["externalId", "meta"] {
        let scim = extension_scim(id, vec![attribute("code", Returned::Request)])?;
        scim.validate(&resource_type, ResourceOperation::Response)?;

        let body = scim.project(&resource_type, &Projection::default())?;
        assert_eq!(body, resource_type, "{id}");
    }
    Ok(())
}

#[test]
fn projection_selects_and_excludes_ref() -> TestResult {
    let scim = Scim::default();
    let group = group();
    for (selector, members) in [
        (
            "attributes",
            json!([
                {"$ref": "https://example.com/v2/Users/2"},
                {"$ref": "https://example.com/v2/Users/1"}
            ]),
        ),
        (
            "excludedAttributes",
            json!([{"value": "2"}, {"value": "1"}]),
        ),
    ] {
        let projection = scim.projection([(selector, "members.$ref")])?;
        let body = scim.project(&group, &projection)?;
        assert_eq!(body["members"], members, "{selector}");
        let body = schema_free::project(&group, &projection)?;
        assert_eq!(body["members"], members, "schema-free {selector}");
    }
    Ok(())
}

#[test]
fn filter_compares_ref() -> TestResult {
    let scim = Scim::default();
    let group = group();
    for (text, expected) in [
        (r#"members.$ref eq "https://example.com/v2/Users/1""#, true),
        (r#"members[$ref ew "/Users/1" and value eq "1"]"#, true),
        (r#"members[$ref ew "/Users/1" and value eq "2"]"#, false),
        ("members.$ref pr", true),
        (r#"members.$ref eq "https://example.com/v2/Users/3""#, false),
    ] {
        let filter = scim.filter(text)?;
        assert_eq!(filter.to_string(), text);
        assert_eq!(scim.matches(&filter, &group)?, expected, "{text}");
        assert_eq!(schema_free::matches(&filter, &group)?, expected, "{text}");
    }
    Ok(())
}

#[test]
fn sort_orders_by_ref() -> TestResult {
    let user = |id: &str, manager: &str| {
        json!({
            "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
            "id": id,
            "userName": id,
            ENTERPRISE_USER_SCHEMA: {"manager": {"$ref": manager}}
        })
    };
    let sort_by = format!("{ENTERPRISE_USER_SCHEMA}:manager.$ref");
    let sorted = Scim::default()
        .query([("sortBy", sort_by.as_str())])?
        .select(vec![user("b", "../Users/2"), user("a", "../Users/1")])?;

    let ids: Vec<_> = sorted.iter().map(|user| &user["id"]).collect();
    assert_eq!(ids, ["a", "b"]);
    Ok(())
}

#[test]
fn patch_writes_ref_and_keeps_its_mutability() -> TestResult {
    let scim = Scim::default();
    let patch = |op: Value| {
        scim.patch(
            json!({
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
                "Operations": [op]
            })
            .to_string(),
        )
    };

    let mut user = user_with(
        ENTERPRISE_USER_SCHEMA,
        json!({"manager": {"value": "1", "$ref": "../Users/1"}}),
    );
    patch(json!({
        "op": "replace",
        "path": format!("{ENTERPRISE_USER_SCHEMA}:manager.$ref"),
        "value": "../Users/2"
    }))?
    .apply(&mut user)?;
    assert_eq!(
        user[ENTERPRISE_USER_SCHEMA]["manager"],
        json!({"value": "1", "$ref": "../Users/2"})
    );

    let mut target = group();
    let immutable = patch(json!({
        "op": "replace",
        "path": r#"members[value eq "1"].$ref"#,
        "value": "../Users/9"
    }))?;
    let error = failure(immutable.apply(&mut target))?;
    assert_eq!(error.scim_type(), Some(ScimType::Mutability));
    assert_eq!(target, group());

    patch(json!({"op": "remove", "path": r#"members[$ref ew "/Users/1"]"#}))?.apply(&mut target)?;
    assert_eq!(target["members"].as_array().map(Vec::len), Some(1));
    assert_eq!(target["members"][0]["value"], "2");
    Ok(())
}

#[test]
fn paths_share_one_rule_for_dollar_signs() -> TestResult {
    let scim = Scim::default();
    let parsers: [(&str, ParsePath); 6] = [
        ("path", &|path| path.parse::<ScimPath>().map(drop)),
        ("filter", &|path| {
            format!("{path} pr").parse::<Filter>().map(drop)
        }),
        ("sortBy", &|path| scim.query([("sortBy", path)]).map(drop)),
        ("attributes", &|path| {
            scim.projection([("attributes", path)]).map(drop)
        }),
        ("excludedAttributes", &|path| {
            scim.projection([("excludedAttributes", path)]).map(drop)
        }),
        ("PATCH", &|path| path.parse::<PatchPath>().map(drop)),
    ];
    for (consumer, parse) in parsers {
        for path in ["members.$ref", "members.$REF", "$ref", "cost$center"] {
            parse(path).map_err(|error| format!("{consumer} {path}: {error}"))?;
        }
        for path in ["$", "$id", "members.$value", "$$ref", "a.$refs"] {
            let error = failure(parse(path)).map_err(|_| format!("{consumer} accepts {path}"))?;
            assert_eq!(error.status(), ScimStatus::BAD_REQUEST, "{consumer} {path}");
        }
    }
    "members[$ref pr].$ref".parse::<PatchPath>()?;
    Ok(())
}

#[test]
fn a_dollar_name_works_in_every_consumer() -> TestResult {
    let scim = extension_scim(COST, vec![attribute("cost$center", Returned::Request)])?;
    let path = format!("{COST}:cost$center");
    let mut user = user_with(COST, json!({"cost$center": "42"}));

    let filter = scim.filter(&format!(r#"{path} eq "42""#))?;
    assert!(scim.matches(&filter, &user)?);

    let selection = scim.projection([("attributes", path.as_str())])?;
    assert_eq!(scim.project(&user, &selection)?[COST]["cost$center"], "42");

    let sorted = scim.query([("sortBy", path.as_str())])?.select(vec![
        user.clone(),
        user_with(COST, json!({"cost$center": "41"})),
    ])?;
    let costs: Vec<_> = sorted
        .iter()
        .map(|user| &user[COST]["cost$center"])
        .collect();
    assert_eq!(costs, ["41", "42"]);

    let body = json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
        "Operations": [{"op": "replace", "path": path, "value": "43"}]
    });
    scim.patch(body.to_string())?.apply(&mut user)?;
    assert_eq!(user[COST]["cost$center"], "43");
    Ok(())
}
