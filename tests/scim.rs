use scimera::v2::{
    decode_unvalidated, schema_free, AnyResource, AttributeType, BulkFailure, BulkSuccess, ETag,
    ErrorResponse, Group, Mutability, PageCursors, PageRequest, PaginationMethod, Projection,
    Returned, Schema, SchemaAttribute, SchemaRegistry, Scim, ScimError, ScimLimits, ScimStatus,
    ScimType, User, CORE_USER_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TENANT: &str = "urn:example:params:scim:schemas:extension:tenant:2.0:User";
const PATCH: &str = "urn:ietf:params:scim:api:messages:2.0:PatchOp";
const BULK: &str = "urn:ietf:params:scim:api:messages:2.0:BulkRequest";

fn tenant(mutability: Mutability, returned: Returned) -> Result<SchemaRegistry, ScimError> {
    let mut schemas = SchemaRegistry::scim_v2();
    let code = SchemaAttribute::builder("code", AttributeType::String)
        .mutability(mutability)
        .returned(returned)
        .build();
    schemas.register_optional_extension(
        CORE_USER_SCHEMA,
        Schema::builder(TENANT).schema_attribute(code).build()?,
    )?;
    Ok(schemas)
}

fn open() -> Result<Scim, ScimError> {
    tenant(Mutability::ReadWrite, Returned::Default).map(Scim::new)
}

fn closed() -> Result<Scim, ScimError> {
    tenant(Mutability::ReadOnly, Returned::Never).map(Scim::new)
}

fn tenant_user() -> Value {
    json!({"schemas": [CORE_USER_SCHEMA, TENANT], "userName": "ada", TENANT: {"code": "a"}})
}

fn patch(operations: Value) -> String {
    json!({"schemas": [PATCH], "Operations": operations}).to_string()
}

fn bulk(operations: Value) -> String {
    json!({"schemas": [BULK], "Operations": operations}).to_string()
}

#[test]
fn every_operation_uses_the_configured_registry() -> TestResult {
    let (open, closed, standard) = (open()?, closed()?, Scim::default());
    let body = tenant_user().to_string();
    let stored: User = open.create(&body)?;
    let code = format!("{TENANT}:code");
    let all = Projection::default();

    assert!(open.create::<Value>(&body).is_ok());
    assert!(open.replace::<User>(&body).is_ok());
    assert!(closed.create::<User>(&body).is_err());
    assert!(closed.create::<Value>(&body).is_err());
    assert!(closed.replace::<User>(&body).is_err());

    assert_eq!(open.project(&stored, &all)?[TENANT]["code"], "a");
    assert_eq!(closed.project(&stored, &all)?[TENANT].get("code"), None);
    let users = [stored.clone()];
    let shown = open.query([("count", "1")])?.index_response(&users, 1)?;
    let hidden = closed.query([("count", "1")])?.index_response(&users, 1)?;
    assert_eq!(shown.resources[0][TENANT]["code"], "a");
    assert_eq!(hidden.resources[0][TENANT].get("code"), None);
    let hidden = closed
        .search(json!({"attributes": [code]}).to_string())?
        .cursor_response(&users, PageCursors::default())?;
    assert_eq!(
        hidden.resources[0].get(TENANT).and_then(|t| t.get("code")),
        None
    );

    let filter = open.filter(&format!(r#"{code} eq "a""#))?;
    assert!(open.matches(&filter, &stored)?);
    assert!(standard.matches(&filter, &stored).is_err());
    let sorted = [("sortBy", code.as_str())];
    assert_eq!(open.query(sorted)?.select(users.clone())?, users);
    assert!(standard.query(sorted)?.select(users).is_err());

    assert_eq!(
        open.schemas_response().resources.len(),
        standard.schemas_response().resources.len() + 1
    );
    let extensions = &open.resource_types_response().resources[0].schema_extensions;
    assert!(extensions
        .iter()
        .any(|extension| extension.schema == TENANT));
    Ok(())
}

#[test]
fn rejected_patch_leaves_every_target_unchanged() -> TestResult {
    let (open, closed) = (open()?, closed()?);
    let body = patch(json!([
        {"op": "replace", "path": "active", "value": false},
        {"op": "replace", "path": format!("{TENANT}:code"), "value": "b"}
    ]));
    let user: User = open.create(tenant_user().to_string())?;

    let mut typed = user.clone();
    let error = closed.patch(&body)?.apply(&mut typed).err();
    assert_eq!(
        error.and_then(|e| e.scim_type()),
        Some(ScimType::Mutability)
    );
    assert_eq!(typed, user);

    let mut document = tenant_user();
    assert!(closed.patch(&body)?.apply(&mut document).is_err());
    assert_eq!(document, tenant_user());

    let mut undecodable = user.clone();
    let wrong_type = patch(json!([
        {"op": "replace", "path": "active", "value": false},
        {"op": "replace", "path": "displayName", "value": 7}
    ]));
    assert!(open.patch(wrong_type)?.apply(&mut undecodable).is_err());
    assert_eq!(undecodable, user);

    let mut schema_free_target = tenant_user();
    let protected = patch(json!([
        {"op": "replace", "path": "active", "value": false},
        {"op": "replace", "path": "id", "value": "other"}
    ]));
    let protected = open.patch(protected)?;
    assert!(schema_free::apply_patch(&protected, &mut schema_free_target).is_err());
    assert_eq!(schema_free_target, tenant_user());

    let accepted = open.patch(&body)?;
    accepted.apply(&mut typed)?;
    accepted.apply(&mut document)?;
    assert_eq!(typed.active, Some(false));
    assert_eq!(document[TENANT]["code"], "b");
    Ok(())
}

#[test]
fn one_patch_applies_to_a_newer_revision() -> TestResult {
    let scim = Scim::default();
    let change = scim.patch(patch(
        json!([{"op": "add", "path": "members", "value": [{"value": "u2"}]}]),
    ))?;
    let mut stale = Group::builder().display_name("Engineering").build();
    let mut newer = Group::builder()
        .display_name("Engineering")
        .user_member("u1")
        .build();

    change.apply(&mut stale)?;
    change.apply(&mut newer)?;

    assert_eq!(stale.members.len(), 1);
    assert_eq!(newer.members.len(), 2);
    Ok(())
}

#[test]
fn every_parser_uses_the_configured_limits() -> TestResult {
    let standard = Scim::default();
    let strict = Scim::default().with_limits(ScimLimits {
        max_filter_length: 40,
        max_search_results: 1,
        max_projection_paths: 1,
        max_patch_operations: 1,
        max_bulk_operations: 1,
        max_bulk_payload_size: 1_000,
        ..ScimLimits::default()
    });
    let text = "x".repeat(41);
    let filter = format!(r#"displayName eq "{text}""#);
    let filtered_path = json!([
        {"op": "remove", "path": format!(r#"emails[value eq "{text}"]"#)}
    ]);
    let remove = json!({"op": "remove", "path": "title"});
    let delete = json!({"method": "DELETE", "path": "/Users/1"});
    let nested = bulk(json!([{
        "method": "PATCH", "path": "/Users/1",
        "data": {"schemas": [PATCH], "Operations": filtered_path}
    }]));

    for (scim, accepts) in [(&standard, true), (&strict, false)] {
        assert_eq!(scim.filter(&filter).is_ok(), accepts);
        assert_eq!(scim.query([("filter", &filter)]).is_ok(), accepts);
        let search = json!({"filter": filter}).to_string();
        assert_eq!(scim.search(&search).is_ok(), accepts);
        let tolerant = scim.search_tolerant(&search)?;
        assert_eq!(tolerant.invalid_filter().is_none(), accepts);
        let tolerant = scim.query_tolerant([("filter", &filter)])?;
        assert_eq!(tolerant.invalid_filter().is_none(), accepts);

        for query in [
            scim.query([("count", "2")])?,
            scim.search(r#"{"count": 2}"#)?,
        ] {
            assert_eq!(query.reject_excess_count().is_ok(), accepts);
        }
        let default_page = scim.query([("", ""); 0])?.index_page(2);
        assert_eq!(default_page.count() == 2, accepts);
        let selectors = [("attributes", "id,name")];
        assert_eq!(scim.query(selectors).is_ok(), accepts);
        assert_eq!(scim.projection(selectors).is_ok(), accepts);

        assert_eq!(scim.patch(patch(filtered_path.clone())).is_ok(), accepts);
        assert_eq!(scim.patch(patch(json!([remove, remove]))).is_ok(), accepts);

        assert_eq!(scim.bulk(bulk(json!([delete, delete]))).is_ok(), accepts);
        let padded = format!("{nested}{}", " ".repeat(1_000));
        assert_eq!(scim.bulk(&padded).is_ok(), accepts);
        assert_eq!(scim.bulk_tolerant(&padded).is_ok(), accepts);
        let mut session = scim.bulk(&nested)?;
        let step = session.next_step().ok_or("one planned step")?;
        assert_eq!(step.patch().is_ok(), accepts);
    }

    let config = strict.service_provider_config().build();
    assert_eq!(config.bulk.max_operations, 1);
    assert_eq!(config.bulk.max_payload_size, 1_000);
    assert_eq!(config.filter.max_results, 1);
    Ok(())
}

#[test]
fn raised_limits_reach_patch_filters_and_pages() -> TestResult {
    let raised = Scim::default().with_limits(ScimLimits {
        max_filter_length: 20_000,
        max_search_results: 300,
        ..ScimLimits::default()
    });
    let path = format!(r#"emails[value eq "{}"]"#, "x".repeat(10_000));
    let body = patch(json!([{"op": "remove", "path": path}]));
    assert!(raised.patch(&body).is_ok());
    assert!(Scim::default().patch(&body).is_err());

    let users = vec![User::builder().user_name("ada").build(); 300];
    let response = raised
        .query([("count", "300")])?
        .index_response(&users, 300)?;
    assert_eq!(response.items_per_page, 300);
    Ok(())
}

#[test]
fn index_response_caps_only_a_requested_page() -> TestResult {
    let scim = Scim::default();
    let users = vec![User::builder().user_name("ada").build(); 201];
    let bare = scim.query([("", ""); 0])?;
    assert_eq!(bare.index_response(&users, 201)?.items_per_page, 201);
    let partial = bare
        .index_response(&users, 300)
        .err()
        .ok_or("oversized partial page")?;
    assert_eq!(partial.status().as_u16(), 500);

    for pair in [("startIndex", "2"), ("count", "300")] {
        let paged = scim.query([pair])?;
        let error = paged
            .index_response(&users, 201)
            .err()
            .ok_or("oversized page")?;
        assert_eq!(error.status().as_u16(), 500);
    }

    let page = scim.query([("startIndex", "2")])?.index_page(25);
    assert_eq!(page.offset(), 1);
    assert_eq!(page.slice(&users).len(), 25);
    assert!(page.slice::<User>(&[]).is_empty());
    Ok(())
}

#[test]
fn responses_cannot_hold_more_resources_than_requested() -> TestResult {
    let scim = Scim::default();
    let users = vec![User::builder().user_name("ada").build(); 2];
    for (count, accepted) in [("0", 0), ("1", 1)] {
        let query = scim.query([("count", count)])?;
        for size in 0..=2 {
            let page = &users[..size];
            let index = query.index_response(page, 2);
            let cursor = query.cursor_response(page, PageCursors::default());
            assert_eq!(index.is_ok(), size <= accepted, "count {count}, {size}");
            assert_eq!(cursor.is_ok(), size <= accepted, "count {count}, {size}");
        }
    }
    Ok(())
}

#[test]
fn cursor_request_gets_the_page_that_the_provider_supports() -> TestResult {
    let scim = Scim::default();
    let users = [User::builder().user_name("ada").build()];
    let query = scim.query([("cursor", "abc"), ("count", "1")])?;

    let index_only = query.index_response(query.index_page(25).slice(&users), 1)?;
    assert_eq!(index_only.start_index, Some(1));
    assert_eq!(
        query.page(PaginationMethod::Index, 25)?,
        PageRequest::Cursor {
            cursor: Some("abc"),
            count: 1
        }
    );
    let bad_token = query
        .cursor_response(
            &users,
            PageCursors {
                next: Some("not a token".to_owned()),
                ..PageCursors::default()
            },
        )
        .err()
        .ok_or("invalid token")?;
    assert_eq!(bad_token.status().as_u16(), 500);

    let with_previous = || PageCursors {
        previous: Some("prev".to_owned()),
        ..PageCursors::default()
    };
    let response = query.cursor_response(&users, with_previous())?;
    response.validate()?;
    assert_eq!(response.to_json_value()?.get("startIndex"), None);
    let first = scim.query([("cursor", "")])?;
    let error = first
        .cursor_response(&users, with_previous())
        .err()
        .ok_or("previous cursor on the first page")?;
    assert_eq!(error.status().as_u16(), 500);
    Ok(())
}

#[test]
fn a_repeated_known_parameter_is_rejected() -> TestResult {
    let scim = Scim::default();
    for (name, value) in [
        ("attributes", "userName"),
        ("excludedAttributes", ""),
        ("filter", "active eq true"),
        ("sortBy", "userName"),
        ("sortOrder", "ascending"),
        ("startIndex", "1"),
        ("count", "1"),
        ("cursor", "abc"),
    ] {
        let twice = [(name, value); 2];
        let errors = [scim.query(twice).err(), scim.query_tolerant(twice).err()];
        for error in errors {
            let error = error.ok_or(name)?;
            assert_eq!(error.status().as_u16(), 400, "{name}");
            assert_eq!(error.scim_type(), Some(ScimType::InvalidValue), "{name}");
        }
    }

    for name in ["attributes", "excludedAttributes"] {
        let error = scim.projection([(name, "userName"); 2]).err().ok_or(name)?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue), "{name}");
    }

    let malformed_second = [("filter", "active eq true"), ("filter", "(")];
    let error = scim.query(malformed_second).err().ok_or("two filters")?;
    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));

    let unknown = [
        ("vendor", "1"),
        ("vendor", "2"),
        ("filter", "active eq true"),
    ];
    assert!(scim.query(unknown)?.filter().is_some());
    assert!(scim.projection([("count", "1"), ("count", "2")]).is_ok());
    Ok(())
}

#[test]
fn malformed_filter_stays_visible_in_a_tolerant_query() -> TestResult {
    let scim = Scim::default();
    let users = [User::builder().user_name("ada").build()];
    let pairs = [("filter", "userName eq"), ("count", "1")];

    assert!(scim.query(pairs).is_err());
    let invalid = scim
        .query_tolerant(pairs)?
        .into_strict()
        .err()
        .ok_or("invalid filter")?;
    assert_eq!(invalid.raw(), "userName eq");
    assert_eq!(
        ScimError::from(invalid).scim_type(),
        Some(ScimType::InvalidFilter)
    );

    let query = scim.query_tolerant(pairs)?.discard_invalid_filter();
    assert_eq!(query.filter(), None);
    assert_eq!(query.select(users.clone())?, users);
    Ok(())
}

#[test]
fn bulk_steps_keep_their_own_method_and_bulk_id() -> TestResult {
    let scim = Scim::default();
    let user = |name: &str| json!({"schemas": [CORE_USER_SCHEMA], "userName": name});
    let mut session = scim.bulk(bulk(json!([
        {"method": "PUT", "path": "/Users/bulkId:b", "data": user("ada")},
        {"method": "POST", "path": "/Users", "bulkId": "a", "data": user("ada")},
        {"method": "POST", "path": "/Users", "bulkId": "b", "data": user("grace")}
    ])))?;

    let mut executed = Vec::new();
    while let Some(step) = session.next_step() {
        executed.push(step.index());
        let outcome = match step.index() {
            0 => {
                assert_eq!(step.references(), ["b"]);
                Ok(BulkSuccess::new(202))
            }
            1 => Err(BulkFailure::from(ScimError::not_unique("userName"))),
            _ => {
                assert_eq!(step.create::<User>()?.user_name(), Some("grace"));
                Ok(BulkSuccess::created("/Users/2"))
            }
        };
        step.record(outcome);
    }
    let response = session.finish()?;

    assert_eq!(executed, [1, 2, 0]);
    assert_eq!(
        response.to_json_value()?["Operations"],
        json!([
            {"method": "POST", "bulkId": "a", "status": "409", "response": {
                "schemas": ["urn:ietf:params:scim:api:messages:2.0:Error"],
                "status": "409",
                "scimType": "uniqueness",
                "detail": "The request violates a uniqueness constraint."
            }},
            {"method": "POST", "bulkId": "b", "location": "/Users/2", "status": "201"},
            {"method": "PUT", "status": "202"}
        ])
    );
    Ok(())
}

#[test]
fn bulk_step_reads_data_only_as_its_own_method() -> TestResult {
    let user = json!({"schemas": [CORE_USER_SCHEMA], "userName": "ada"});
    let patch_op: Value = serde_json::from_str(&patch(json!([
        {"op": "replace", "path": "active", "value": false}
    ])))?;
    let mut session = Scim::default().bulk(bulk(json!([
        {"method": "PUT", "path": "/Users/1", "data": user},
        {"method": "POST", "path": "/Users", "bulkId": "a", "data": user},
        {"method": "POST", "path": "/Users", "bulkId": "b", "data": patch_op}
    ])))?;
    let status = |error: Option<ScimError>| error.map(|e| e.status().as_u16());

    let put = session.next_step().ok_or("PUT step")?;
    assert_eq!(status(put.create::<User>().err()), Some(500));
    assert!(put.replace::<User>().is_ok());
    let version = ETag::weak("current")?;
    put.record(Err(BulkFailure::from(ErrorResponse::new(
        ScimStatus::try_from(412)?,
        None,
        "The version does not match.",
    ))
    .location("/Users/1")
    .version(version)));

    let post = session.next_step().ok_or("POST step")?;
    assert_eq!(status(post.replace::<User>().err()), Some(500));
    assert!(post.create::<User>().is_ok());
    post.record(Ok(BulkSuccess::created("/Users/2")));

    let post = session.next_step().ok_or("second POST step")?;
    assert_eq!(status(post.patch().err()), Some(500));
    post.record(Ok(BulkSuccess::created("/Users/3")));

    let response = session.finish()?.to_json_value()?;
    assert_eq!(response["Operations"][0]["status"], "412");
    assert_eq!(response["Operations"][0]["version"], "W/\"current\"");
    Ok(())
}

#[test]
fn bulk_cannot_finish_with_a_missing_or_contradictory_outcome() -> TestResult {
    let body = bulk(json!([
        {"method": "DELETE", "path": "/Users/1"},
        {"method": "DELETE", "path": "/Users/2"}
    ]));
    let status = |result: Result<_, ScimError>| result.err().map(|e| e.status().as_u16());

    let mut dropped = Scim::default().bulk(&body)?;
    assert!(dropped.next_step().is_some());
    assert!(dropped.next_step().is_none());
    assert_eq!(status(dropped.finish()), Some(500));

    let mut early = Scim::default().bulk(&body)?;
    if let Some(step) = early.next_step() {
        step.record(Ok(BulkSuccess::no_content("/Users/1")));
    }
    assert_eq!(status(early.finish()), Some(500));

    let mut contradictory = Scim::default().bulk(&body)?;
    if let Some(step) = contradictory.next_step() {
        step.record(Ok(BulkSuccess::new(404)));
    }
    assert!(contradictory.next_step().is_none());
    assert_eq!(status(contradictory.finish()), Some(500));
    Ok(())
}

#[test]
fn unvalidated_decode_keeps_structured_dispatch_errors() -> TestResult {
    let user: AnyResource =
        decode_unvalidated(json!({"schemas": [CORE_USER_SCHEMA], "userName": "a"}).to_string())?;
    assert!(matches!(user, AnyResource::User(_)));

    let unknown = decode_unvalidated::<AnyResource>(r#"{"schemas": ["urn:example:unknown"]}"#);
    assert!(matches!(unknown, Err(ScimError::Resource(_))));
    let syntax = decode_unvalidated::<AnyResource>("{");
    assert!(matches!(syntax, Err(ScimError::Json(_))));
    Ok(())
}

#[test]
fn patch_remove_distinguishes_missing_and_empty_paths_in_bulk_and_directly() -> TestResult {
    let scim = Scim::default();
    for (operation, expected) in [
        (json!({"op": "remove"}), ScimType::NoTarget),
        (json!({"op": "remove", "path": ""}), ScimType::InvalidPath),
    ] {
        let data = json!({"schemas": [PATCH], "Operations": [operation]});
        let mut session = scim.bulk(bulk(json!([{
            "method": "PATCH", "path": "/Users/1", "data": data
        }])))?;
        let step = session.next_step().ok_or("expected a PATCH step")?;
        for result in [scim.patch(data.to_string()), step.patch()] {
            let error = result.err().ok_or("expected a remove path error")?;
            assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
            assert_eq!(error.scim_type(), Some(expected));
        }
    }
    Ok(())
}
