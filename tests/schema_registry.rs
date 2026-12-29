use scimera::v2::{
    error::{AttributeError, SchemaError},
    AttributeType, AuthenticationScheme, Mutability, ResourceOperation, ResourceType, Returned,
    Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimStatus, ScimType,
    ServiceProviderConfig, Uniqueness, User, CORE_GROUP_SCHEMA, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA, RESOURCE_TYPE_SCHEMA, SCHEMA_SCHEMA, SERVICE_PROVIDER_CONFIG_SCHEMA,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn flatten_attribute_metadata(
    schema_id: &str,
    parent_path: Option<&str>,
    attributes: &Value,
    records: &mut BTreeMap<(String, String), Value>,
) -> Result<(), Box<dyn std::error::Error>> {
    let attributes = attributes
        .as_array()
        .ok_or_else(|| std::io::Error::other(format!("{schema_id} attributes not an array")))?;
    for attribute in attributes {
        let name = attribute["name"]
            .as_str()
            .ok_or_else(|| std::io::Error::other(format!("unnamed attribute in {schema_id}")))?;
        let path = parent_path.map_or_else(|| name.to_owned(), |parent| format!("{parent}.{name}"));
        if let Some(sub_attributes) = attribute.get("subAttributes") {
            flatten_attribute_metadata(schema_id, Some(&path), sub_attributes, records)?;
        }
        let metadata = json!({
            "type": attribute["type"],
            "multiValued": attribute["multiValued"],
            "required": attribute["required"],
            "caseExact": attribute["caseExact"],
            "mutability": attribute["mutability"],
            "returned": attribute["returned"],
            "uniqueness": attribute["uniqueness"],
            "canonicalValues": attribute.get("canonicalValues").unwrap_or(&json!([])),
            "referenceTypes": attribute.get("referenceTypes").unwrap_or(&json!([])),
        });
        records.insert((schema_id.to_owned(), path), metadata);
    }
    Ok(())
}

fn metadata_by_key(
    schemas: &Value,
) -> Result<BTreeMap<(String, String), Value>, Box<dyn std::error::Error>> {
    let schemas = schemas
        .as_array()
        .ok_or_else(|| std::io::Error::other("schemas not an array"))?;
    let mut records = BTreeMap::new();
    for schema in schemas {
        let id = schema["id"]
            .as_str()
            .ok_or_else(|| std::io::Error::other("schema without id"))?;
        flatten_attribute_metadata(id, None, &schema["attributes"], &mut records)?;
    }
    Ok(records)
}

fn schema<'a>(
    registry: &'a SchemaRegistry,
    urn: &str,
) -> Result<&'a Schema, Box<dyn std::error::Error>> {
    registry
        .get(urn)
        .ok_or_else(|| std::io::Error::other(format!("missing schema {urn}")).into())
}

fn attribute<'a>(
    schema: &'a Schema,
    name: &str,
) -> Result<&'a SchemaAttribute, Box<dyn std::error::Error>> {
    schema
        .attributes
        .iter()
        .find(|attribute| attribute.name == name)
        .ok_or_else(|| {
            std::io::Error::other(format!("missing attribute {}.{name}", schema.id)).into()
        })
}

fn sub_attribute<'a>(
    attribute: &'a SchemaAttribute,
    name: &str,
) -> Result<&'a SchemaAttribute, Box<dyn std::error::Error>> {
    attribute
        .sub_attributes
        .iter()
        .find(|attribute| attribute.name == name)
        .ok_or_else(|| {
            std::io::Error::other(format!("missing sub-attribute {}.{name}", attribute.name)).into()
        })
}

fn assert_attributes(schema: &Schema, names: &[&str]) {
    for name in names {
        assert!(
            schema
                .attributes
                .iter()
                .any(|attribute| attribute.name == *name),
            "{} should include {name}",
            schema.id
        );
    }
}

