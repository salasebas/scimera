use scimera::v2::{
    error::{
        FilterError, PathBoundary, PathError, ProjectionError, ProjectionSelector, SearchError,
    },
    ListQuery, ListResponse, MaybeFilter, Pagination, ScimError, ScimLimits, ScimStatus, ScimType,
    SearchRequest, SortOrder, TolerantListQuery, TolerantSearchRequest, LIST_RESPONSE_SCHEMA,
    SEARCH_REQUEST_SCHEMA,
};
use serde_json::json;

#[test]
fn parses_list_query_pairs() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([
        ("attributes", "userName,emails"),
        ("excludedAttributes", "groups"),
        ("filter", r#"userName eq "sebas@example.com""#),
        ("sortBy", "userName"),
        ("sortOrder", "ascending"),
        ("startIndex", "3"),
        ("count", "25"),
    ])?;

    assert_eq!(query.attributes, vec!["userName", "emails"]);
    assert_eq!(query.excluded_attributes, vec!["groups"]);
    assert_eq!(query.sort_order, Some(SortOrder::Ascending));
    assert_eq!(query.pagination(100)?.map(|value| value.offset()), Some(2));
    assert_eq!(
        query.filter.as_ref().map(ToString::to_string),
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
    let error =
        ListQuery::from_pairs_with_limits([("attributes", "userName,emails,displayName")], limits)
            .err()
            .ok_or_else(|| std::io::Error::other("expected projection path limit error"))?;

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
    let query = ListQuery {
        attributes: vec!["userName".to_owned(), "emails".to_owned()],
        ..ListQuery::default()
    };
    let error = query
        .projection_with_limits(limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected projection path limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn list_query_normalizes_zero_start_index_to_one() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([("startIndex", "0"), ("count", "5")])?;

    assert_eq!(query.start_index, Some(1));
    assert_eq!(query.pagination(100)?.map(|value| value.offset()), Some(0));
    Ok(())
}

#[test]
fn list_query_normalizes_negative_start_index_to_one() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([("startIndex", "-10"), ("count", "5")])?;

    assert_eq!(query.start_index, Some(1));
    assert_eq!(query.pagination(100)?.map(|value| value.offset()), Some(0));
    Ok(())
}

#[test]
fn list_query_normalizes_negative_count_to_zero() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([("count", "-1")])?;

    assert_eq!(query.start_index, Some(1));
    assert_eq!(query.count, Some(0));
    assert_eq!(query.pagination(100)?.map(|value| value.count), Some(0));
    Ok(())
}

#[test]
fn list_query_defaults_start_index_when_count_requests_pagination(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([("count", "5")])?;

    assert_eq!(query.start_index, Some(1));
    assert_eq!(query.pagination(100)?.map(|value| value.offset()), Some(0));
    Ok(())
}

#[test]
fn list_query_preserves_empty_cursor_without_index_start() -> Result<(), Box<dyn std::error::Error>>
{
    let query = ListQuery::from_pairs([("cursor", ""), ("count", "5")])?;

    assert_eq!(query.cursor.as_deref(), Some(""));
    assert_eq!(query.count, Some(5));
    assert_eq!(query.start_index, None);
    assert_eq!(query.pagination(100)?, None);
    Ok(())
}

