//! Responses to POST, PUT, and PATCH: projection and output validation.

use scimera::v2::{
    schema_free, AttributeType, Mutability, ResourceOperation, ResourceType, Returned, Schema,
    SchemaAttribute, SchemaRegistry, Scim, CORE_USER_SCHEMA,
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