#[test]
fn standard_registry_includes_all_scim_v2_resource_schemas(
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let ids = registry
        .schemas()
        .map(|schema| schema.id.as_str())
        .collect::<Vec<_>>();

    assert!(ids.contains(&SCHEMA_SCHEMA));
    assert!(ids.contains(&RESOURCE_TYPE_SCHEMA));
    assert!(ids.contains(&SERVICE_PROVIDER_CONFIG_SCHEMA));
    assert!(ids.contains(&CORE_USER_SCHEMA));
    assert!(ids.contains(&CORE_GROUP_SCHEMA));
    assert!(ids.contains(&ENTERPRISE_USER_SCHEMA));
    assert_eq!(ids.len(), 6);

    assert_eq!(
        schema(&registry, SCHEMA_SCHEMA)?.name.as_deref(),
        Some("Schema")
    );
    assert_eq!(
        schema(&registry, RESOURCE_TYPE_SCHEMA)?.name.as_deref(),
        Some("ResourceType")
    );
    assert_eq!(
        schema(&registry, SERVICE_PROVIDER_CONFIG_SCHEMA)?
            .name
            .as_deref(),
        Some("Service Provider Configuration")
    );
    Ok(())
}

#[test]
fn standard_registry_registers_resource_type_metadata() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();

    let resource_type_names = registry
        .resource_types()
        .map(|resource_type| resource_type.name.as_str())
        .collect::<Vec<_>>();
    assert!(resource_type_names.contains(&"User"));
    assert!(resource_type_names.contains(&"Group"));

    let user = registry
        .resource_type_for_schema(CORE_USER_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing User ResourceType"))?;
    assert_eq!(user.endpoint, "/Users");
    assert_eq!(
        user.meta
            .as_ref()
            .and_then(|meta| meta.resource_type.as_deref()),
        Some("ResourceType")
    );
    assert_eq!(user.schema_extensions.len(), 1);
    assert_eq!(user.schema_extensions[0].schema, ENTERPRISE_USER_SCHEMA);
    assert!(!user.schema_extensions[0].required);

    let group = registry
        .resource_type_for_schema(CORE_GROUP_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing Group ResourceType"))?;
    assert_eq!(group.endpoint, "/Groups");
    assert_eq!(
        group
            .meta
            .as_ref()
            .and_then(|meta| meta.resource_type.as_deref()),
        Some("ResourceType")
    );
    assert!(group.schema_extensions.is_empty());
    Ok(())
}

#[test]
fn standard_registry_covers_scim_v2_reference_schema_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();

    assert_attributes(
        schema(&registry, CORE_USER_SCHEMA)?,
        &[
            "userName",
            "name",
            "displayName",
            "nickName",
            "profileUrl",
            "title",
            "userType",
            "preferredLanguage",
            "locale",
            "timezone",
            "active",
            "password",
            "emails",
            "phoneNumbers",
            "ims",
            "photos",
            "addresses",
            "groups",
            "entitlements",
            "roles",
            "x509Certificates",
        ],
    );
    assert_attributes(
        schema(&registry, CORE_GROUP_SCHEMA)?,
        &["displayName", "members"],
    );
    assert_attributes(
        schema(&registry, ENTERPRISE_USER_SCHEMA)?,
        &[
            "employeeNumber",
            "costCenter",
            "organization",
            "division",
            "department",
            "manager",
        ],
    );
    assert_attributes(
        schema(&registry, SCHEMA_SCHEMA)?,
        &["id", "name", "description", "meta", "attributes"],
    );
    assert_attributes(
        schema(&registry, RESOURCE_TYPE_SCHEMA)?,
        &[
            "id",
            "name",
            "description",
            "endpoint",
            "schema",
            "meta",
            "schemaExtensions",
        ],
    );
    assert_attributes(
        schema(&registry, SERVICE_PROVIDER_CONFIG_SCHEMA)?,
        &[
            "documentationUri",
            "patch",
            "bulk",
            "filter",
            "changePassword",
            "sort",
            "etag",
            "securityEvents",
            "meta",
            "authenticationSchemes",
        ],
    );
    Ok(())
}

