use scimera::v2::{
    error::SchemaError, AttributeType, Mutability, Projection, ResourceOperation, ResourceType,
    Returned, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, SecurityEventsConfig,
    ServiceProviderConfig, Uniqueness, CORE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA,
    SERVICE_PROVIDER_CONFIG_SCHEMA,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const DEVICE_SCHEMA: &str = "urn:example:params:scim:schemas:core:2.0:Device";

fn published() -> Result<Value, serde_json::Error> {
    serde_json::from_str(include_str!("../fixtures/rfc7643/published_discovery.json"))
}

fn items(value: &Value) -> Result<&Vec<Value>, Box<dyn std::error::Error>> {
    Ok(value.as_array().ok_or("expected an array")?)
}

fn visit<'a>(
    parent: &str,
    attributes: &'a [SchemaAttribute],
    each: &mut impl FnMut(String, &'a SchemaAttribute),
) {
    for attribute in attributes {
        let path = format!("{parent}.{}", attribute.name);
        visit(&path, &attribute.sub_attributes, each);
        each(path, attribute);
    }
}

fn resource_type(name: &str, endpoint: &str, schema: &str) -> serde_json::Result<ResourceType> {
    serde_json::from_value(json!({
        "schemas": [RESOURCE_TYPE_SCHEMA],
        "id": name,
        "name": name,
        "endpoint": endpoint,
        "schema": schema,
    }))
}

fn device_registry() -> Result<SchemaRegistry, Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(Schema::builder(DEVICE_SCHEMA).build()?)?;
    registry.register_resource_type(resource_type("Device", "/Devices", DEVICE_SCHEMA)?)?;
    Ok(registry)
}

#[test]
fn an_untouched_service_provider_config_advertises_nothing() -> TestResult {
    for config in [
        ServiceProviderConfig::default(),
        Scim::default().service_provider_config().build(),
    ] {
        let value = serde_json::to_value(config)?;
        for capability in ["patch", "bulk", "filter", "changePassword", "sort", "etag"] {
            assert_eq!(value[capability]["supported"], false, "{capability}");
        }
        assert!(value.get("pagination").is_none());
        assert!(value.get("securityEvents").is_none());
    }
    Ok(())
}

#[test]
fn every_standard_attribute_has_a_description() {
    let registry = SchemaRegistry::scim_v2();
    let mut missing = Vec::new();
    for schema in registry.schemas() {
        visit(&schema.id, &schema.attributes, &mut |path, attribute| {
            if attribute.description.as_deref().is_none_or(str::is_empty) {
                missing.push(path);
            }
        });
    }
    assert!(missing.is_empty(), "{} missing: {missing:?}", missing.len());
}

#[test]
fn published_schemas_parse_and_match_our_descriptions() -> TestResult {
    const CORRECTED: [&str; 5] = [
        "User.preferredLanguage",
        "ResourceType.name",
        "Schema.description",
        "Schema.attributes.type",
        "Schema.attributes.subAttributes.type",
    ];
    let registry = SchemaRegistry::scim_v2();
    let mut differences = Vec::new();
    for mut document in items(&published()?["schemas"])?.clone() {
        document["schemas"] = json!([SCHEMA_SCHEMA]);
        let published: Schema = serde_json::from_value(document.clone())
            .map_err(|error| format!("{}: {error}", document["id"]))?;
        assert_eq!(
            published.attributes.len(),
            items(&document["attributes"])?.len()
        );
        let name = published.name.as_deref().unwrap_or_default();
        let schema = registry.get(&published.id).ok_or("missing schema")?;
        let mut ours = BTreeMap::new();
        visit(name, &schema.attributes, &mut |path, attribute| {
            ours.insert(path, attribute.description.as_deref());
        });
        visit(name, &published.attributes, &mut |path, attribute| {
            let text = attribute.description.as_deref().map(|text| {
                ["OPTIONAL and READ-ONLY.", "READ-ONLY.", "REQUIRED."]
                    .iter()
                    .find_map(|keyword| text.strip_suffix(keyword))
                    .unwrap_or(text)
                    .trim_end()
            });
            if ours.get(&path) != Some(&text) {
                differences.push(path);
            }
        });
    }
    differences.sort();
    let mut corrected = CORRECTED.map(str::to_owned);
    corrected.sort();
    assert_eq!(differences, corrected);
    Ok(())
}

#[test]
fn published_config_and_resource_types_parse() -> TestResult {
    let published = published()?;
    let config: ServiceProviderConfig =
        serde_json::from_value(published["serviceProviderConfig"].clone())?;
    assert_eq!(config.authentication_schemes.len(), 2);
    let types: Vec<ResourceType> = serde_json::from_value(published["resourceTypes"].clone())?;
    assert_eq!(types[0].schema_extensions.len(), 1);
    Ok(())
}

