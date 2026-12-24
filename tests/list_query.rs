use scimera::v2::{
    decode_unvalidated,
    error::{
        FilterError, PathBoundary, PathError, ProjectionError, ProjectionSelector, SearchError,
    },
    ListResponse, Pagination, Paging, Query, Scim, ScimError, ScimLimits, ScimStatus, ScimType,
    SearchRequest, SortOrder, CORE_USER_SCHEMA, LIST_RESPONSE_SCHEMA, SEARCH_REQUEST_SCHEMA,
};
use serde_json::{json, Value};

#[test]
fn parses_list_query_pairs() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([
        ("attributes", "userName,emails"),
        ("filter", r#"userName eq "sebas@example.com""#),
        ("sortBy", "userName"),
        ("sortOrder", "ascending"),
        ("startIndex", "3"),
        ("count", "25"),
    ])?;

    assert_eq!(query.projection().attributes(), ["userName", "emails"]);
    assert_eq!(query.projection().excluded_attributes(), ["groups"]);
    assert_eq!(
        query.sort().map(|sort| sort.order()),
        Some(SortOrder::Ascending)
    );
    assert_eq!(index_page(&query, 100)?.offset(), 2);
    assert_eq!(
        query.filter().map(ToString::to_string),
        Some(r#"userName eq "sebas@example.com""#.to_owned())
    );
    Ok(())
}

#[test]
fn list_query_rejects_projection_path_overflow_during_parse(
) -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_projection_paths: 2,
        ..ScimLimits::default()
    };
    let error = Scim::default()
        .with_limits(limits)
        .query([("attributes", "userName,emails,displayName")])
        .err()
        .ok_or("expected projection path limit error")?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn list_query_projection_with_limits_rejects_path_overflow(
) -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_projection_paths: 1,
        ..ScimLimits::default()
    };
    let error = Scim::default()
        .with_limits(limits)
        .projection([("attributes", "userName,emails")])
        .err()
        .ok_or("expected projection path limit error")?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn list_query_normalizes_zero_start_index_to_one() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "0"), ("count", "5")])?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.offset(), 0);
    Ok(())
}

#[test]
fn list_query_normalizes_negative_start_index_to_one() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "-10"), ("count", "5")])?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.offset(), 0);
    Ok(())
}

#[test]
fn list_query_normalizes_negative_count_to_zero() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("count", "-1")])?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.count(), 0);
    Ok(())
}

#[test]
fn list_query_defaults_start_index_when_count_requests_pagination(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("count", "5")])?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.offset(), 0);
    Ok(())
}

#[test]
fn list_query_preserves_empty_cursor_without_index_start() -> Result<(), Box<dyn std::error::Error>>
{
    let query = Scim::default().query([("cursor", ""), ("count", "5")])?;

    assert_eq!(
        query.paging(100)?,
        Paging::Cursor {
            cursor: "",
            count: 5
        }
    );
    Ok(())
}

#[test]
fn list_query_rejects_invalid_cursor_characters() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query([("cursor", "abc/def")])
        .err()
        .ok_or("expected invalid cursor error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn list_query_rejects_cursor_with_start_index() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query([("cursor", "abc"), ("startIndex", "2")])
        .err()
        .ok_or("expected ambiguous pagination error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_list_query_rejects_invalid_cursor_characters() -> Result<(), Box<dyn std::error::Error>>
{
    let error = Scim::default()
        .query_tolerant([("cursor", "abc+def")])
        .err()
        .ok_or("expected invalid cursor error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_list_query_rejects_cursor_with_start_index() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query_tolerant([("cursor", "abc"), ("startIndex", "2")])
        .err()
        .ok_or("expected ambiguous pagination error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn rejects_count_above_default_search_limit() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query([("count", "201")])
        .err()
        .ok_or("expected count limit error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCount));
    Ok(())
}

#[test]
fn parses_count_with_explicit_search_limit() -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_search_results: 500,
        ..ScimLimits::default()
    };
    let query = Scim::default()
        .with_limits(limits)
        .query([("count", "500")])?;

    assert_eq!(index_page(&query, 100)?.count(), 500);
    Ok(())
}

#[test]
fn pagination_default_count_is_separate_from_max_count() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "2"), ("count", "150")])?;
    let pagination = index_page(&query, 25)?;

    assert_eq!(pagination.count(), 150);
    assert_eq!(pagination.offset(), 1);
    Ok(())
}

