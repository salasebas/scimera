//! Responses to POST, PUT, and PATCH: projection and output validation.

use scimera::v2::{
    schema_free, AttributeType, Mutability, Projection, ResourceOperation, ResourceType, Returned,
    Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimStatus, User, CORE_USER_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const DEVICE: &str = "urn:example:params:scim:schemas:Device";
const BADGE: &str = "urn:example:params:scim:schemas:extension:badge:2.0:User";

fn attribute(name: &str, returned: Returned) -> SchemaAttribute {
    SchemaAttribute::builder(name, AttributeType::String)
        .returned(returned)
        .build()
}

fn device_scim() -> Result<Scim, Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(DEVICE)
            .schema_attribute(
                SchemaAttribute::builder("schemas", AttributeType::String)
                    .multi_valued(true)
                    .build(),
            )
            .schema_attribute(attribute("id", Returned::Default))
            .schema_attribute(attribute("serial", Returned::Default))
            .schema_attribute(attribute("tag", Returned::Always))
            .schema_attribute(attribute("diag", Returned::Request))
            .schema_attribute(
                SchemaAttribute::builder("site", AttributeType::Complex)
                    .sub_attribute(attribute("code", Returned::Always))
                    .sub_attribute(attribute("room", Returned::Default))
                    .build(),
            )
            .build()?,
    )?;
    let mut resource_type = ResourceType::user();
    resource_type.id = Some("Device".to_owned());
    resource_type.name = "Device".to_owned();
    resource_type.endpoint = "/Devices".to_owned();
    resource_type.schema = DEVICE.to_owned();
    resource_type.schema_extensions.clear();
    registry.register_resource_type(resource_type)?;
    Ok(Scim::new(registry))
}

fn device() -> Value {
    json!({
        "schemas": [DEVICE],
        "id": "dev-1",
        "serial": "S-1",
        "tag": "T-1",
        "diag": "D-1",
        "site": {"code": "MAD", "room": "4B"}
    })
}

fn badge_scim(badge_attributes: Vec<SchemaAttribute>) -> Result<Scim, Box<dyn std::error::Error>> {
    let schema = badge_attributes
        .into_iter()
        .fold(Schema::builder(BADGE), |schema, attribute| {
            schema.schema_attribute(attribute)
        })
        .build()?;
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(CORE_USER_SCHEMA, schema)?;
    Ok(Scim::new(registry))
}

fn user_with_badge(badge: Value) -> Value {
    json!({
        "schemas": [CORE_USER_SCHEMA, BADGE],
        "id": "2819c223",
        "userName": "ada",
        BADGE: badge
    })
}

#[test]
fn projection_of_a_custom_type_keeps_always_and_accepts_qualified_names() -> TestResult {
    let scim = device_scim()?;
    let minimum = json!({
        "schemas": [DEVICE], "id": "dev-1", "tag": "T-1", "site": {"code": "MAD"}
    });
    let with = |extra: Value| {
        let mut expected = minimum.clone();
        if let (Some(expected), Value::Object(extra)) = (expected.as_object_mut(), extra) {
            expected.extend(extra);
        }
        expected
    };
    let site = json!({"code": "MAD", "room": "4B"});
    for (selector, paths, expected) in [
        (
            "attributes",
            "serial".to_owned(),
            with(json!({"serial": "S-1"})),
        ),
        (
            "attributes",
            format!("{DEVICE}:serial"),
            with(json!({"serial": "S-1"})),
        ),
        (
            "attributes",
            format!("{DEVICE}:diag"),
            with(json!({"diag": "D-1"})),
        ),
        (
            "attributes",
            format!("{DEVICE}:site.room"),
            with(json!({"site": site})),
        ),
        (
            "excludedAttributes",
            format!("{DEVICE}:serial"),
            with(json!({"site": site})),
        ),
        (
            "excludedAttributes",
            format!("{DEVICE}:tag,{DEVICE}:id,{DEVICE}:schemas,{DEVICE}:site"),
            with(json!({"serial": "S-1"})),
        ),
    ] {
        let projection = scim.projection([(selector, &paths)])?;
        assert_eq!(
            scim.project(&device(), &projection)?,
            expected,
            "{selector}={paths}"
        );
    }
    Ok(())
}