#[test]
fn omitted_characteristics_take_the_rfc_defaults() -> TestResult {
    let attribute: SchemaAttribute =
        serde_json::from_value(json!({"name": "code", "type": "string", "multiValued": false}))?;

    assert!(!attribute.required);
    assert!(attribute.canonical_values.is_empty());
    assert!(!attribute.case_exact);
    assert_eq!(attribute.mutability, Mutability::ReadWrite);
    assert_eq!(attribute.returned, Returned::Default);
    assert_eq!(attribute.uniqueness, Uniqueness::None);
    assert!(attribute.reference_types.is_empty());

    let untyped: SchemaAttribute =
        serde_json::from_value(json!({"name": "code", "multiValued": false}))?;
    assert_eq!(untyped.attribute_type, AttributeType::String);

    for (exact_type, case_exact) in [("reference", true), ("binary", true), ("dateTime", false)] {
        let mut document = json!({"name": "code", "type": exact_type, "multiValued": false});
        let omitted: SchemaAttribute = serde_json::from_value(document.clone())?;
        assert_eq!(omitted.case_exact, case_exact, "{exact_type}");
        document["caseExact"] = json!(false);
        let explicit: SchemaAttribute = serde_json::from_value(document)?;
        assert!(!explicit.case_exact, "{exact_type}");
    }
    Ok(())
}

#[test]
fn unassigned_values_parse_as_omitted_values() -> TestResult {
    let attribute: SchemaAttribute = serde_json::from_value(json!({
        "name": "code", "type": "string", "multiValued": false, "description": null,
        "required": null, "canonicalValues": null, "caseExact": null, "mutability": null,
        "returned": null, "uniqueness": null, "subAttributes": null, "referenceTypes": null
    }))?;
    assert_eq!(
        attribute,
        SchemaAttribute::builder("code", AttributeType::String).build()
    );

    let mut document = serde_json::to_value(ResourceType::group())?;
    document["schemaExtensions"] = Value::Null;
    let group: ResourceType = serde_json::from_value(document)?;
    assert_eq!(group, ResourceType::group());
    Ok(())
}

#[test]
fn attribute_members_parse_in_any_case() -> TestResult {
    let expected = SchemaAttribute::builder("pin", AttributeType::Complex)
        .multi_valued(true)
        .description("A PIN.")
        .required(true)
        .canonical_values(["a"])
        .case_exact(true)
        .mutability(Mutability::WriteOnly)
        .returned(Returned::Never)
        .uniqueness(Uniqueness::Server)
        .sub_attribute(SchemaAttribute::builder("value", AttributeType::String).build())
        .reference_type("uri")
        .build();
    let document = json!({
        "name": "pin", "type": "complex", "multiValued": true, "description": "A PIN.",
        "required": true, "canonicalValues": ["a"], "caseExact": true,
        "mutability": "writeOnly", "returned": "never", "uniqueness": "server",
        "subAttributes": [{"name": "value", "multiValued": false}], "referenceTypes": ["uri"]
    });
    let members = document.as_object().ok_or("expected an object")?;
    let shouted: serde_json::Map<_, _> = members
        .iter()
        .map(|(name, value)| (name.to_uppercase(), value.clone()))
        .collect();
    for document in [shouted.into(), document] {
        assert_eq!(
            serde_json::from_value::<SchemaAttribute>(document)?,
            expected
        );
    }

    let repeated = r#"{"name": "pin", "multiValued": false,
        "mutability": "writeOnly", "Mutability": "readWrite"}"#;
    assert!(serde_json::from_str::<SchemaAttribute>(repeated).is_err());
    Ok(())
}

#[test]
fn attribute_types_ignore_case() -> TestResult {
    let parsed: AttributeType = serde_json::from_value(json!("DATETIME"))?;
    assert_eq!(parsed, AttributeType::DateTime);
    assert!(serde_json::from_value::<AttributeType>(json!("date")).is_err());
    Ok(())
}

#[test]
fn optional_identifiers_may_be_absent() -> TestResult {
    let unnamed = json!({"schemas": [SCHEMA_SCHEMA], "id": DEVICE_SCHEMA, "attributes": []});
    let schema: Schema = serde_json::from_value(unnamed)?;
    assert!(serde_json::to_value(schema)?.get("name").is_none());

    let mut document = serde_json::to_value(ResourceType::group())?;
    document
        .as_object_mut()
        .ok_or("expected an object")?
        .remove("id");
    let group: ResourceType = serde_json::from_value(document.clone())?;
    assert_eq!(serde_json::to_value(group)?, document);
    Ok(())
}