#[test]
fn standard_registry_marks_common_meta_metadata_read_only() -> Result<(), Box<dyn std::error::Error>>
{
    let registry = SchemaRegistry::scim_v2();

    for schema_id in [
        CORE_USER_SCHEMA,
        CORE_GROUP_SCHEMA,
        SCHEMA_SCHEMA,
        RESOURCE_TYPE_SCHEMA,
        SERVICE_PROVIDER_CONFIG_SCHEMA,
    ] {
        let meta = attribute(schema(&registry, schema_id)?, "meta")?;
        assert_eq!(meta.mutability, Mutability::ReadOnly);

        for sub_attribute_name in [
            "resourceType",
            "created",
            "lastModified",
            "location",
            "version",
        ] {
            assert_eq!(
                sub_attribute(meta, sub_attribute_name)?.mutability,
                Mutability::ReadOnly,
                "{schema_id}.meta.{sub_attribute_name} should be readOnly"
            );
        }
        assert!(sub_attribute(meta, "resourceType")?.case_exact);
        assert!(sub_attribute(meta, "version")?.case_exact);
    }

    Ok(())
}

#[test]
fn register_extension_attaches_resource_type_metadata() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:payroll:2.0:User";

    registry.register_required_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .attribute("employeeClass", AttributeType::String)
            .build()?,
    )?;

    assert!(registry.contains(urn));
    let user = registry
        .resource_type_for_schema(CORE_USER_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing User ResourceType"))?;
    let extension = user
        .schema_extensions
        .iter()
        .find(|extension| extension.schema == urn)
        .ok_or_else(|| std::io::Error::other("missing payroll extension metadata"))?;
    assert!(extension.required);
    let value = serde_json::to_value(user)?;
    assert_eq!(value["schemaExtensions"][1]["required"], true);

    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .attribute("employeeClass", AttributeType::String)
            .build()?,
    )?;
    let user = registry
        .resource_type_for_schema(CORE_USER_SCHEMA)
        .ok_or_else(|| std::io::Error::other("missing User ResourceType"))?;
    assert_eq!(
        user.schema_extensions
            .iter()
            .filter(|extension| extension.schema == urn)
            .count(),
        1
    );
    assert!(user
        .schema_extensions
        .iter()
        .any(|extension| extension.schema == urn && !extension.required));
    Ok(())
}

#[test]
fn register_extension_rejects_missing_resource_type_without_registering_schema(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::empty();
    let urn = "urn:example:params:scim:schemas:extension:payroll:2.0:User";
    let schema = Schema::builder(urn)
        .attribute("employeeClass", AttributeType::String)
        .build()?;

    let error = registry
        .register_optional_extension(CORE_USER_SCHEMA, schema)
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing ResourceType error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::RegistryFault { ref subject })
            if subject == CORE_USER_SCHEMA
    ));
    assert!(!registry.contains(urn));
    Ok(())
}

#[test]
fn standard_registry_preserves_key_schema_characteristics() -> Result<(), Box<dyn std::error::Error>>
{
    let registry = SchemaRegistry::scim_v2();
    let user = schema(&registry, CORE_USER_SCHEMA)?;

    let user_name = attribute(user, "userName")?;
    assert!(user_name.required);
    assert_eq!(user_name.uniqueness, Uniqueness::Server);

    let password = attribute(user, "password")?;
    assert_eq!(password.mutability, Mutability::WriteOnly);
    assert_eq!(password.returned, Returned::Never);

    let emails = attribute(user, "emails")?;
    assert!(emails.multi_valued);
    let email_type = sub_attribute(emails, "type")?;
    assert_eq!(email_type.canonical_values, ["work", "home", "other"]);
    assert_eq!(
        sub_attribute(emails, "primary")?.attribute_type,
        AttributeType::Boolean
    );

    let ims = attribute(user, "ims")?;
    assert!(sub_attribute(ims, "type")?
        .canonical_values
        .contains(&"other".to_owned()));

    let photos = attribute(user, "photos")?;
    let photo_value = sub_attribute(photos, "value")?;
    assert_eq!(photo_value.attribute_type, AttributeType::Reference);
    assert_eq!(photo_value.reference_types, ["external".to_owned()]);

    let x509_certificates = attribute(user, "x509Certificates")?;
    assert_eq!(
        sub_attribute(x509_certificates, "value")?.attribute_type,
        AttributeType::Binary
    );
    assert!(sub_attribute(x509_certificates, "value")?.case_exact);

    let user_groups = attribute(user, "groups")?;
    assert_eq!(user_groups.mutability, Mutability::ReadOnly);
    assert!(sub_attribute(user_groups, "value")?.case_exact);
    let user_group_ref = sub_attribute(user_groups, "$ref")?;
    assert_eq!(user_group_ref.reference_types, ["Group".to_owned()]);
    assert_eq!(
        sub_attribute(user_groups, "type")?.canonical_values,
        ["direct", "indirect"]
    );

    let group = schema(&registry, CORE_GROUP_SCHEMA)?;
    let members = attribute(group, "members")?;
    assert!(members.multi_valued);
    assert!(sub_attribute(members, "value")?.case_exact);
    for name in ["value", "$ref", "display", "type"] {
        assert_eq!(
            sub_attribute(members, name)?.mutability,
            Mutability::Immutable,
            "{name}"
        );
    }
    assert_eq!(
        sub_attribute(members, "type")?.canonical_values,
        ["User", "Group"]
    );

    let enterprise = schema(&registry, ENTERPRISE_USER_SCHEMA)?;
    let manager = attribute(enterprise, "manager")?;
    assert_eq!(
        sub_attribute(manager, "$ref")?.reference_types,
        ["User".to_owned()]
    );
    assert_eq!(
        sub_attribute(manager, "displayName")?.mutability,
        Mutability::ReadOnly
    );
    Ok(())
}