#[test]
fn schema_free_projection_keeps_id_and_schemas_excluded_by_qualified_name() -> TestResult {
    let user = json!({"schemas": [CORE_USER_SCHEMA], "id": "2819c223", "userName": "ada"});
    let excluded =
        format!("{CORE_USER_SCHEMA}:id,{CORE_USER_SCHEMA}:schemas,{CORE_USER_SCHEMA}:userName");
    let projection = Scim::default().projection([("excludedAttributes", excluded)])?;

    assert_eq!(
        schema_free::project(&user, &projection)?,
        json!({"schemas": [CORE_USER_SCHEMA], "id": "2819c223"})
    );
    Ok(())
}

#[test]
fn response_may_omit_a_required_attribute_that_must_not_be_returned() -> TestResult {
    let required =
        |name: &str| SchemaAttribute::builder(name, AttributeType::String).required(true);
    let scim = badge_scim(vec![
        required("pin").mutability(Mutability::WriteOnly).build(),
        required("hash").returned(Returned::Never).build(),
        required("note").returned(Returned::Request).build(),
        SchemaAttribute::builder("lock", AttributeType::Complex)
            .sub_attribute(attribute("label", Returned::Default))
            .sub_attribute(required("code").mutability(Mutability::WriteOnly).build())
            .build(),
        SchemaAttribute::builder("color", AttributeType::String).build(),
    ])?;
    let returned = user_with_badge(json!({"color": "red", "lock": {"label": "front"}}));
    scim.validate(&returned, ResourceOperation::Response)?;
    scim.validate_tolerant(&returned, ResourceOperation::Response)?;

    for operation in [
        ResourceOperation::CreateRequest,
        ResourceOperation::ReplaceRequest,
        ResourceOperation::PatchResult,
    ] {
        assert!(
            scim.validate(&returned, operation).is_err(),
            "{operation:?}"
        );
    }
    for secret in [
        json!({"pin": "1234"}),
        json!({"hash": "1234"}),
        json!({"lock": {"code": "1234"}}),
    ] {
        let leak = user_with_badge(secret);
        assert!(scim.validate(&leak, ResourceOperation::Response).is_err());
        assert!(scim
            .validate_tolerant(&leak, ResourceOperation::Response)
            .is_err());
    }
    Ok(())
}

fn request_only_badge() -> Result<Scim, Box<dyn std::error::Error>> {
    badge_scim(vec![
        attribute("color", Returned::Default),
        attribute("pin", Returned::Request),
        attribute("serial", Returned::Request),
        attribute("hash", Returned::Never),
        SchemaAttribute::builder("token", AttributeType::String)
            .mutability(Mutability::WriteOnly)
            .returned(Returned::Request)
            .build(),
        SchemaAttribute::builder("lock", AttributeType::Complex)
            .multi_valued(true)
            .sub_attribute(attribute("label", Returned::Default))
            .sub_attribute(attribute("code", Returned::Request))
            .build(),
        SchemaAttribute::builder("visit", AttributeType::Complex)
            .returned(Returned::Request)
            .sub_attribute(attribute("room", Returned::Default))
            .sub_attribute(attribute("host", Returned::Default))
            .build(),
    ])
}

fn stored_badge() -> Value {
    user_with_badge(json!({
        "color": "red",
        "pin": "1234",
        "serial": "B-9",
        "hash": "secret",
        "token": "secret",
        "lock": [{"label": "front", "code": "77"}, {"label": "back", "code": "88"}],
        "visit": {"room": "4B", "host": "grace"}
    }))
}

#[test]
fn write_response_adds_the_request_only_attributes_that_the_client_wrote() -> TestResult {
    let scim = request_only_badge()?;
    let request = json!({
        "schemas": [CORE_USER_SCHEMA, BADGE],
        "userName": "ada",
        BADGE: {
            "pin": "1234", "hash": "secret", "token": "secret",
            "lock": [{"code": "77"}], "visit": {"room": "4B"}
        }
    });
    let labels = json!([{"label": "front"}, {"label": "back"}]);
    let written = json!({
        "color": "red",
        "pin": "1234",
        "lock": [{"label": "front", "code": "77"}, {"label": "back", "code": "88"}],
        "visit": {"room": "4B", "host": "grace"}
    });
    let respond = |projection: &Projection| -> Result<Value, ScimError> {
        let body = scim.project(&stored_badge(), projection)?;
        scim.validate_response(&body, projection)?;
        Ok(body)
    };

    let unasserted = scim.projection([("", "")])?;
    assert_eq!(
        respond(&unasserted)?,
        user_with_badge(json!({"color": "red", "lock": labels}))
    );

    let typed: User = scim.create(request.to_string())?;
    for projection in [
        unasserted.clone().for_write(&typed)?,
        unasserted
            .clone()
            .for_write(&scim.replace::<Value>(request.to_string())?)?,
    ] {
        assert_eq!(respond(&projection)?, user_with_badge(written.clone()));
    }

    let named = scim
        .projection([("attributes", "displayName")])?
        .for_write(&request)?;
    let mut named_body = user_with_badge(json!({
        "pin": "1234",
        "lock": [{"code": "77"}, {"code": "88"}],
        "visit": {"room": "4B", "host": "grace"}
    }));
    if let Some(user) = named_body.as_object_mut() {
        user.remove("userName");
    }
    assert_eq!(respond(&named)?, named_body);

    let excluded = scim
        .projection([("excludedAttributes", format!("{BADGE}:pin,{BADGE}:visit"))])?
        .for_write(&request)?;
    assert_eq!(
        respond(&excluded)?,
        user_with_badge(json!({"color": "red", "lock": written["lock"]}))
    );
    Ok(())
}