#[test]
fn pagination_default_count_rejects_count_above_default_limit(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "1")])?;
    let error = query
        .paging(usize::MAX)
        .err()
        .ok_or("expected count limit error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCount));
    Ok(())
}

#[test]
fn strict_list_query_rejects_invalid_filter() {
    let result = Scim::default().query([("filter", r#"userName eq "sebas"#)]);
    assert!(result.is_err());
}

#[test]
fn list_query_from_pairs_rejects_invalid_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query([("sortBy", "name.family.given")])
        .err()
        .ok_or("expected invalid sortBy error")?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn tolerant_list_query_rejects_invalid_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query_tolerant([("sortBy", "name.family.given")])
        .err()
        .ok_or("expected invalid sortBy error")?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn tolerant_list_query_preserves_fields_when_filter_is_invalid(
) -> Result<(), Box<dyn std::error::Error>> {
    let pairs = [
        ("attributes", "userName,emails"),
        ("filter", r#"userName eq "sebas"#),
        ("sortBy", "userName"),
        ("sortOrder", "descending"),
        ("startIndex", "3"),
        ("count", "25"),
    ];
    let tolerant = Scim::default().query_tolerant(pairs)?;
    let invalid = tolerant.invalid_filter().ok_or("expected invalid filter")?;
    assert_eq!(invalid.raw(), r#"userName eq "sebas"#);

    let query = tolerant.discard_invalid_filter();
    assert_eq!(query.projection().attributes(), ["userName", "emails"]);
    assert_eq!(query.projection().excluded_attributes(), ["groups"]);
    assert_eq!(
        query.sort().map(|sort| sort.order()),
        Some(SortOrder::Descending)
    );
    assert_eq!(index_page(&query, 100)?.offset(), 2);

    let error = Scim::default()
        .query_tolerant(pairs)?
        .into_strict()
        .err()
        .ok_or("expected invalid filter error")?;
    let scim_error: ScimError = error.into();
    assert_eq!(scim_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn tolerant_list_query_valid_filter_converts_to_strict() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default()
        .query_tolerant([
            ("filter", r#"userName eq "sebas@example.com""#),
            ("count", "5"),
        ])?
        .into_strict()?;

    assert_eq!(index_page(&query, 100)?.count(), 5);
    assert_eq!(
        query.filter().map(ToString::to_string),
        Some(r#"userName eq "sebas@example.com""#.to_owned())
    );
    Ok(())
}

#[test]
fn search_request_defaults_schema_and_exposes_query_helpers(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut request = SearchRequest {
        attributes: vec!["userName".to_owned()],
        start_index: Some(2),
        count: Some(10),
        ..SearchRequest::default()
    };

    request.validate()?;
    assert_eq!(request.schemas, vec![SEARCH_REQUEST_SCHEMA.to_owned()]);
    let query = Scim::default().search(request.to_json_string()?)?;
    assert_eq!(index_page(&query, 100)?.offset(), 1);
    assert_eq!(query.projection().attributes(), ["userName"]);

    request.start_index = None;
    let query = Scim::default().search(request.to_json_string()?)?;
    assert_eq!(index_page(&query, 100)?.count(), 10);
    Ok(())
}

#[test]
fn search_request_projection_with_limits_rejects_invalid_path(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "attributes": ["name.family.given"]
            })
            .to_string(),
        )
        .err()
        .ok_or("expected invalid projection path error")?;

    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::Path {
            selector: ProjectionSelector::Attributes,
            index: 0,
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::Attributes,
                actual: 3,
                maximum: 2,
            },
        })
    ));
    Ok(())
}

#[test]
fn search_request_validation_rejects_bad_schema() -> Result<(), Box<dyn std::error::Error>> {
    let bad_schema = SearchRequest {
        schemas: vec!["urn:example:wrong".to_owned()],
        ..SearchRequest::default()
    };
    assert_eq!(
        bad_schema
            .validate()
            .err()
            .ok_or("expected invalid schema error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let extra_schema = SearchRequest {
        schemas: vec![
            SEARCH_REQUEST_SCHEMA.to_owned(),
            "urn:example:extra".to_owned(),
        ],
        ..SearchRequest::default()
    };
    assert_eq!(
        extra_schema
            .validate()
            .err()
            .ok_or("expected extra schema error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let duplicate_schema = json!({
        "schemas": [SEARCH_REQUEST_SCHEMA, SEARCH_REQUEST_SCHEMA]
    });
    assert_eq!(
        Scim::default()
            .search_tolerant(duplicate_schema.to_string())
            .err()
            .ok_or("expected duplicate schema error")?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let bad_start = SearchRequest {
        start_index: Some(0),
        ..SearchRequest::default()
    };
    assert!(bad_start.validate().is_err());
    Ok(())
}

#[test]
fn search_request_normalizes_zero_start_index_to_one() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().search(
        json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "startIndex": 0, "count": 5
        })
        .to_string(),
    )?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.offset(), 0);
    Ok(())
}