#[test]
fn standard_registry_includes_security_events_metadata() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let service_provider_config = schema(&registry, SERVICE_PROVIDER_CONFIG_SCHEMA)?;
    let security_events = attribute(service_provider_config, "securityEvents")?;
    assert_eq!(security_events.attribute_type, AttributeType::Complex);
    assert_eq!(security_events.mutability, Mutability::ReadOnly);

    let async_request = sub_attribute(security_events, "asyncRequest")?;
    assert!(!async_request.required);
    assert_eq!(async_request.canonical_values, ["none", "long", "request"]);

    let event_uris = sub_attribute(security_events, "eventUris")?;
    assert!(!event_uris.required);
    assert!(event_uris.multi_valued);
    assert!(event_uris.case_exact);
    assert_eq!(event_uris.mutability, Mutability::ReadOnly);
    Ok(())
}

#[test]
fn standard_registry_matches_rfc7643_metadata_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../fixtures/rfc7643/schema_metadata_parity.json"
    ))?;
    let response = serde_json::to_value(Scim::default().schemas_response())?;
    let expected = metadata_by_key(&fixture)?;
    let actual = metadata_by_key(&response["Resources"])?;

    for (key, expected_record) in expected {
        let actual_record = actual.get(&key).ok_or_else(|| {
            std::io::Error::other(format!("missing registry metadata for {}.{}", key.0, key.1))
        })?;
        assert_eq!(
            actual_record, &expected_record,
            "metadata drift for {}.{}",
            key.0, key.1
        );
    }
    Ok(())
}

#[test]
fn attribute_types_round_trip_with_rfc7643_names() -> Result<(), Box<dyn std::error::Error>> {
    for (attribute_type, name) in [
        (AttributeType::String, "string"),
        (AttributeType::Boolean, "boolean"),
        (AttributeType::Decimal, "decimal"),
        (AttributeType::Integer, "integer"),
        (AttributeType::DateTime, "dateTime"),
        (AttributeType::Binary, "binary"),
        (AttributeType::Reference, "reference"),
        (AttributeType::Complex, "complex"),
    ] {
        assert_eq!(serde_json::to_value(attribute_type)?, name);
        assert_eq!(
            serde_json::from_value::<AttributeType>(json!(name))?,
            attribute_type
        );
    }
    Ok(())
}

#[test]
fn legacy_datetime_attribute_type_is_accepted_and_rewritten(
) -> Result<(), Box<dyn std::error::Error>> {
    let attribute_type: AttributeType = serde_json::from_value(json!("datetime"))?;

    assert_eq!(attribute_type, AttributeType::DateTime);
    assert_eq!(serde_json::to_value(attribute_type)?, "dateTime");
    Ok(())
}