#[test]
fn patch_response_adds_the_request_only_attributes_that_the_client_targeted() -> TestResult {
    let scim = request_only_badge()?;
    let without_selectors = scim.projection([("", "")])?;
    for (operation, asserted) in [
        (json!({"path": format!("{BADGE}:pin"), "value": "1"}), "pin"),
        (json!({"path": format!("{BADGE}:PIN"), "value": "1"}), "pin"),
        (json!({"path": BADGE, "value": {"pin": "1"}}), "pin"),
        (json!({"value": {BADGE: {"pin": "1"}}}), "pin"),
        (json!({"value": {format!("{BADGE}:pin"): "1"}}), "pin"),
        (
            json!({"path": format!("{BADGE}:visit.room"), "value": "1"}),
            "visit",
        ),
        (
            json!({"path": format!("{BADGE}:lock[label eq \"front\"].code"), "value": "1"}),
            "lock",
        ),
        (
            json!({"path": BADGE, "value": {"visit.room": "1"}}),
            "visit",
        ),
        (json!({"path": "displayName", "value": "Ada"}), ""),
        (
            json!({"op": "remove", "path": format!("{BADGE}:lock"), "value": {"code": "1"}}),
            "",
        ),
    ] {
        let mut operation = operation;
        if operation.get("op").is_none() {
            operation["op"] = json!("replace");
        }
        let patch = scim.patch(
            json!({
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
                "Operations": [operation]
            })
            .to_string(),
        )?;
        let projection = without_selectors.clone().for_patch(&patch);
        let body = scim.project(&stored_badge(), &projection)?;
        scim.validate_response(&body, &projection)?;

        let badge = &body[BADGE];
        assert_eq!(body["userName"], "ada", "{operation}");
        assert_eq!(badge["color"], "red", "{operation}");
        assert_eq!(badge.get("pin").is_some(), asserted == "pin", "{operation}");
        assert_eq!(
            badge.get("visit").is_some(),
            asserted == "visit",
            "{operation}"
        );
        assert_eq!(
            badge["lock"][0].get("code").is_some(),
            asserted == "lock",
            "{operation}"
        );
        assert!(badge.get("serial").is_none(), "{operation}");
        assert!(badge.get("hash").is_none(), "{operation}");
        assert!(badge.get("token").is_none(), "{operation}");
    }
    Ok(())
}

#[test]
fn write_response_accepts_qualified_names_of_a_custom_type() -> TestResult {
    let scim = device_scim()?;
    let patch = scim.patch(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": format!("{DEVICE}:diag"), "value": "D-1"}]
        })
        .to_string(),
    )?;
    let projection = scim.projection([("", "")])?;
    let mut unasserted = device();
    if let Some(device) = unasserted.as_object_mut() {
        device.remove("diag");
    }

    assert_eq!(scim.project(&device(), &projection)?, unasserted);
    let projection = projection.for_patch(&patch);
    assert_eq!(scim.project(&device(), &projection)?, device());
    scim.validate_response(&device(), &projection)?;
    Ok(())
}

