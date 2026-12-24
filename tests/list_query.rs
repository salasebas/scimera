use scimera::v2::{
    error::{
        FilterError, PathBoundary, PathError, ProjectionError, ProjectionSelector, SearchError,
    },
    ListQuery, ListResponse, MaybeFilter, PageRequest, Pagination, PaginationMethod, ScimError,
    ScimLimits, ScimStatus, ScimType, SearchRequest, SortOrder, TolerantListQuery,
    TolerantSearchRequest, LIST_RESPONSE_SCHEMA, SEARCH_REQUEST_SCHEMA,
};
use serde_json::json;

#[test]
fn parses_list_query_pairs() -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs([
        ("attributes", "userName,emails"),
        ("filter", r#"userName eq "sebas@example.com""#),
        ("sortBy", "userName"),
        ("sortOrder", "ascending"),
        ("startIndex", "3"),
        ("count", "25"),
    ])?;

    assert_eq!(query.attributes, vec!["userName", "emails"]);
    assert_eq!(query.sort_order, Some(SortOrder::Ascending));
    assert_eq!(query.index_page(100, ScimLimits::default()).offset(), 2);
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

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Pairs<'a> = &'a [(&'a str, &'a str)];
type PageOutcome<'a> = Result<PageRequest<'a>, Option<ScimType>>;

/// Runs a check against the same search in all four request types.
macro_rules! for_each_request {
    ($pairs:expr, |$request:ident, $kind:ident| $check:block) => {{
        let pairs: Pairs<'_> = $pairs;
        let body = search_body(pairs);
        let text = body.to_string();
        {
            let ($request, $kind) = (ListQuery::from_pairs(pairs.iter().copied())?, "GET");
            $check
        }
        {
            let $request = TolerantListQuery::from_pairs(pairs.iter().copied())?;
            let $kind = "tolerant GET";
            $check
        }
        {
            let ($request, $kind) = (SearchRequest::from_json_str(&text)?, "POST");
            $check
        }
        {
            let $request: SearchRequest = serde_json::from_value(body.clone())?;
            $request.validate()?;
            let $kind = "serde POST";
            $check
        }
        {
            let $request: TolerantSearchRequest = serde_json::from_value(body)?;
            $request.validate()?;
            let $kind = "tolerant POST";
            $check
        }
    }};
}

fn search_body(pairs: Pairs<'_>) -> serde_json::Value {
    let fields = pairs.iter().map(|(name, value)| {
        let value = match *name {
            "startIndex" | "count" => value.parse::<i64>().map_or(json!(value), |n| json!(n)),
            _ => json!(value),
        };
        ((*name).to_owned(), value)
    });
    let mut body: serde_json::Map<_, _> = fields.collect();
    body.insert("schemas".to_owned(), json!([SEARCH_REQUEST_SCHEMA]));
    body.into()
}

const fn index(start_index: usize, count: usize) -> Pagination {
    Pagination { start_index, count }
}

const fn cursor(cursor: Option<&str>, count: usize) -> PageOutcome<'_> {
    Ok(PageRequest::Cursor { cursor, count })
}

#[test]
fn get_and_post_resolve_the_same_page() -> TestResult {
    const BAD_CURSOR: PageOutcome<'static> = Err(Some(ScimType::InvalidCursor));
    let by_index = |start, count| Ok(PageRequest::Index(index(start, count)));
    let limits = ScimLimits::default();

    // Request, page without cursor support, page with both methods.
    let cases: &[(Pairs<'_>, Pagination, PageOutcome<'_>)] = &[
        (&[], index(1, 25), by_index(1, 25)),
        (&[("startIndex", "0")], index(1, 25), by_index(1, 25)),
        (&[("startIndex", "-10")], index(1, 25), by_index(1, 25)),
        (
            &[("startIndex", "3"), ("count", "150")],
            index(3, 150),
            by_index(3, 150),
        ),
        (&[("count", "0")], index(1, 0), by_index(1, 0)),
        (&[("count", "-1")], index(1, 0), by_index(1, 0)),
        (&[("count", "200")], index(1, 200), by_index(1, 200)),
        (&[("count", "201")], index(1, 200), by_index(1, 200)),
        (&[("cursor", "")], index(1, 25), cursor(None, 25)),
        (
            &[("cursor", "abc"), ("count", "5")],
            index(1, 5),
            cursor(Some("abc"), 5),
        ),
        (
            &[("cursor", "abc"), ("count", "201")],
            index(1, 200),
            cursor(Some("abc"), 200),
        ),
        (
            &[("cursor", "abc"), ("startIndex", "2"), ("count", "5")],
            index(2, 5),
            BAD_CURSOR,
        ),
        (
            &[("cursor", "a/b"), ("count", "5")],
            index(1, 5),
            BAD_CURSOR,
        ),
        (
            &[("cursor", "a/b"), ("startIndex", "1")],
            index(1, 25),
            BAD_CURSOR,
        ),
    ];

    for (pairs, index_only, both) in cases {
        for_each_request!(pairs, |request, kind| {
            assert_eq!(
                request.index_page(25, limits),
                *index_only,
                "{kind} {pairs:?}"
            );
            let page = request
                .page(PaginationMethod::Index, 25, limits)
                .map_err(|error| error.scim_type());
            assert_eq!(&page, both, "{kind} {pairs:?}");
        });
    }
    Ok(())
}