#[test]
fn strict_validation_accepts_serialized_discovery_resources(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();
    let registry = scim.registry();

    scim.validate(
        &serde_json::to_value(schema(registry, CORE_USER_SCHEMA)?)?,
        ResourceOperation::Response,
    )?;
    scim.validate(
        &serde_json::to_value(ResourceType::user())?,
        ResourceOperation::Response,
    )?;
    scim.validate(
        &serde_json::to_value(ResourceType::group())?,
        ResourceOperation::Response,
    )?;

    let config = scim
        .service_provider_config()
        .authentication_scheme(AuthenticationScheme::oauth_bearer().primary(true))
        .build();
    scim.validate(&serde_json::to_value(config)?, ResourceOperation::Response)?;

    Ok(())
}

#[test]
fn strict_validation_accepts_optional_discovery_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let scim = Scim::default();

    scim.validate(
        &json!({
            "schemas": [SCHEMA_SCHEMA],
            "id": "urn:example:schemas:unnamed",
            "attributes": [{"name": "code", "type": "string", "multiValued": false}]
        }),
        ResourceOperation::Response,
    )?;

    let mut config = serde_json::to_value(ServiceProviderConfig::default())?;
    for security_events in [
        json!({"asyncRequest": "none"}),
        json!({"eventUris": ["urn:ietf:params:scim:event:prov:create:full"]}),
    ] {
        config["securityEvents"] = security_events;
        scim.validate(&config, ResourceOperation::Response)?;
    }
    Ok(())
}

#[test]
fn strict_validation_accepts_discovery_common_attributes() -> Result<(), Box<dyn std::error::Error>>
{
    let scim = Scim::default();

    let schema_resource = json!({
        "schemas": [SCHEMA_SCHEMA],
        "id": CORE_USER_SCHEMA,
        "externalId": "schema-user-reference",
        "name": "User",
        "meta": {
            "resourceType": "Schema",
            "location": "https://example.com/scim/v2/Schemas/User",
            "version": "W/\"schema-user\""
        },
        "attributes": []
    });
    scim.validate(&schema_resource, ResourceOperation::Response)?;

    let config_resource = json!({
        "schemas": [SERVICE_PROVIDER_CONFIG_SCHEMA],
        "id": "ServiceProviderConfig",
        "externalId": "config-reference",
        "patch": {"supported": true},
        "bulk": {"supported": true, "maxOperations": 1000, "maxPayloadSize": 1048576},
        "filter": {"supported": true, "maxResults": 200},
        "changePassword": {"supported": false},
        "sort": {"supported": true},
        "etag": {"supported": true},
        "authenticationSchemes": [],
        "meta": {
            "resourceType": "ServiceProviderConfig",
            "location": "https://example.com/scim/v2/ServiceProviderConfig",
            "version": "W/\"config\""
        }
    });
    scim.validate(&config_resource, ResourceOperation::Response)?;

    let unknown = json!({
        "schemas": [RESOURCE_TYPE_SCHEMA],
        "id": "User",
        "name": "User",
        "endpoint": "/Users",
        "schema": CORE_USER_SCHEMA,
        "unsupported": true
    });
    let error = scim
        .validate(&unknown, ResourceOperation::CreateRequest)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown discovery attribute error"))?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Schema(SchemaError::Attribute(AttributeError::Unknown { ref path }))
            if path == &format!("{RESOURCE_TYPE_SCHEMA}.unsupported")
    ));

    Ok(())
}

#[test]
fn registers_and_validates_custom_extension() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = SchemaRegistry::scim_v2();
    let urn = "urn:example:params:scim:schemas:extension:billing:2.0:User";
    registry.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(urn)
            .attribute("plan", AttributeType::String)
            .attribute("customerId", AttributeType::String)
            .build()?,
    )?;

    let user = User::builder()
        .user_name("sebas@example.com")
        .try_extension(
            urn,
            serde_json::json!({"plan": "enterprise", "customerId": "cus_123"}),
        )?
        .build();

    assert!(registry.contains(urn));
    Scim::new(registry).validate(&user, ResourceOperation::CreateRequest)?;
    Ok(())
}