#[test]
fn every_projected_response_passes_validation() -> TestResult {
    let required =
        |name: &str| SchemaAttribute::builder(name, AttributeType::String).required(true);
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_required_extension(
        CORE_USER_SCHEMA,
        Schema::builder(BADGE)
            .schema_attribute(required("color").build())
            .schema_attribute(
                SchemaAttribute::builder("lock", AttributeType::Complex)
                    .required(true)
                    .multi_valued(true)
                    .sub_attribute(required("label").build())
                    .sub_attribute(required("code").mutability(Mutability::WriteOnly).build())
                    .build(),
            )
            .schema_attribute(
                SchemaAttribute::builder("visit", AttributeType::Complex)
                    .required(true)
                    .sub_attribute(attribute("room", Returned::Default))
                    .sub_attribute(attribute("host", Returned::Request))
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    let stored = user_with_badge(json!({
        "color": "red",
        "lock": [{"label": "front", "code": "77"}],
        "visit": {"host": "grace"}
    }));
    scim.validate(&stored, ResourceOperation::PatchResult)?;

    let selectors = [
        String::new(),
        "userName".to_owned(),
        "id".to_owned(),
        "displayName".to_owned(),
        BADGE_PATHS.map(|path| format!("{BADGE}:{path}")).join(","),
    ]
    .into_iter()
    .chain(BADGE_PATHS.map(|path| format!("{BADGE}:{path}")));
    for paths in selectors {
        for selector in ["attributes", "excludedAttributes"] {
            let plain = scim.projection([(selector, &paths)])?;
            for projection in [plain.clone().for_write(&stored)?, plain] {
                let body = scim.project(&stored, &projection)?;
                scim.validate_response(&body, &projection)
                    .map_err(|error| format!("{selector}={paths}: {error:?}"))?;
                assert!(!body.to_string().contains("77"), "{selector}={paths}");
            }
        }
    }
    Ok(())
}

const BADGE_PATHS: [&str; 6] = [
    "color",
    "lock",
    "lock.label",
    "visit",
    "visit.room",
    "visit.host",
];

#[test]
fn response_validation_rejects_what_the_projection_cannot_explain() -> TestResult {
    let scim = request_only_badge()?;
    let user = json!({
        "schemas": [CORE_USER_SCHEMA], "id": "2819c223", "userName": "ada", "displayName": "Ada"
    });
    let without = |name: &str| {
        let mut user = user.clone();
        if let Some(user) = user.as_object_mut() {
            user.remove(name);
        }
        user
    };
    let with_badge = |badge: Value| {
        let mut user = user_with_badge(badge);
        user["displayName"] = json!("Ada");
        user
    };
    let none = scim.projection([("", "")])?;
    let named = scim.projection([("attributes", "displayName")])?;
    let named_required = scim.projection([("attributes", "userName")])?;
    let excluded = scim.projection([("excludedAttributes", "displayName")])?;

    scim.validate_response(&without("userName"), &named)?;
    for (response, projection, status) in [
        (
            without("userName"),
            &none,
            ScimStatus::INTERNAL_SERVER_ERROR,
        ),
        (
            without("userName"),
            &excluded,
            ScimStatus::INTERNAL_SERVER_ERROR,
        ),
        (
            without("userName"),
            &named_required,
            ScimStatus::INTERNAL_SERVER_ERROR,
        ),
        (user.clone(), &named, ScimStatus::INTERNAL_SERVER_ERROR),
        (user.clone(), &excluded, ScimStatus::INTERNAL_SERVER_ERROR),
        (
            with_badge(json!({"pin": "1"})),
            &none,
            ScimStatus::INTERNAL_SERVER_ERROR,
        ),
        (
            with_badge(json!({"hash": "1"})),
            &none,
            ScimStatus::FORBIDDEN,
        ),
        (
            with_badge(json!({"token": "1"})),
            &none,
            ScimStatus::FORBIDDEN,
        ),
    ] {
        let error = scim
            .validate_response(&response, projection)
            .err()
            .ok_or_else(|| format!("accepted {response} for {projection:?}"))?;
        assert_eq!(error.status(), status, "{response} for {projection:?}");
    }
    assert!(scim
        .validate(&without("userName"), ResourceOperation::Response)
        .is_err());
    let empty_extension = {
        let mut user = user_with_badge(json!({}));
        if let Some(user) = user.as_object_mut() {
            user.remove(BADGE);
        }
        user
    };
    scim.validate(&empty_extension, ResourceOperation::Response)?;
    assert!(scim
        .validate(&empty_extension, ResourceOperation::PatchResult)
        .is_err());
    Ok(())
}

#[test]
fn response_may_hold_a_required_attribute_with_a_dollar_sign() -> TestResult {
    let scim = badge_scim(vec![SchemaAttribute::builder(
        "cost$center",
        AttributeType::String,
    )
    .required(true)
    .build()])?;
    scim.validate(
        &user_with_badge(json!({"cost$center": "42"})),
        ResourceOperation::Response,
    )?;
    assert!(scim
        .validate(&user_with_badge(json!({})), ResourceOperation::Response)
        .is_err());
    Ok(())
}

#[test]
fn a_written_child_returns_its_request_only_parent_whole() -> TestResult {
    let scim = badge_scim(vec![SchemaAttribute::builder(
        "visit",
        AttributeType::Complex,
    )
    .returned(Returned::Request)
    .sub_attribute(attribute("room", Returned::Default))
    .sub_attribute(attribute("host", Returned::Request))
    .sub_attribute(attribute("note", Returned::Request))
    .build()])?;
    let stored = user_with_badge(json!({"visit": {"room": "4B", "host": "grace", "note": "vip"}}));
    let request = user_with_badge(json!({"visit": {"host": "grace"}}));
    for paths in ["", "displayName"] {
        let projection = scim
            .projection([("attributes", paths)])?
            .for_write(&request)?;
        let body = scim.project(&stored, &projection)?;
        assert_eq!(
            body[BADGE],
            json!({"visit": {"room": "4B", "host": "grace"}})
        );
        scim.validate_response(&body, &projection)?;
    }
    Ok(())
}

#[test]
fn exclusion_reaches_a_child_of_an_always_returned_parent() -> TestResult {
    let scim = badge_scim(vec![SchemaAttribute::builder(
        "lock",
        AttributeType::Complex,
    )
    .returned(Returned::Always)
    .sub_attribute(attribute("id", Returned::Always))
    .sub_attribute(attribute("label", Returned::Default))
    .sub_attribute(attribute("code", Returned::Request))
    .build()])?;
    let stored = user_with_badge(json!({"lock": {"id": "1", "label": "front", "code": "77"}}));
    for (excluded, lock) in [
        ("lock.code", json!({"id": "1", "label": "front"})),
        ("lock.label", json!({"id": "1", "code": "77"})),
        (
            "lock.id",
            json!({"id": "1", "label": "front", "code": "77"}),
        ),
        ("lock", json!({"id": "1", "label": "front", "code": "77"})),
    ] {
        let projection = scim
            .projection([("excludedAttributes", format!("{BADGE}:{excluded}"))])?
            .for_write(&stored)?;
        let body = scim.project(&stored, &projection)?;
        assert_eq!(body, user_with_badge(json!({ "lock": lock })), "{excluded}");
        scim.validate_response(&body, &projection)?;
    }
    Ok(())
}

#[test]
fn an_extension_does_not_redefine_a_core_attribute() -> TestResult {
    let scim = badge_scim(vec![
        attribute("userName", Returned::Request),
        attribute("displayName", Returned::Always),
    ])?;
    let user = json!({
        "schemas": [BADGE, CORE_USER_SCHEMA],
        "id": "2819c223",
        "userName": "ada",
        "displayName": "Ada",
        BADGE: {"displayName": "Badge"}
    });
    let none = scim.projection([("", "")])?;
    assert_eq!(scim.project(&user, &none)?, user);

    let excluded = scim.projection([("excludedAttributes", "displayName")])?;
    let body = scim.project(&user, &excluded)?;
    assert!(body.get("displayName").is_none());
    assert_eq!(body[BADGE]["displayName"], "Badge");

    let mut without_user_name = user;
    if let Some(user) = without_user_name.as_object_mut() {
        user.remove("userName");
    }
    assert!(scim
        .validate(&without_user_name, ResourceOperation::Response)
        .is_err());
    assert!(scim.validate_response(&without_user_name, &none).is_err());
    Ok(())
}

#[test]
fn a_reused_projection_forgets_the_previous_write() -> TestResult {
    let scim = request_only_badge()?;
    let first = user_with_badge(json!({"pin": "1"}));
    let patch = scim.patch(
        json!({
            "schemas": ["urn:ietf:params:scim:api:messages:2.0:PatchOp"],
            "Operations": [{"op": "replace", "path": "displayName", "value": "Ada"}]
        })
        .to_string(),
    )?;
    let after_first = scim.projection([("", "")])?.for_write(&first)?;
    let second = user_with_badge(json!({"color": "red"}));
    for projection in [
        after_first.clone().for_write(&second)?,
        after_first.for_patch(&patch),
    ] {
        let body = scim.project(&stored_badge(), &projection)?;
        assert!(body[BADGE].get("pin").is_none());
    }
    Ok(())
}