#[test]
fn list_query_rejects_invalid_cursor_characters() -> Result<(), Box<dyn std::error::Error>> {
    let error = ListQuery::from_pairs([("cursor", "abc/def")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid cursor error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn list_query_rejects_cursor_with_start_index() -> Result<(), Box<dyn std::error::Error>> {
    let error = ListQuery::from_pairs([("cursor", "abc"), ("startIndex", "2")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected ambiguous pagination error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn list_query_pagination_rejects_cursor_with_start_index() -> Result<(), Box<dyn std::error::Error>>
{
    let query = ListQuery {
        cursor: Some("abc".to_owned()),
        start_index: Some(2),
        ..ListQuery::default()
    };
    let error = query
        .pagination(100)
        .err()
        .ok_or_else(|| std::io::Error::other("expected ambiguous pagination error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_list_query_rejects_invalid_cursor_characters() -> Result<(), Box<dyn std::error::Error>>
{
    let error = TolerantListQuery::from_pairs([("cursor", "abc+def")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid cursor error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_list_query_rejects_cursor_with_start_index() -> Result<(), Box<dyn std::error::Error>> {
    let error = TolerantListQuery::from_pairs([("cursor", "abc"), ("startIndex", "2")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected ambiguous pagination error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn rejects_count_above_default_search_limit() -> Result<(), Box<dyn std::error::Error>> {
    let error = ListQuery::from_pairs([("count", "201")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected count limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCount));
    Ok(())
}

#[test]
fn parses_count_with_explicit_search_limit() -> Result<(), Box<dyn std::error::Error>> {
    let limits = ScimLimits {
        max_search_results: 500,
        ..ScimLimits::default()
    };
    let query = ListQuery::from_pairs_with_limits([("count", "500")], limits)?;
    let pagination = query
        .pagination_with_limits(100, limits)?
        .ok_or_else(|| std::io::Error::other("expected pagination"))?;

    assert_eq!(pagination.count, 500);
    Ok(())
}

#[test]
fn pagination_default_count_is_separate_from_max_count() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([("startIndex", "2"), ("count", "150")])?;
    let pagination = query
        .pagination(25)?
        .ok_or_else(|| std::io::Error::other("expected pagination"))?;

    assert_eq!(pagination.count, 150);
    assert_eq!(pagination.offset(), 1);
    Ok(())
}

#[test]
fn pagination_constructor_rejects_count_above_default_limit(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Pagination::new(1, usize::MAX)
        .err()
        .ok_or_else(|| std::io::Error::other("expected count limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCount));
    Ok(())
}

#[test]
fn strict_list_query_rejects_invalid_filter() {
    let result = ListQuery::from_pairs([("filter", r#"userName eq "sebas"#)]);
    assert!(result.is_err());
}

#[test]
fn list_query_from_pairs_rejects_invalid_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let error = ListQuery::from_pairs([("sortBy", "name.family.given")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid sortBy error"))?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn tolerant_list_query_rejects_invalid_sort_by() -> Result<(), Box<dyn std::error::Error>> {
    let error = TolerantListQuery::from_pairs([("sortBy", "name.family.given")])
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid sortBy error"))?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn tolerant_list_query_preserves_fields_when_filter_is_invalid(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = TolerantListQuery::from_pairs([
        ("attributes", "userName,emails"),
        ("excludedAttributes", "groups"),
        ("filter", r#"userName eq "sebas"#),
        ("sortBy", "userName"),
        ("sortOrder", "descending"),
        ("startIndex", "3"),
        ("count", "25"),
    ])?;

    assert_eq!(query.attributes, vec!["userName", "emails"]);
    assert_eq!(query.excluded_attributes, vec!["groups"]);
    assert_eq!(query.sort_order, Some(SortOrder::Descending));
    assert_eq!(query.pagination(100)?.map(|value| value.offset()), Some(2));

    let invalid = match query.filter.as_ref() {
        Some(MaybeFilter::Invalid(invalid)) => invalid,
        other => {
            return Err(
                std::io::Error::other(format!("expected invalid filter, got {other:?}")).into(),
            );
        }
    };
    assert_eq!(invalid.raw, r#"userName eq "sebas"#);

    let strict = query.into_strict();
    let error = strict
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid filter error"))?;
    let scim_error: ScimError = error.into();
    assert_eq!(scim_error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn tolerant_list_query_valid_filter_converts_to_strict() -> Result<(), Box<dyn std::error::Error>> {
    let query = TolerantListQuery::from_pairs([
        ("filter", r#"userName eq "sebas@example.com""#),
        ("count", "5"),
    ])?;
    let strict = query.into_strict()?;

    assert_eq!(strict.count, Some(5));
    assert_eq!(
        strict.filter.as_ref().map(ToString::to_string),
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
    assert_eq!(
        request.pagination(100)?.map(|value| value.offset()),
        Some(1)
    );
    assert!(request.projection().is_ok());

    request.start_index = None;
    assert_eq!(request.pagination(100)?.map(|value| value.count), Some(10));
    Ok(())
}

#[test]
fn search_request_projection_with_limits_rejects_invalid_path(
) -> Result<(), Box<dyn std::error::Error>> {
    let request = SearchRequest {
        attributes: vec!["name.family.given".to_owned()],
        ..SearchRequest::default()
    };
    let error = request
        .projection_with_limits(ScimLimits::default())
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid projection path error"))?;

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
fn search_request_validation_rejects_bad_schema_and_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let bad_schema = SearchRequest {
        schemas: vec!["urn:example:wrong".to_owned()],
        ..SearchRequest::default()
    };
    assert_eq!(
        bad_schema
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid schema error"))?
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
            .ok_or_else(|| std::io::Error::other("expected extra schema error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let duplicate_schema = TolerantSearchRequest {
        schemas: vec![
            SEARCH_REQUEST_SCHEMA.to_owned(),
            SEARCH_REQUEST_SCHEMA.to_owned(),
        ],
        ..TolerantSearchRequest::default()
    };
    assert_eq!(
        duplicate_schema
            .validate()
            .err()
            .ok_or_else(|| std::io::Error::other("expected duplicate schema error"))?
            .scim_type(),
        Some(ScimType::InvalidValue)
    );

    let bad_start = SearchRequest {
        start_index: Some(0),
        ..SearchRequest::default()
    };
    assert!(bad_start.validate().is_err());
    assert!(bad_start.pagination(100).is_err());
    Ok(())
}

#[test]
fn search_request_normalizes_zero_start_index_to_one() -> Result<(), Box<dyn std::error::Error>> {
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "startIndex": 0,
        "count": 5
    }))?;

    request.validate()?;
    assert_eq!(request.start_index, Some(1));
    assert_eq!(
        request.pagination(100)?.map(|value| value.offset()),
        Some(0)
    );
    Ok(())
}

#[test]
fn search_request_normalizes_negative_start_index_to_one() -> Result<(), Box<dyn std::error::Error>>
{
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "startIndex": -10,
        "count": 5
    }))?;

    request.validate()?;
    assert_eq!(request.start_index, Some(1));
    assert_eq!(
        request.pagination(100)?.map(|value| value.offset()),
        Some(0)
    );
    Ok(())
}

#[test]
fn search_request_normalizes_negative_count_to_zero() -> Result<(), Box<dyn std::error::Error>> {
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "count": -1
    }))?;

    request.validate()?;
    assert_eq!(request.start_index, Some(1));
    assert_eq!(request.count, Some(0));
    assert_eq!(request.pagination(100)?.map(|value| value.count), Some(0));
    Ok(())
}

#[test]
fn search_request_preserves_empty_cursor_without_index_start(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": "",
        "count": 5
    }))?;

    request.validate()?;
    assert_eq!(request.cursor.as_deref(), Some(""));
    assert_eq!(request.count, Some(5));
    assert_eq!(request.start_index, None);
    assert_eq!(request.pagination(100)?, None);
    Ok(())
}

#[test]
fn search_request_validation_rejects_invalid_cursor() -> Result<(), Box<dyn std::error::Error>> {
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": "abc/def"
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid cursor error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn search_request_validation_rejects_cursor_with_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": "abc",
        "startIndex": 2
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected ambiguous pagination error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    assert!(request.pagination(100).is_err());
    Ok(())
}

#[test]
fn tolerant_search_request_validation_rejects_invalid_cursor(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: TolerantSearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": "abc+def"
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid cursor error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCursor));
    Ok(())
}

#[test]
fn tolerant_search_request_validation_rejects_cursor_with_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: TolerantSearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": "abc",
        "startIndex": 2
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected ambiguous pagination error"))?;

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
        .ok_or_else(|| std::io::Error::other("expected invalid sortBy error"))?;

    assert_sort_path_error(&error);
    Ok(())
}

#[test]
fn tolerant_search_request_validate_rejects_invalid_sort_by_without_losing_invalid_filter(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: TolerantSearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "filter": "emails[type eq",
        "sortBy": "name.family.given"
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid sortBy error"))?;

    assert_sort_path_error(&error);
    assert!(matches!(
        request.filter.as_ref(),
        Some(MaybeFilter::Invalid(_))
    ));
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
        .ok_or_else(|| std::io::Error::other("expected count limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidCount));
    assert!(request.pagination(100).is_err());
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

    request.validate_with_limits(limits)?;
    let pagination = request
        .pagination_with_limits(100, limits)?
        .ok_or_else(|| std::io::Error::other("expected pagination"))?;

    assert_eq!(pagination.count, 500);
    Ok(())
}

#[test]
fn search_request_default_count_is_separate_from_max_count(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: SearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "startIndex": 2,
        "count": 150
    }))?;
    let pagination = request
        .pagination(25)?
        .ok_or_else(|| std::io::Error::other("expected pagination"))?;

    assert_eq!(pagination.count, 150);
    assert_eq!(pagination.offset(), 1);
    Ok(())
}

#[test]
fn strict_search_request_rejects_invalid_filter() {
    let result: Result<SearchRequest, _> = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "filter": "emails[type eq",
        "startIndex": 2,
        "count": 10
    }));

    assert!(result.is_err());
}

#[test]
fn tolerant_search_request_preserves_fields_when_filter_is_invalid(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: TolerantSearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "attributes": ["userName"],
        "filter": "emails[type eq",
        "sortBy": "userName",
        "sortOrder": "ascending",
        "startIndex": 2,
        "count": 10
    }))?;

    request.validate()?;
    assert_eq!(request.attributes, vec!["userName"]);
    assert!(request.excluded_attributes.is_empty());
    assert_eq!(request.sort_by.as_deref(), Some("userName"));
    assert_eq!(request.sort_order, Some(SortOrder::Ascending));
    assert_eq!(
        request.pagination(100)?.map(|value| value.offset()),
        Some(1)
    );

    let invalid = match request.filter.as_ref() {
        Some(MaybeFilter::Invalid(invalid)) => invalid,
        other => {
            return Err(
                std::io::Error::other(format!("expected invalid filter, got {other:?}")).into(),
            );
        }
    };
    assert_eq!(invalid.raw, "emails[type eq");

    let strict = request.into_strict();
    let error = strict
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid filter error"))?;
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
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(request.projection().is_ok());
    Ok(())
}

#[test]
fn tolerant_search_request_validation_rejects_projection_without_losing_invalid_filter(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: TolerantSearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "attributes": ["userName"],
        "excludedAttributes": ["emails"],
        "filter": "emails[type eq"
    }))?;
    let error = request
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    let invalid = match request.filter.as_ref() {
        Some(MaybeFilter::Invalid(invalid)) => invalid,
        other => {
            return Err(
                std::io::Error::other(format!("expected invalid filter, got {other:?}")).into(),
            );
        }
    };
    assert_eq!(invalid.raw, "emails[type eq");
    assert!(request.projection().is_ok());
    Ok(())
}

#[test]
fn list_query_strict_projection_helper_rejects_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let query =
        ListQuery::from_pairs([("attributes", "userName"), ("excludedAttributes", "emails")])?;
    let error = query
        .validate_strict_projection()
        .err()
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(query.projection().is_ok());
    Ok(())
}