#[test]
fn search_request_normalizes_negative_start_index_to_one() -> Result<(), Box<dyn std::error::Error>>
{
    let query = Scim::default().search(
        json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "startIndex": -10, "count": 5
        })
        .to_string(),
    )?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.offset(), 0);
    Ok(())
}

#[test]
fn search_request_normalizes_negative_count_to_zero() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().search(
        json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "count": -1
        })
        .to_string(),
    )?;
    let page = index_page(&query, 100)?;

    assert_eq!(page.start_index(), 1);
    assert_eq!(page.count(), 0);
    Ok(())
}

#[test]
fn search_request_preserves_empty_cursor_without_index_start(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().search(
        json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "cursor": "", "count": 5
        })
        .to_string(),
    )?;

    assert_eq!(
        query.paging(100)?,
        Paging::Cursor {
            cursor: "",
            count: 5
        }
    );
    Ok(())
}

#[test]
fn search_request_validation_rejects_invalid_cursor() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "cursor": "abc/def"
            })
            .to_string(),
        )
        .err()
        .ok_or("expected invalid cursor error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn search_request_validation_rejects_cursor_with_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "cursor": "abc", "startIndex": 2
            })
            .to_string(),
        )
        .err()
        .ok_or("expected ambiguous pagination error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_search_request_validation_rejects_invalid_cursor(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search_tolerant(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "cursor": "abc+def"
            })
            .to_string(),
        )
        .err()
        .ok_or("expected invalid cursor error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_search_request_validation_rejects_cursor_with_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search_tolerant(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "cursor": "abc", "startIndex": 2
            })
            .to_string(),
        )
        .err()
        .ok_or("expected ambiguous pagination error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn search_request_validate_rejects_invalid_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let request = SearchRequest {
        sort_by: Some("name.family.given".to_owned()),
        ..SearchRequest::default()
    };
    let error = request
        .validate()
        .err()
        .ok_or("expected invalid sortBy error")?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn tolerant_search_request_validate_rejects_invalid_sort_by_with_invalid_filter(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search_tolerant(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "filter": "emails[type eq", "sortBy": "name.family.given"
            })
            .to_string(),
        )
        .err()
        .ok_or("expected invalid sortBy error")?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn search_request_rejects_count_above_configured_limit() -> Result<(), Box<dyn std::error::Error>> {
    let request = SearchRequest {
        count: Some(usize::MAX),
        ..SearchRequest::default()
    };
    let error = request
        .validate()
        .err()
        .ok_or("expected count limit error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCount));
    Ok(())
}

#[test]
fn search_request_accepts_count_with_explicit_limit() -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_search_results: 500,
        ..ScimLimits::default()
    };
    let request = SearchRequest {
        count: Some(500),
        ..SearchRequest::default()
    };
    let query = Scim::default()
        .with_limits(limits)
        .search(request.to_json_string()?)?;

    assert_eq!(index_page(&query, 100)?.count(), 500);
    Ok(())
}