#[test]
fn index_only_provider_returns_the_requested_rows() -> TestResult {
    let rows: Vec<usize> = (1..=30).collect();
    for_each_request!(&[("cursor", "abc"), ("count", "5")], |request, kind| {
        let page = request.index_page(25, ScimLimits::default());
        let served: Vec<_> = rows.iter().skip(page.offset()).take(page.count).collect();
        assert_eq!(served, [&1, &2, &3, &4, &5], "{kind}");
    });
    Ok(())
}

#[test]
fn default_method_applies_without_an_explicit_position() -> TestResult {
    let limits = ScimLimits::default();
    let cases: &[(Pairs<'_>, PageRequest<'_>)] = &[
        (
            &[],
            PageRequest::Cursor {
                cursor: None,
                count: 25,
            },
        ),
        (
            &[("count", "5")],
            PageRequest::Cursor {
                cursor: None,
                count: 5,
            },
        ),
        (
            &[("startIndex", "1"), ("count", "5")],
            PageRequest::Index(index(1, 5)),
        ),
    ];
    for (pairs, expected) in cases {
        for_each_request!(pairs, |request, kind| {
            let page = request.page(PaginationMethod::Cursor, 25, limits)?;
            assert_eq!(&page, expected, "{kind} {pairs:?}");
        });
    }
    Ok(())
}

#[test]
fn excess_count_can_be_rejected_and_keeps_the_requested_value() -> TestResult {
    let limits = ScimLimits {
        max_search_results: 500,
        ..ScimLimits::default()
    };
    for_each_request!(&[("count", "501")], |request, kind| {
        assert_eq!(request.count, Some(501), "{kind}");
        assert_eq!(request.index_page(25, limits).count, 500, "{kind}");
        let error = request.reject_excess_count(limits).err();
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
    });
    for pairs in [&[][..], &[("count", "500")]] {
        for_each_request!(pairs, |request, _kind| {
            request.reject_excess_count(limits)?;
        });
    }
    Ok(())
}

#[test]
fn default_count_is_capped() {
    let page = ListQuery::default().index_page(1_000, ScimLimits::default());
    assert_eq!(page.count, 200);
}

