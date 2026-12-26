use scimera::v2::{
    decode_unvalidated, ListResponse, PageCursors, Scim, ScimLimits, User, LIST_RESPONSE_SCHEMA,
};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn complete_lists_need_no_pagination_fields() -> TestResult {
    for resources in [
        json!([{"id":"1","userName":"bjensen"},{"id":"2","userName":"jsmith"}]),
        json!([{"id":"1","displayName":"Group A"},{"id":"2","displayName":"Group B"}]),
    ] {
        let body = json!({"schemas":[LIST_RESPONSE_SCHEMA],"totalResults":2,"Resources":resources});
        let list = decode_unvalidated::<ListResponse<Value>>(body.to_string())?;
        list.validate()?;
        assert_eq!(list.items_per_page, 2);
        assert_eq!(list.start_index, None);
    }
    let body = json!({"schemas":[LIST_RESPONSE_SCHEMA],"totalResults":0});
    let empty = decode_unvalidated::<ListResponse<User>>(body.to_string())?;
    empty.validate()?;
    assert!(empty.resources.is_empty());
    assert_eq!(empty.items_per_page, 0);
    Ok(())
}

#[test]
fn defaults_do_not_hide_malformed_lists() {
    for body in [
        json!({"totalResults":0,"itemsPerPage":0,"Resources":[]}),
        json!({"schemas":[LIST_RESPONSE_SCHEMA],"totalResults":1,"itemsPerPage":0}),
        json!({"schemas":[LIST_RESPONSE_SCHEMA],"totalResults":0,"Resources":null}),
        json!({"schemas":[LIST_RESPONSE_SCHEMA],"totalResults":0,"itemsPerPage":null,"Resources":[]}),
    ] {
        assert!(
            decode_unvalidated::<ListResponse<Value>>(body.to_string()).is_err(),
            "{body}"
        );
    }
}

#[test]
fn validation_respects_pages_over_the_default_limit() -> TestResult {
    let scim = Scim::default().with_limits(ScimLimits {
        max_search_results: 500,
        ..ScimLimits::default()
    });
    let query = scim.search(r#"{"count":500}"#)?;
    assert_eq!(query.index_page(10).count(), 500);
    let users = vec![User::builder().user_name("ada").build(); 201];
    query.index_response(&users, 500)?.validate()?;
    Ok(())
}

#[test]
fn nonempty_index_pages_must_fit_in_the_total() -> TestResult {
    let scim = Scim::default();
    let user = User::builder().user_name("ada").build();
    for (start, total, len) in [(5, 1, 1), (usize::MAX, usize::MAX, 2)] {
        let query = scim.query([("startIndex", start.to_string())])?;
        let users = vec![user.clone(); len];
        assert!(query.index_response(&users, total).is_err());
        let mut list = scim
            .query([("startIndex", "1")])?
            .index_response(&users, total)?;
        list.start_index = Some(start);
        assert!(list.validate().is_err());
    }
    Ok(())
}

#[test]
fn cursor_pages_round_trip_without_a_total() -> TestResult {
    let scim = Scim::default();
    let users = [User::builder().user_name("ada").build()];
    for (cursor, next, previous) in [
        ("", Some("second"), None),
        ("second", Some("last"), Some("first")),
        ("last", None, None),
    ] {
        let page = scim.query([("cursor", cursor)])?.cursor_response(
            &users,
            PageCursors {
                next: next.map(str::to_owned),
                previous: previous.map(str::to_owned),
                total_results: None,
            },
        )?;
        let wire = page.to_json_value()?;
        assert!(wire.get("totalResults").is_none());
        assert!(wire.get("startIndex").is_none());
        assert_eq!(wire.get("nextCursor"), next.map(|s| json!(s)).as_ref());
        assert_eq!(
            wire.get("previousCursor"),
            previous.map(|s| json!(s)).as_ref()
        );
        serde_json::from_value::<ListResponse<Value>>(wire)?.validate()?;
    }
    Ok(())
}

#[test]
fn an_empty_request_cursor_cannot_continue_a_response() -> TestResult {
    let query = Scim::default().query([("cursor", "")])?;
    let cursors = PageCursors {
        next: Some(String::new()),
        ..PageCursors::default()
    };
    assert!(query.cursor_response::<User>(&[], cursors).is_err());
    let mut page = query.cursor_response::<User>(&[], PageCursors::default())?;
    page.next_cursor = Some(String::new());
    assert!(page.validate().is_err());
    Ok(())
}