#[test]
fn a_conflicting_resource_type_is_rejected() -> TestResult {
    let mut registry = device_registry()?;
    let before = serde_json::to_value(registry.resource_types().collect::<Vec<_>>())?;
    let other = "urn:example:params:scim:schemas:core:2.0:Printer";
    registry.register_schema(Schema::builder(other).build()?)?;

    let mut same_id = resource_type("Printer", "/Printers", other)?;
    same_id.id = ResourceType::user().id;
    for (conflict, field) in [
        (
            resource_type("Printer", "/Printers", DEVICE_SCHEMA)?,
            "schema",
        ),
        (resource_type("User", "/Printers", other)?, "name"),
        (resource_type("Printer", "/Users", other)?, "endpoint"),
        (resource_type("Printer", "Users", other)?, "endpoint"),
        (same_id, "id"),
    ] {
        let Err(ScimError::Schema(SchemaError::RegistryFault { subject })) =
            registry.register_resource_type(conflict)
        else {
            return Err(format!("{field} conflict was accepted").into());
        };
        assert_eq!(subject, format!("ResourceType.{field}"));
    }
    assert_eq!(
        serde_json::to_value(registry.resource_types().collect::<Vec<_>>())?,
        before
    );

    registry.register_resource_type(resource_type("Printer", "/Printers", other)?)?;
    Ok(())
}

#[test]
fn resource_types_without_an_id_do_not_conflict() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    for mut unidentified in [ResourceType::user(), ResourceType::group()] {
        unidentified.id = None;
        registry.register_resource_type(unidentified)?;
    }
    assert!(registry
        .resource_types()
        .all(|resource_type| resource_type.id.is_none()));
    Ok(())
}

#[test]
fn registering_a_resource_type_again_updates_it() -> TestResult {
    let mut registry = device_registry()?;
    registry.register_resource_type(resource_type("Device", "/ManagedDevices", DEVICE_SCHEMA)?)?;

    let device = registry
        .resource_type_for_schema(DEVICE_SCHEMA)
        .ok_or("missing Device")?;
    assert_eq!(device.endpoint, "/ManagedDevices");
    assert_eq!(registry.resource_types().count(), 3);
    Ok(())
}

#[test]
fn the_resource_type_list_includes_registered_extensions() -> TestResult {
    let mut registry = device_registry()?;
    let extension = "urn:example:params:scim:schemas:extension:asset:2.0:Device";
    registry.register_required_extension(DEVICE_SCHEMA, Schema::builder(extension).build()?)?;

    let list = serde_json::to_value(Scim::new(registry).resource_types_response())?;
    let device = items(&list["Resources"])?
        .iter()
        .find(|resource_type| resource_type["name"] == "Device")
        .ok_or("missing Device")?;
    assert_eq!(
        device["schemaExtensions"],
        json!([{"schema": extension, "required": true}])
    );
    Ok(())
}

#[test]
fn message_schemas_cannot_be_registered() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    for urn in [
        "urn:ietf:params:scim:api:messages:2.0:PatchOp",
        "urn:ietf:params:scim:api:example:Message",
        "URN:IETF:params:SCIM:api:messages:2.0:PatchOp",
    ] {
        let schema = Schema::builder(urn).build()?;
        assert!(registry.register_schema(schema.clone()).is_err(), "{urn}");
        assert!(
            registry
                .register_optional_extension(CORE_USER_SCHEMA, schema)
                .is_err(),
            "{urn}"
        );
    }
    assert_eq!(registry.schemas().count(), 6);
    Ok(())
}

#[test]
fn each_security_events_child_parses_alone() -> TestResult {
    for document in [
        json!({"asyncRequest": "long"}),
        json!({"eventUris": ["urn:ietf:params:scim:event:prov:create:full"]}),
        json!({}),
    ] {
        let config: SecurityEventsConfig = serde_json::from_value(document.clone())?;
        assert_eq!(serde_json::to_value(config)?, document);
    }
    assert!(
        serde_json::from_value::<SecurityEventsConfig>(json!({"asyncRequest": "later"})).is_err()
    );
    Ok(())
}