#[test]
fn search_request_default_count_is_separate_from_max_count(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().search(
        json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "startIndex": 2, "count": 150
        })
        .to_string(),
    )?;
    let pagination = index_page(&query, 25)?;

    assert_eq!(pagination.count(), 150);
    assert_eq!(pagination.offset(), 1);
    Ok(())
}

#[test]
fn strict_search_request_rejects_invalid_filter() {
    let result = Scim::default().search(
        json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "filter": "emails[type eq", "startIndex": 2, "count": 10
        })
        .to_string(),
    );

    assert!(result.is_err());
}

#[test]
fn tolerant_search_request_preserves_fields_when_filter_is_invalid(
) -> Result<(), Box<dyn std::error::Error>> {
    let input = json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "attributes": ["userName"],
        "filter": "emails[type eq",
        "sortBy": "userName",
        "sortOrder": "ascending",
        "startIndex": 2,
        "count": 10
    })
    .to_string();
    let tolerant = Scim::default().search_tolerant(&input)?;
    let invalid = tolerant.invalid_filter().ok_or("expected invalid filter")?;
    assert_eq!(invalid.raw(), "emails[type eq");

    let query = tolerant.discard_invalid_filter();
    assert_eq!(query.projection().attributes(), ["userName"]);
    assert!(query.projection().excluded_attributes().is_empty());
    assert_eq!(
        query.sort().map(|sort| sort.path().to_string()),
        Some("userName".to_owned())
    );
    assert_eq!(
        query.sort().map(|sort| sort.order()),
        Some(SortOrder::Ascending)
    );
    assert_eq!(index_page(&query, 100)?.offset(), 1);

    let error = Scim::default()
        .search_tolerant(&input)?
        .into_strict()
        .err()
        .ok_or("expected invalid filter error")?;
    let scim_error: ScimError = error.into();
    assert_eq!(scim_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn search_request_validation_rejects_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = SearchRequest {
        attributes: vec!["userName".to_owned()],
        excluded_attributes: vec!["emails".to_owned()],
        ..SearchRequest::default()
    };
    let error = request
        .validate()
        .err()
        .ok_or("expected strict projection error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn tolerant_search_request_validation_rejects_projection_with_invalid_filter(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search_tolerant(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "attributes": ["userName"], "excludedAttributes": ["emails"], "filter": "emails[type eq"
    })
    .to_string())
        .err()
        .ok_or("expected strict projection error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn list_query_strict_projection_helper_rejects_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let query =
        Scim::default().query([("attributes", "userName"), ("excludedAttributes", "emails")])?;
    assert_eq!(query.projection().attributes(), ["userName"]);

    let error = query
        .deny_conflicting_selectors()
        .err()
        .ok_or("expected strict projection error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn tolerant_list_query_strict_projection_helper_rejects_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let tolerant = Scim::default().query_tolerant([
        ("attributes", "userName"),
        ("excludedAttributes", "emails"),
        ("filter", r#"userName eq "sebas"#),
    ])?;
    assert!(tolerant.invalid_filter().is_some());

    let query = tolerant.discard_invalid_filter();
    assert_eq!(query.projection().attributes(), ["userName"]);
    let error = query
        .deny_conflicting_selectors()
        .err()
        .ok_or("expected strict projection error")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn tolerant_search_request_valid_filter_converts_to_strict(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default()
        .search_tolerant(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "filter": "active eq true", "count": 5
            })
            .to_string(),
        )?
        .into_strict()?;

    assert_eq!(index_page(&query, 100)?.count(), 5);
    assert_eq!(
        query.filter().map(ToString::to_string),
        Some("active eq true".to_owned())
    );
    Ok(())
}