#[test]
fn tolerant_list_query_strict_projection_helper_rejects_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = TolerantListQuery::from_pairs([
        ("attributes", "userName"),
        ("excludedAttributes", "emails"),
        ("filter", r#"userName eq "sebas"#),
    ])?;
    let error = query
        .validate_strict_projection()
        .err()
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        query.filter.as_ref(),
        Some(MaybeFilter::Invalid(_))
    ));
    assert!(query.projection().is_ok());
    Ok(())
}

#[test]
fn tolerant_search_request_valid_filter_converts_to_strict(
) -> Result<(), Box<dyn std::error::Error>> {
    let request: TolerantSearchRequest = serde_json::from_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "filter": "active eq true",
        "count": 5
    }))?;
    let strict = request.into_strict()?;

    assert_eq!(strict.count, Some(5));
    assert_eq!(
        strict.filter.as_ref().map(ToString::to_string),
        Some("active eq true".to_owned())
    );
    Ok(())
}

#[test]
fn list_query_json_helpers_preserve_filter_reason() -> Result<(), Box<dyn std::error::Error>> {
    let input = r#"{"filter":"userName eq"}"#;
    let errors = [
        ListQuery::from_json_str(input).err(),
        ListQuery::from_json_slice(input.as_bytes()).err(),
        ListQuery::from_json_value(json!({"filter": "userName eq"})).err(),
    ];

    for error in errors {
        let error = error.ok_or_else(|| std::io::Error::other("expected invalid filter"))?;
        assert!(matches!(
            &error,
            ScimError::Filter(FilterError::Grammar { .. })
        ));
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn search_request_json_helpers_preserve_filter_reason() -> Result<(), Box<dyn std::error::Error>> {
    let input = format!(r#"{{"schemas":["{SEARCH_REQUEST_SCHEMA}"],"filter":"userName eq"}}"#);
    let errors = [
        SearchRequest::from_json_str(&input).err(),
        SearchRequest::from_json_slice(input.as_bytes()).err(),
        SearchRequest::from_json_value(json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "filter": "userName eq"
        }))
        .err(),
    ];

    for error in errors {
        let error = error.ok_or_else(|| std::io::Error::other("expected invalid filter"))?;
        assert!(matches!(
            &error,
            ScimError::Filter(FilterError::Grammar { .. })
        ));
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn search_request_json_helpers_validate_projection_at_ingress(
) -> Result<(), Box<dyn std::error::Error>> {
    let input = format!(
        r#"{{"schemas":["{SEARCH_REQUEST_SCHEMA}"],"excludedAttributes":["name.family.given"]}}"#
    );
    let errors = [
        SearchRequest::from_json_str(&input).err(),
        SearchRequest::from_json_slice(input.as_bytes()).err(),
        SearchRequest::from_json_value(json!({
            "schemas": [SEARCH_REQUEST_SCHEMA],
            "excludedAttributes": ["name.family.given"]
        }))
        .err(),
    ];

    for error in errors {
        let error = error.ok_or_else(|| std::io::Error::other("expected projection error"))?;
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
    }
    Ok(())
}

#[test]
fn search_request_json_helper_redacts_invalid_cursor() -> Result<(), Box<dyn std::error::Error>> {
    let secret_cursor = "cursor/secret-token-123";
    let error = SearchRequest::from_json_value(json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": secret_cursor
    }))
    .err()
    .ok_or_else(|| std::io::Error::other("expected invalid cursor"))?;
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
    let response = ListResponse::page(vec![json!({"id": "usr_123"})], 5, 2)?;

    response.validate()?;
    assert_eq!(response.total_results, Some(5));
    assert_eq!(response.start_index, Some(2));
    assert_eq!(response.items_per_page, 1);
    Ok(())
}

#[test]
fn list_response_page_rejects_resources_above_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = ListResponse::page(vec![json!({"id": "usr_123"})], 0, 1)
        .err()
        .ok_or_else(|| std::io::Error::other("expected totalResults consistency error"))?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_inconsistent_shape() {
    let response = ListResponse::new(vec![json!({"id": "usr_123"})]).items_per_page(2);

    assert!(response.validate().is_err());
}

#[test]
fn list_response_validation_rejects_items_per_page_above_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse::new(vec![json!({"id": "usr_123"})]).total_results(0);
    let error = response
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected totalResults consistency error"))?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_allows_empty_page_beyond_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse::page(Vec::<serde_json::Value>::new(), 3, 10)?;

    response.validate()?;
    assert_eq!(response.total_results, Some(3));
    assert_eq!(response.start_index, Some(10));
    assert_eq!(response.items_per_page, 0);
    Ok(())
}