#[test]
fn count_outside_the_integer_range_is_an_invalid_value() -> TestResult {
    for count in [
        "18446744073709551616",
        "170141183460469231731687303715884105728",
        "2.5",
    ] {
        let body = format!(r#"{{"count":{count}}}"#);
        let errors = [
            ListQuery::from_pairs([("count", count)]).err(),
            TolerantListQuery::from_pairs([("count", count)]).err(),
            SearchRequest::from_json_str(&body).err(),
        ];
        for error in errors {
            let error = error.ok_or_else(|| std::io::Error::other("expected count error"))?;
            assert_eq!(error.scim_type(), Some(ScimType::InvalidValue), "{count}");
        }
        assert!(serde_json::from_str::<SearchRequest>(&body).is_err());
        assert!(serde_json::from_str::<TolerantSearchRequest>(&body).is_err());
    }
    Ok(())
}

#[test]
fn page_request_debug_redacts_the_cursor() -> TestResult {
    let query = ListQuery::from_pairs([("cursor", "secret-token")])?;
    let page = query.page(PaginationMethod::Index, 25, ScimLimits::default())?;
    assert!(!format!("{page:?}").contains("secret-token"));
    Ok(())
}

#[test]
fn get_and_post_reject_both_projection_selectors() -> TestResult {
    let pairs = [("attributes", "userName"), ("excludedAttributes", "emails")];
    let body = json!({"attributes": ["userName"], "excludedAttributes": ["emails"]});
    let text = body.to_string();
    let hand_built = ListQuery {
        attributes: vec!["userName".to_owned()],
        excluded_attributes: vec!["emails".to_owned()],
        ..ListQuery::default()
    };
    let errors = [
        ListQuery::from_pairs(pairs).err(),
        TolerantListQuery::from_pairs(pairs).err(),
        ListQuery::from_json_str(&text).err(),
        TolerantListQuery::from_json_str(&text).err(),
        SearchRequest::from_json_str(&text).err(),
        serde_json::from_value::<SearchRequest>(body.clone())?
            .validate()
            .err(),
        serde_json::from_value::<TolerantSearchRequest>(body)?
            .validate()
            .err(),
        hand_built.projection().err(),
    ];
    for (position, error) in errors.into_iter().enumerate() {
        let error = error.ok_or_else(|| std::io::Error::other(format!("accepted {position}")))?;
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
    let limits = ScimLimits {
        max_projection_paths: 1,
        ..ScimLimits::default()
    };
    let pairs = [
        ("attributes", "userName,displayName"),
        ("excludedAttributes", "emails"),
    ];
    let body = json!({
        "attributes": ["userName", "displayName"],
        "excludedAttributes": ["emails"]
    });
    let errors = [
        ListQuery::from_pairs_with_limits(pairs, limits).err(),
        TolerantListQuery::from_pairs_with_limits(pairs, limits).err(),
        serde_json::from_value::<SearchRequest>(body.clone())?
            .validate_with_limits(limits)
            .err(),
        serde_json::from_value::<TolerantSearchRequest>(body)?
            .validate_with_limits(limits)
            .err(),
    ];
    for error in errors {
        let scim_type = error.and_then(|error| error.scim_type());
        assert_eq!(scim_type, Some(ScimType::TooMany));
    }
    Ok(())
}

#[test]
fn an_empty_selector_does_not_conflict() -> TestResult {
    let query = ListQuery::from_pairs([("attributes", "userName"), ("excludedAttributes", "")])?;
    assert_eq!(query.projection()?.attributes(), ["userName"]);
    let request = SearchRequest::from_json_value(json!({
        "attributes": ["userName"],
        "excludedAttributes": []
    }))?;
    assert_eq!(request.projection()?.attributes(), ["userName"]);
    Ok(())
}

#[test]
fn null_empty_and_absent_lists_give_the_same_request() -> TestResult {
    let absent = json!({"count": 5});
    for name in ["attributes", "excludedAttributes"] {
        for value in [json!(null), json!([])] {
            let mut body = absent.clone();
            body[name] = value;
            let text = body.to_string();

            assert_eq!(
                SearchRequest::from_json_str(&text)?,
                SearchRequest::from_json_value(absent.clone())?
            );
            assert_eq!(
                serde_json::from_str::<SearchRequest>(&text)?,
                serde_json::from_value(absent.clone())?
            );
            assert_eq!(
                serde_json::from_str::<TolerantSearchRequest>(&text)?.into_strict()?,
                SearchRequest::from_json_value(absent.clone())?
            );
            assert_eq!(
                ListQuery::from_json_str(&text)?,
                ListQuery::from_json_value(absent.clone())?
            );
            assert_eq!(
                TolerantListQuery::from_json_str(&text)?.into_strict()?,
                ListQuery::from_json_value(absent.clone())?
            );
        }
        assert!(SearchRequest::from_json_value(json!({name: [null]})).is_err());
        assert!(SearchRequest::from_json_value(json!({name: "userName"})).is_err());
    }
    Ok(())
}

#[test]
fn search_request_accepts_only_absent_or_exact_schemas() -> TestResult {
    let request = SearchRequest::from_json_value(json!({"count": 5}))?;
    assert_eq!(request.schemas, [SEARCH_REQUEST_SCHEMA]);
    assert_eq!(
        request.to_json_value()?["schemas"],
        json!([SEARCH_REQUEST_SCHEMA])
    );
    let tolerant: TolerantSearchRequest = serde_json::from_value(json!({"count": 5}))?;
    tolerant.validate()?;
    assert_eq!(tolerant.schemas, [SEARCH_REQUEST_SCHEMA]);

    for schemas in [json!([]), json!(null), json!(["urn:example:wrong"])] {
        assert!(
            SearchRequest::from_json_value(json!({"schemas": schemas})).is_err(),
            "{schemas}"
        );
    }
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
        ("filter", r#"userName eq "sebas"#),
        ("sortBy", "userName"),
        ("sortOrder", "descending"),
        ("startIndex", "3"),
        ("count", "25"),
    ])?;

    assert_eq!(query.attributes, vec!["userName", "emails"]);
    assert_eq!(query.sort_order, Some(SortOrder::Descending));
    assert_eq!(query.index_page(100, ScimLimits::default()).offset(), 2);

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
    assert_eq!(request.index_page(100, ScimLimits::default()).offset(), 1);
    assert!(request.projection().is_ok());

    request.start_index = None;
    assert_eq!(request.index_page(100, ScimLimits::default()).count, 10);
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
fn search_request_validation_rejects_bad_schema() -> Result<(), Box<dyn std::error::Error>> {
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
    assert_eq!(request.index_page(100, ScimLimits::default()).offset(), 1);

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
    assert!(request.projection().is_err());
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
    assert!(request.projection().is_err());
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
fn invalid_cursor_diagnostics_are_redacted() -> Result<(), Box<dyn std::error::Error>> {
    let secret_cursor = "cursor/secret-token-123";
    let request = SearchRequest::from_json_value(json!({"cursor": secret_cursor}))?;
    let error = request
        .page(PaginationMethod::Index, 25, ScimLimits::default())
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