#[test]
fn list_query_preserves_filter_reason() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .query([("filter", "userName eq")])
        .err()
        .ok_or("expected invalid filter")?;

    assert!(matches!(
        &error,
        ScimError::Filter(FilterError::Grammar { .. })
    ));
    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn search_request_json_helpers_preserve_filter_reason() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "filter": "userName eq"
            })
            .to_string(),
        )
        .err()
        .ok_or("expected invalid filter")?;

    assert!(matches!(
        &error,
        ScimError::Filter(FilterError::Grammar { .. })
    ));
    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn search_request_json_helpers_validate_projection_at_ingress(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .search(
            json!({
                "schemas": [SEARCH_REQUEST_SCHEMA],
                "excludedAttributes": ["name.family.given"]
            })
            .to_string(),
        )
        .err()
        .ok_or("expected projection error")?;

    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::Path {
            selector: ProjectionSelector::ExcludedAttributes,
            index: 0,
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::ExcludedAttributes,
                actual: 3,
                maximum: 2,
            },
        })
    ));
    Ok(())
}

#[test]
fn invalid_cursor_diagnostics_are_redacted() -> Result<(), Box<dyn std::error::Error>> {
    let secret_cursor = "cursor/secret-token-123";
    let body = json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": secret_cursor
    });
    let error = Scim::default()
        .search(body.to_string())
        .err()
        .ok_or("expected invalid cursor")?;
    let response = error.to_error_response();

    assert!(matches!(
        error,
        ScimError::Search(SearchError::InvalidCursor)
    ));
    assert!(!response
        .detail
        .as_deref()
        .unwrap_or_default()
        .contains(secret_cursor));
    Ok(())
}

#[test]
fn search_error_reasons_map_cursor_and_count_semantics() {
    let expired = ScimError::from(SearchError::ExpiredCursor);
    assert_eq!(expired.scim_type(), Some(ScimType::ExpiredCursor));

    let count = ScimError::from(SearchError::InvalidCount {
        actual: 201,
        maximum: 200,
    });
    assert!(matches!(
        count,
        ScimError::Search(SearchError::InvalidCount {
            actual: 201,
            maximum: 200
        })
    ));
}

#[test]
fn list_response_page_validates_shape() -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "2")])?;
    let response = query.page(&[user()], 5)?;

    response.validate()?;
    assert_eq!(response.total_results, Some(5));
    assert_eq!(response.start_index, Some(2));
    assert_eq!(response.items_per_page, 1);
    Ok(())
}

#[test]
fn list_response_page_rejects_resources_above_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "1")])?;
    let error = query
        .page(&[user()], 0)
        .err()
        .ok_or("expected totalResults consistency error")?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_inconsistent_shape() {
    let response = ListResponse {
        items_per_page: 2,
        ..complete(vec![json!({"id": "usr_123"})])
    };

    assert!(response.validate().is_err());
}

#[test]
fn list_response_validation_rejects_items_per_page_above_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse {
        total_results: Some(0),
        ..complete(vec![json!({"id": "usr_123"})])
    };
    let error = response
        .validate()
        .err()
        .ok_or("expected totalResults consistency error")?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_allows_empty_page_beyond_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = Scim::default().query([("startIndex", "10")])?;
    let response = query.page::<Value>(&[], 3)?;

    response.validate()?;
    assert_eq!(response.total_results, Some(3));
    assert_eq!(response.start_index, Some(10));
    assert_eq!(response.items_per_page, 0);
    Ok(())
}

#[test]
fn list_response_serializes_cursor_fields_without_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse {
        total_results: None,
        next_cursor: Some("abc._~-09".to_owned()),
        ..complete(vec![json!({"id": "usr_123"})])
    };

    response.validate()?;
    let value = serde_json::to_value(response)?;

    assert!(value.get("totalResults").is_none());
    assert_eq!(value["nextCursor"], "abc._~-09");
    assert!(value.get("previousCursor").is_none());
    Ok(())
}

#[test]
fn list_response_deserializes_cursor_response_without_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "schemas": [LIST_RESPONSE_SCHEMA],
        "itemsPerPage": 1,
        "Resources": [{"id": "usr_123"}],
        "nextCursor": "next_1"
    });
    let response = decode_unvalidated::<ListResponse<Value>>(body.to_string())?;

    response.validate()?;
    assert_eq!(response.total_results, None);
    assert_eq!(response.start_index, None);
    assert_eq!(response.next_cursor.as_deref(), Some("next_1"));
    Ok(())
}