#[test]
fn pagination_numbers_must_be_positive() -> TestResult {
    let scim = Scim::default();
    let mut config = serde_json::to_value(ServiceProviderConfig::default())?;
    for name in ["defaultPageSize", "maxPageSize", "cursorTimeout"] {
        for (number, valid) in [(1, true), (0, false), (-5, false)] {
            config["pagination"] = json!({"cursor": true, "index": true, name: number});
            assert_eq!(
                serde_json::from_value::<ServiceProviderConfig>(config.clone()).is_ok(),
                valid,
                "{name} {number}"
            );
            assert_eq!(
                scim.validate(&config, ResourceOperation::Response).is_ok(),
                valid,
                "{name} {number}"
            );
        }
    }
    Ok(())
}

#[test]
fn default_pagination_method_ignores_case() -> TestResult {
    let scim = Scim::default();
    let mut config = serde_json::to_value(ServiceProviderConfig::default())?;
    for (method, valid) in [("cursor", true), ("Cursor", true), ("page", false)] {
        config["pagination"] =
            json!({"cursor": true, "index": true, "defaultPaginationMethod": method});
        assert_eq!(
            serde_json::from_value::<ServiceProviderConfig>(config.clone()).is_ok(),
            valid,
            "{method}"
        );
        assert_eq!(
            scim.validate(&config, ResourceOperation::Response).is_ok(),
            valid,
            "{method}"
        );
    }
    Ok(())
}

#[test]
fn nested_attribute_definitions_are_validated() -> TestResult {
    let scim = Scim::default();
    for (kind, valid) in [("string", true), ("complex", false)] {
        let document = json!({
            "schemas": [SCHEMA_SCHEMA],
            "id": DEVICE_SCHEMA,
            "attributes": [{
                "name": "owner", "type": "complex", "multiValued": false,
                "subAttributes": [{"name": "value", "type": kind, "multiValued": false}]
            }]
        });
        assert_eq!(
            scim.validate(&document, ResourceOperation::Response)
                .is_ok(),
            valid,
            "{kind}"
        );
    }

    let schema = scim.registry().get(SCHEMA_SCHEMA);
    let mut own_definition = serde_json::to_value(schema)?;
    scim.validate(&own_definition, ResourceOperation::Response)?;
    let nested = own_definition
        .pointer_mut("/attributes/5/subAttributes/11/subAttributes/0")
        .ok_or("missing nested definition")?;
    nested["type"] = json!("bogus");
    assert!(scim
        .validate(&own_definition, ResourceOperation::Response)
        .is_err());
    Ok(())
}

#[test]
fn every_published_discovery_document_is_valid() -> TestResult {
    let scim = Scim::default();
    for schema in scim.schemas_response().resources {
        scim.validate(&serde_json::to_value(&schema)?, ResourceOperation::Response)
            .map_err(|error| format!("{}: {error}", schema.id))?;
    }
    for resource_type in scim.resource_types_response().resources {
        scim.validate(
            &serde_json::to_value(resource_type)?,
            ResourceOperation::Response,
        )?;
    }
    let config = serde_json::to_value(scim.service_provider_config().build())?;
    scim.validate(&config, ResourceOperation::Response)?;
    Ok(())
}

#[test]
fn complex_attributes_have_no_uniqueness_or_case_sensitivity() -> TestResult {
    let list = serde_json::to_value(Scim::default().schemas_response())?;
    fn check(path: &str, attributes: &Value, wrong: &mut Vec<String>) {
        for attribute in attributes.as_array().into_iter().flatten() {
            let path = format!("{path}.{}", attribute["name"]);
            let complex = attribute["type"] == "complex";
            for name in ["uniqueness", "caseExact"] {
                if attribute.get(name).is_some() == complex {
                    wrong.push(format!("{path} {name}"));
                }
            }
            check(&path, &attribute["subAttributes"], wrong);
        }
    }
    let mut wrong = Vec::new();
    for schema in items(&list["Resources"])? {
        check(&schema["id"].to_string(), &schema["attributes"], &mut wrong);
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    Ok(())
}

#[test]
fn discovery_attributes_are_read_only_and_schema_id_survives_exclusion() -> TestResult {
    let scim = Scim::default();
    for id in [
        SCHEMA_SCHEMA,
        RESOURCE_TYPE_SCHEMA,
        SERVICE_PROVIDER_CONFIG_SCHEMA,
    ] {
        let schema = scim.registry().get(id).ok_or("missing schema")?;
        visit(id, &schema.attributes, &mut |path, attribute| {
            assert_eq!(attribute.mutability, Mutability::ReadOnly, "{path}");
        });
    }

    let schema = serde_json::to_value(scim.registry().get(CORE_USER_SCHEMA))?;
    let excluded: Projection = scim.projection([("excludedAttributes", "id")])?;
    assert_eq!(scim.project(&schema, &excluded)?["id"], CORE_USER_SCHEMA);
    Ok(())
}
