use scimera::v2::{
    error::{JsonValueKind, PathBoundary, PathError, SearchError},
    ListQuery, SchemaRegistry, ScimError, ScimStatus, ScimType, SearchRequest, SortOrder, SortSpec,
    CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA,
};
use serde_json::{json, Value};

#[test]
fn list_and_search_requests_build_sort_specs() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([("sortBy", "userName")])?;
    let query_sort = query
        .sort_spec()?
        .ok_or_else(|| std::io::Error::other("expected query sort spec"))?;
    assert_eq!(query_sort.path().as_str(), "userName");
    assert_eq!(query_sort.order(), SortOrder::Ascending);

    let request = SearchRequest {
        sort_by: Some("meta.lastModified".to_owned()),
        sort_order: Some(SortOrder::Descending),
        ..SearchRequest::default()
    };
    let request_sort = request
        .sort_spec()?
        .ok_or_else(|| std::io::Error::other("expected request sort spec"))?;
    assert_eq!(request_sort.path().as_str(), "meta.lastModified");
    assert_eq!(request_sort.order(), SortOrder::Descending);
    Ok(())
}

#[test]
fn sorts_json_values_case_insensitively_by_default() -> Result<(), Box<dyn std::error::Error>> {
    let mut resources = vec![
        json!({"id": "3", "userName": "charlie"}),
        json!({"id": "1", "userName": "Alice"}),
        json!({"id": "2", "userName": "bob"}),
    ];

    SortSpec::new("userName", SortOrder::Ascending)?.sort_json_values(&mut resources)?;

    assert_eq!(
        string_values(&resources, "userName")?,
        ["Alice", "bob", "charlie"]
    );
    Ok(())
}

#[test]
fn registry_sorting_honors_case_exact_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![
        json!({"schemas": [CORE_USER_SCHEMA], "id": "a"}),
        json!({"schemas": [CORE_USER_SCHEMA], "id": "B"}),
        json!({"schemas": [CORE_USER_SCHEMA], "id": "c"}),
    ];

    SortSpec::new("id", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)?;

    assert_eq!(string_values(&resources, "id")?, ["B", "a", "c"]);
    Ok(())
}

#[test]
fn registry_sorting_rejects_unknown_sort_by_attribute() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut registry_resources = vec![json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "1",
        "userName": "ada"
    })];

    let error = SortSpec::new("localOnly", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut registry_resources, &registry)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown sortBy error"))?;

    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Search(SearchError::UnknownSortAttribute { .. })
    ));

    let mut schema_free_resources = vec![
        json!({"id": "2", "localOnly": "beta"}),
        json!({"id": "1", "localOnly": "alpha"}),
    ];
    SortSpec::new("localOnly", SortOrder::Ascending)?
        .sort_json_values(&mut schema_free_resources)?;
    assert_eq!(string_values(&schema_free_resources, "id")?, ["1", "2"]);
    Ok(())
}

#[test]
fn registry_sorting_rejects_unknown_extension_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "1",
        "userName": "ada"
    })];

    let error = SortSpec::new(
        "urn:example:params:scim:schemas:extension:missing:2.0:User:code",
        SortOrder::Ascending,
    )?
    .sort_json_values_with_registry(&mut resources, &registry)
    .err()
    .ok_or_else(|| std::io::Error::other("expected unknown extension sortBy error"))?;

    assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Search(SearchError::UnknownSortAttribute { .. })
    ));
    Ok(())
}

#[test]
fn registry_sorting_requires_resource_schemas() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![json!({
        "id": "1",
        "userName": "ada"
    })];

    let error = SortSpec::new("userName", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing schemas sortBy error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Search(SearchError::MissingResourceSchemas)
    ));
    Ok(())
}

#[test]
fn registry_sorting_rejects_unknown_resource_schema_entries(
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let missing = "urn:example:params:scim:schemas:extension:missing:2.0:User";
    let mut resources = vec![json!({
        "schemas": [CORE_USER_SCHEMA, missing],
        "id": "1",
        "userName": "ada"
    })];

    let error = SortSpec::new("userName", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)
        .err()
        .ok_or_else(|| std::io::Error::other("expected unknown schema sortBy error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Search(SearchError::ResourceFault { .. })
    ));
    Ok(())
}

#[test]
fn sorts_missing_values_last_for_ascending_and_first_for_descending(
) -> Result<(), Box<dyn std::error::Error>> {
    let ascending = SortSpec::new("userName", SortOrder::Ascending)?;
    let descending = SortSpec::new("userName", SortOrder::Descending)?;
    let mut resources = vec![
        json!({"id": "bob", "userName": "bob"}),
        json!({"id": "missing"}),
        json!({"id": "alice", "userName": "alice"}),
    ];

    ascending.sort_json_values(&mut resources)?;
    assert_eq!(
        string_values(&resources, "id")?,
        ["alice", "bob", "missing"]
    );

    descending.sort_json_values(&mut resources)?;
    assert_eq!(
        string_values(&resources, "id")?,
        ["missing", "bob", "alice"]
    );
    Ok(())
}

