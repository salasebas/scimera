use scimera::v2::{
    decode_unvalidated,
    error::{
        FilterError, PathBoundary, PathError, ProjectionError, ProjectionSelector, SearchError,
    },
    ListResponse, PageRequest, Pagination, PaginationMethod, Projection, Query, Scim, ScimError,
    ScimLimits, ScimStatus, ScimType, SearchRequest, SortOrder, CORE_USER_SCHEMA,
    LIST_RESPONSE_SCHEMA, SEARCH_REQUEST_SCHEMA,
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
    assert_eq!(
        query.sort().map(|sort| sort.order()),
        Some(SortOrder::Ascending)
    );
    assert_eq!(query.index_page(100).offset(), 2);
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

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Pairs<'a> = &'a [(&'a str, &'a str)];

/// Parses the same search through every entry point.
fn every_request(
    scim: &Scim,
    pairs: Pairs<'_>,
) -> Result<[(&'static str, Query); 4], Box<dyn std::error::Error>> {
    let body = search_body(pairs);
    Ok([
        ("GET", scim.query(pairs.iter().copied())?),
        (
            "tolerant GET",
            scim.query_tolerant(pairs.iter().copied())?.into_strict()?,
        ),
        ("POST", scim.search(&body)?),
        ("tolerant POST", scim.search_tolerant(&body)?.into_strict()?),
    ])
}

fn every_error(scim: &Scim, pairs: Pairs<'_>) -> Result<[ScimError; 4], &'static str> {
    let body = search_body(pairs);
    Ok([
        scim.query(pairs.iter().copied()).err().ok_or("GET")?,
        scim.query_tolerant(pairs.iter().copied())
            .err()
            .ok_or("tolerant GET")?,
        scim.search(&body).err().ok_or("POST")?,
        scim.search_tolerant(&body).err().ok_or("tolerant POST")?,
    ])
}

fn search_body(pairs: Pairs<'_>) -> String {
    let fields = pairs.iter().map(|(name, value)| {
        let value = match *name {
            "startIndex" | "count" => value.parse::<i64>().map_or(json!(value), |n| json!(n)),
            "attributes" | "excludedAttributes" => value.split(',').collect(),
            _ => json!(value),
        };
        ((*name).to_owned(), value)
    });
    let mut body: serde_json::Map<_, _> = fields.collect();
    body.insert("schemas".to_owned(), json!([SEARCH_REQUEST_SCHEMA]));
    Value::Object(body).to_string()
}

const fn window(page: Pagination) -> (usize, usize) {
    (page.start_index(), page.count())
}

#[test]
fn get_and_post_resolve_the_same_page() -> TestResult {
    const BAD_CURSOR: Result<Page<'static>, Option<ScimType>> = Err(Some(ScimType::InvalidCursor));
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Page<'a> {
        Index(usize, usize),
        Cursor(Option<&'a str>, usize),
    }
    let by_index = |start, count| Ok(Page::Index(start, count));
    let by_cursor = |cursor, count| Ok(Page::Cursor(cursor, count));

    // Request, page without cursor support, page with both methods.
    let cases: &[(Pairs<'_>, (usize, usize), Result<Page<'_>, _>)] = &[
        (&[], (1, 25), by_index(1, 25)),
        (&[("startIndex", "0")], (1, 25), by_index(1, 25)),
        (&[("startIndex", "-10")], (1, 25), by_index(1, 25)),
        (
            &[("startIndex", "3"), ("count", "150")],
            (3, 150),
            by_index(3, 150),
        ),
        (&[("count", "0")], (1, 0), by_index(1, 0)),
        (&[("count", "-1")], (1, 0), by_index(1, 0)),
        (&[("count", "200")], (1, 200), by_index(1, 200)),
        (&[("count", "201")], (1, 200), by_index(1, 200)),
        (&[("cursor", "")], (1, 25), by_cursor(None, 25)),
        (
            &[("cursor", "abc"), ("count", "5")],
            (1, 5),
            by_cursor(Some("abc"), 5),
        ),
        (
            &[("cursor", "abc"), ("count", "201")],
            (1, 200),
            by_cursor(Some("abc"), 200),
        ),
        (
            &[("cursor", "abc"), ("startIndex", "2"), ("count", "5")],
            (2, 5),
            BAD_CURSOR,
        ),
        (&[("cursor", "a/b"), ("count", "5")], (1, 5), BAD_CURSOR),
        (
            &[("cursor", "a/b"), ("startIndex", "1")],
            (1, 25),
            BAD_CURSOR,
        ),
    ];

    for (pairs, index_only, both) in cases {
        for (kind, query) in every_request(&Scim::default(), pairs)? {
            assert_eq!(
                window(query.index_page(25)),
                *index_only,
                "{kind} {pairs:?}"
            );
            let page = query
                .page(PaginationMethod::Index, 25)
                .map(|page| match page {
                    PageRequest::Index(page) => Page::Index(page.start_index(), page.count()),
                    PageRequest::Cursor { cursor, count } => Page::Cursor(cursor, count),
                })
                .map_err(|error| error.scim_type());
            assert_eq!(&page, both, "{kind} {pairs:?}");
        }
    }
    Ok(())
}

#[test]
fn index_only_provider_returns_the_requested_rows() -> TestResult {
    let rows: Vec<usize> = (1..=30).collect();
    for (kind, query) in every_request(&Scim::default(), &[("cursor", "abc"), ("count", "5")])? {
        assert_eq!(query.index_page(25).slice(&rows), [1, 2, 3, 4, 5], "{kind}");
        assert_eq!(query.cursor(), Some("abc"), "{kind}");
    }
    Ok(())
}

#[test]
fn default_method_applies_without_an_explicit_position() -> TestResult {
    let cases: &[(Pairs<'_>, usize)] = &[(&[], 25), (&[("count", "5")], 5)];
    for (pairs, expected) in cases {
        for (kind, query) in every_request(&Scim::default(), pairs)? {
            assert_eq!(
                query.page(PaginationMethod::Cursor, 25)?,
                PageRequest::Cursor {
                    cursor: None,
                    count: *expected
                },
                "{kind}"
            );
        }
    }
    for (kind, query) in every_request(&Scim::default(), &[("startIndex", "1"), ("count", "5")])? {
        let page = query.page(PaginationMethod::Cursor, 25)?;
        assert_eq!(page, PageRequest::Index(query.index_page(25)), "{kind}");
    }
    Ok(())
}

#[test]
fn excess_count_can_be_rejected_and_keeps_the_requested_value() -> TestResult {
    let scim = Scim::default().with_limits(ScimLimits {
        max_search_results: 500,
        ..ScimLimits::default()
    });
    for (kind, query) in every_request(&scim, &[("count", "501")])? {
        assert_eq!(query.count(), Some(501), "{kind}");
        assert_eq!(query.index_page(25).count(), 500, "{kind}");
        let error = query.reject_excess_count().err();
        assert!(
            matches!(
                error,
                Some(ScimError::Search(SearchError::InvalidCount {
                    actual: 501,
                    maximum: 500,
                }))
            ),
            "{kind}: {error:?}"
        );
    }
    for pairs in [&[][..], &[("count", "500")]] {
        for (_, query) in every_request(&scim, pairs)? {
            query.reject_excess_count()?;
        }
    }
    Ok(())
}

#[test]
fn default_count_is_capped() -> TestResult {
    let query = Scim::default().query([("", ""); 0])?;
    assert_eq!(query.index_page(1_000).count(), 200);
    Ok(())
}

#[test]
fn count_outside_the_integer_range_is_an_invalid_value() -> TestResult {
    let scim = Scim::default();
    for count in [
        "18446744073709551616",
        "170141183460469231731687303715884105728",
        "2.5",
    ] {
        let body = format!(r#"{{"count":{count}}}"#);
        let errors = [
            scim.query([("count", count)]).err(),
            scim.query_tolerant([("count", count)]).err(),
            scim.search(&body).err(),
            scim.search_tolerant(&body).err(),
        ];
        for error in errors {
            let error = error.ok_or("expected count error")?;
            assert_eq!(error.scim_type(), Some(ScimType::InvalidValue), "{count}");
        }
    }
    Ok(())
}

#[test]
fn page_request_debug_redacts_the_cursor() -> TestResult {
    let query = Scim::default().query([("cursor", "secret-token")])?;
    let page = query.page(PaginationMethod::Index, 25)?;
    assert!(!format!("{page:?}").contains("secret-token"));
    Ok(())
}

#[test]
fn get_and_post_reject_both_projection_selectors() -> TestResult {
    let pairs = &[("attributes", "userName"), ("excludedAttributes", "emails")];
    let scim = Scim::default();
    let single = scim.projection(*pairs).err().ok_or("projection")?;
    for error in every_error(&scim, pairs)?.into_iter().chain([single]) {
        assert!(matches!(
            error,
            ScimError::Projection(ProjectionError::ConflictingSelectors)
        ));
        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    }
    Ok(())
}

#[test]
fn get_and_post_report_a_path_limit_before_a_selector_conflict() -> TestResult {
    let scim = Scim::default().with_limits(ScimLimits {
        max_projection_paths: 1,
        ..ScimLimits::default()
    });
    let pairs = &[
        ("attributes", "userName,displayName"),
        ("excludedAttributes", "emails"),
    ];
    for error in every_error(&scim, pairs)? {
        assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    }
    Ok(())
}

#[test]
fn an_empty_selector_does_not_conflict() -> TestResult {
    let scim = Scim::default();
    let query = scim.query([("attributes", "userName"), ("excludedAttributes", "")])?;
    assert_eq!(query.projection().attributes(), ["userName"]);
    let query = scim.search(r#"{"attributes": ["userName"], "excludedAttributes": []}"#)?;
    assert_eq!(query.projection().attributes(), ["userName"]);
    Ok(())
}

#[test]
fn null_empty_and_absent_lists_give_the_same_request() -> TestResult {
    let scim = Scim::default();
    for name in ["attributes", "excludedAttributes"] {
        for value in [json!(null), json!([])] {
            let body = json!({"count": 5, name: value}).to_string();
            for query in [
                scim.search(&body)?,
                scim.search_tolerant(&body)?.into_strict()?,
            ] {
                assert_eq!(query.projection(), &Projection::default());
                assert_eq!(query.count(), Some(5));
            }
        }
        assert!(scim.search(json!({name: [null]}).to_string()).is_err());
        assert!(scim.search(json!({name: "userName"}).to_string()).is_err());
    }
    Ok(())
}

#[test]
fn search_accepts_only_absent_or_exact_schemas() -> TestResult {
    let scim = Scim::default();
    assert_eq!(scim.search(r#"{"count": 5}"#)?.count(), Some(5));
    for schemas in [
        json!(null),
        json!([]),
        json!(["urn:example:wrong"]),
        json!([SEARCH_REQUEST_SCHEMA, "urn:example:extra"]),
    ] {
        let body = json!({"schemas": schemas}).to_string();
        assert!(scim.search(&body).is_err(), "{body}");
        assert!(scim.search_tolerant(&body).is_err(), "{body}");
    }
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
    assert_eq!(
        query.sort().map(|sort| sort.order()),
        Some(SortOrder::Descending)
    );
    assert_eq!(query.index_page(100).offset(), 2);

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

    assert_eq!(query.index_page(100).count(), 5);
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
    assert_eq!(query.index_page(100).offset(), 1);
    assert_eq!(query.projection().attributes(), ["userName"]);

    request.start_index = None;
    let query = Scim::default().search(request.to_json_string()?)?;
    assert_eq!(query.index_page(100).count(), 10);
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
    assert_eq!(query.index_page(100).offset(), 1);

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

    assert_eq!(query.index_page(100).count(), 5);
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
fn search_request_json_helper_redacts_invalid_cursor() -> Result<(), Box<dyn std::error::Error>> {
    let secret_cursor = "cursor/secret-token-123";
    let body = json!({
        "schemas": [SEARCH_REQUEST_SCHEMA],
        "cursor": secret_cursor
    });
    let query = Scim::default().search(body.to_string())?;
    let error = query
        .page(PaginationMethod::Index, 25)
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
    let response = query.index_response(&[user()], 5)?;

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
        .index_response(&[user()], 0)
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
    let response = query.index_response::<Value>(&[], 3)?;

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