#[test]
fn list_response_serializes_cursor_fields_without_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse::new(vec![json!({"id": "usr_123"})])
        .total_results_unknown()
        .next_cursor("abc._~-09");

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
    let response: ListResponse<serde_json::Value> = serde_json::from_value(json!({
        "schemas": [LIST_RESPONSE_SCHEMA],
        "itemsPerPage": 1,
        "Resources": [{"id": "usr_123"}],
        "nextCursor": "next_1"
    }))?;

    response.validate()?;
    assert_eq!(response.total_results, None);
    assert_eq!(response.start_index, None);
    assert_eq!(response.next_cursor.as_deref(), Some("next_1"));
    Ok(())
}

#[test]
fn list_response_deserializes_cursor_response_without_start_index_with_total_results(
) -> Result<(), Box<dyn std::error::Error>> {
    let response: ListResponse<serde_json::Value> = serde_json::from_value(json!({
        "schemas": [LIST_RESPONSE_SCHEMA],
        "totalResults": 10,
        "itemsPerPage": 1,
        "Resources": [{"id": "usr_123"}],
        "nextCursor": "next_1"
    }))?;

    response.validate()?;
    assert_eq!(response.total_results, Some(10));
    assert_eq!(response.start_index, None);
    assert_eq!(response.next_cursor.as_deref(), Some("next_1"));
    Ok(())
}