#[test]
fn sorts_multi_valued_complex_attributes_by_primary_value() -> Result<(), Box<dyn std::error::Error>>
{
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![
        json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "uses-primary",
            "emails": [
                {"value": "z@example.com"},
                {"value": "b@example.com", "primary": true}
            ]
        }),
        json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "uses-first",
            "emails": [
                {"value": "a@example.com"}
            ]
        }),
        json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "uses-primary-c",
            "emails": [
                {"value": "x@example.com"},
                {"value": "c@example.com", "primary": true}
            ]
        }),
    ];

    SortSpec::new("emails.value", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)?;

    assert_eq!(
        string_values(&resources, "id")?,
        ["uses-first", "uses-primary", "uses-primary-c"]
    );
    Ok(())
}

#[test]
fn registry_sorting_compares_datetime_instants() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![
        json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "later",
            "meta": {"lastModified": "2023-12-31T23:00:00Z"}
        }),
        json!({
            "schemas": [CORE_USER_SCHEMA],
            "id": "earlier",
            "meta": {"lastModified": "2024-01-01T00:00:00+02:00"}
        }),
    ];

    SortSpec::new("meta.lastModified", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)?;

    assert_eq!(string_values(&resources, "id")?, ["earlier", "later"]);
    Ok(())
}

#[test]
fn registry_sorting_sorts_registered_extension_attributes() -> Result<(), Box<dyn std::error::Error>>
{
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![
        json!({
            "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
            "id": "support",
            ENTERPRISE_USER_SCHEMA: {"department": "Support"}
        }),
        json!({
            "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
            "id": "engineering",
            ENTERPRISE_USER_SCHEMA: {"department": "engineering"}
        }),
        json!({
            "schemas": [CORE_USER_SCHEMA, ENTERPRISE_USER_SCHEMA],
            "id": "missing",
            ENTERPRISE_USER_SCHEMA: {}
        }),
    ];

    SortSpec::new(
        format!("{ENTERPRISE_USER_SCHEMA}:department"),
        SortOrder::Ascending,
    )?
    .sort_json_values_with_registry(&mut resources, &registry)?;

    assert_eq!(
        string_values(&resources, "id")?,
        ["engineering", "support", "missing"]
    );
    Ok(())
}

#[test]
fn registry_sorting_rejects_complex_attribute_without_sub_attribute(
) -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![json!({
        "schemas": [CORE_USER_SCHEMA],
        "id": "1",
        "name": {"givenName": "Ada"}
    })];

    let error = SortSpec::new("name", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)
        .err()
        .ok_or_else(|| std::io::Error::other("expected complex sort error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn rejects_filtered_or_blank_sort_paths() -> Result<(), Box<dyn std::error::Error>> {
    let blank_error = SortSpec::new(" ", SortOrder::Ascending)
        .err()
        .ok_or_else(|| std::io::Error::other("expected blank sortBy error"))?;
    let filtered_error = SortSpec::new("emails[type eq \"work\"].value", SortOrder::Ascending)
        .err()
        .ok_or_else(|| std::io::Error::other("expected filtered sortBy error"))?;

    assert_eq!(blank_error.scim_type(), Some(ScimType::InvalidValue));
    assert_eq!(filtered_error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn sorting_distinguishes_bad_request_path_from_bad_resource_value(
) -> Result<(), Box<dyn std::error::Error>> {
    let request_error = SortSpec::new("name.family.given", SortOrder::Ascending)
        .err()
        .ok_or_else(|| std::io::Error::other("expected sort path error"))?;
    assert_eq!(request_error.status(), ScimStatus::BAD_REQUEST);
    assert!(matches!(
        request_error,
        ScimError::Search(SearchError::SortPath {
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::Sort,
                actual: 3,
                maximum: 2,
            },
        })
    ));

    let sentinel = "sort-resource-secret-123";
    let mut resources = vec![json!({"userName": {sentinel: true}})];
    let resource_error = SortSpec::new("userName", SortOrder::Ascending)?
        .sort_json_values(&mut resources)
        .err()
        .ok_or_else(|| std::io::Error::other("expected sort value type error"))?;
    let response = resource_error.to_error_response();
    assert_eq!(resource_error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert!(matches!(
        resource_error,
        ScimError::Search(SearchError::SortValueType {
            actual: JsonValueKind::Object,
            ..
        })
    ));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains(sentinel));
    Ok(())
}

#[test]
fn datetime_sort_preserves_resource_parse_source() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SchemaRegistry::scim_v2();
    let mut resources = vec![json!({
        "schemas": [CORE_USER_SCHEMA],
        "meta": {"lastModified": "not-a-date"}
    })];
    let error = SortSpec::new("meta.lastModified", SortOrder::Ascending)?
        .sort_json_values_with_registry(&mut resources, &registry)
        .err()
        .ok_or_else(|| std::io::Error::other("expected resource dateTime error"))?;

    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert!(matches!(
        error,
        ScimError::Search(SearchError::ResourceDateTime { source: _, .. })
    ));
    Ok(())
}

fn string_values(
    resources: &[Value],
    field: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut values = Vec::new();
    for resource in resources {
        let value = resource
            .get(field)
            .and_then(Value::as_str)
            .ok_or_else(|| std::io::Error::other(format!("missing string field {field}")))?;
        values.push(value.to_owned());
    }
    Ok(values)
}