#[test]
fn list_response_deserializes_cursor_response_without_start_index_with_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "schemas": [LIST_RESPONSE_SCHEMA],
        "totalResults": 10,
        "itemsPerPage": 1,
        "Resources": [{"id": "usr_123"}],
        "nextCursor": "next_1"
    });
    let response = decode_unvalidated::<ListResponse<Value>>(body.to_string())?;

    response.validate()?;
    assert_eq!(response.total_results, Some(10));
    assert_eq!(response.start_index, None);
    assert_eq!(response.next_cursor.as_deref(), Some("next_1"));
    Ok(())
}

#[test]
fn list_response_validation_allows_unknown_total_without_cursor_fields(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse {
        total_results: None,
        ..complete(vec![json!({"id": "usr_123"})])
    };

    response.validate()?;
    assert_eq!(response.total_results, None);
    Ok(())
}

#[test]
fn list_response_validation_rejects_index_shape_without_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let body = json!({
        "schemas": [LIST_RESPONSE_SCHEMA],
        "totalResults": 1,
        "itemsPerPage": 1,
        "Resources": [{"id": "usr_123"}]
    });
    let response = decode_unvalidated::<ListResponse<Value>>(body.to_string())?;
    let error = response
        .validate()
        .err()
        .ok_or("expected missing startIndex error")?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_invalid_cursor_field() -> Result<(), Box<dyn std::error::Error>>
{
    let response = ListResponse {
        next_cursor: Some("abc/def".to_owned()),
        ..complete(Vec::new())
    };
    let error = response
        .validate()
        .err()
        .ok_or("expected invalid cursor error")?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_previous_cursor_on_first_page(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse {
        previous_cursor: Some("prev_1".to_owned()),
        ..complete(Vec::new())
    };
    let error = response
        .validate()
        .err()
        .ok_or("expected previousCursor error")?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_duplicate_or_extra_schemas(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut extra = complete(vec![json!({"id": "usr_123"})]);
    extra.schemas = vec![
        LIST_RESPONSE_SCHEMA.to_owned(),
        "urn:example:extra".to_owned(),
    ];
    let error = extra
        .validate()
        .err()
        .ok_or("expected extra schema error")?;
    assert_search_output_error(&error);

    let mut duplicate = complete(vec![json!({"id": "usr_123"})]);
    duplicate.schemas = vec![
        LIST_RESPONSE_SCHEMA.to_owned(),
        LIST_RESPONSE_SCHEMA.to_owned(),
    ];
    let error = duplicate
        .validate()
        .err()
        .ok_or("expected duplicate schema error")?;
    assert_search_output_error(&error);
    Ok(())
}

fn index_page(
    query: &Query,
    default_count: usize,
) -> Result<Pagination, Box<dyn std::error::Error>> {
    let Paging::Index(page) = query.paging(default_count)? else {
        return Err("expected pagination".into());
    };
    Ok(page)
}

fn user() -> Value {
    json!({"schemas": [CORE_USER_SCHEMA], "id": "usr_123"})
}

fn complete(resources: Vec<Value>) -> ListResponse<Value> {
    ListResponse {
        schemas: vec![LIST_RESPONSE_SCHEMA.to_owned()],
        total_results: Some(resources.len()),
        start_index: Some(1),
        items_per_page: resources.len(),
        resources,
        next_cursor: None,
        previous_cursor: None,
    }
}

fn assert_sort_path_error(error: &ScimError) {
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Search(SearchError::SortPath {
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::Sort,
                actual: 3,
                maximum: 2,
            },
        })
    ));
}

fn assert_search_output_error(error: &ScimError) {
    assert_eq!(error.status(), ScimStatus::INTERNAL_SERVER_ERROR);
    assert_eq!(error.scim_type(), None);
    assert!(matches!(
        error,
        ScimError::Search(SearchError::OutputInvariant { .. })
    ));
}