#[test]
fn list_response_validation_allows_unknown_total_without_cursor_fields(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse::new(vec![json!({"id": "usr_123"})]).total_results_unknown();

    response.validate()?;
    assert_eq!(response.total_results, None);
    Ok(())
}

#[test]
fn list_response_validation_rejects_index_shape_without_start_index(
) -> Result<(), Box<dyn std::error::Error>> {
    let response: ListResponse<serde_json::Value> = serde_json::from_value(json!({
        "schemas": [LIST_RESPONSE_SCHEMA],
        "totalResults": 1,
        "itemsPerPage": 1,
        "Resources": [{"id": "usr_123"}]
    }))?;
    let error = response
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected missing startIndex error"))?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_invalid_cursor_field() -> Result<(), Box<dyn std::error::Error>>
{
    let response = ListResponse::new(Vec::<serde_json::Value>::new()).next_cursor("abc/def");
    let error = response
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid cursor error"))?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_previous_cursor_on_first_page(
) -> Result<(), Box<dyn std::error::Error>> {
    let response = ListResponse::new(Vec::<serde_json::Value>::new()).previous_cursor("prev_1");
    let error = response
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected previousCursor error"))?;

    assert_search_output_error(&error);
    Ok(())
}

#[test]
fn list_response_validation_rejects_duplicate_or_extra_schemas(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut extra = ListResponse::new(vec![json!({"id": "usr_123"})]);
    extra.schemas = vec![
        LIST_RESPONSE_SCHEMA.to_owned(),
        "urn:example:extra".to_owned(),
    ];
    let error = extra
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected extra schema error"))?;
    assert_search_output_error(&error);

    let mut duplicate = ListResponse::new(vec![json!({"id": "usr_123"})]);
    duplicate.schemas = vec![
        LIST_RESPONSE_SCHEMA.to_owned(),
        LIST_RESPONSE_SCHEMA.to_owned(),
    ];
    let error = duplicate
        .validate()
        .err()
        .ok_or_else(|| std::io::Error::other("expected duplicate schema error"))?;
    assert_search_output_error(&error);
    Ok(())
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
