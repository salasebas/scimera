use scimera::v2::{BulkSuccess, Scim, BULK_REQUEST_SCHEMA, PATCH_OP_SCHEMA};
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn bulk_delays_the_group_until_the_user_name_is_free() -> TestResult {
    for (user, expected) in [
        (json!({"userName":"ada"}), [1, 2, 0]),
        (json!({"userName":"ada","group":"bulkId:g"}), [1, 0, 2]),
    ] {
        let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"POST","path":"/Groups","bulkId":"g","data":{"members":[{"value":"bulkId:u"}]}},
        {"method":"DELETE","path":"/Users/old"},
        {"method":"POST","path":"/Users","bulkId":"u","data":user}
    ]}).to_string())?;
        let mut order = Vec::new();
        while let Some(step) = bulk.next_step() {
            order.push(step.index());
            step.record(Ok(BulkSuccess::new(200)));
        }
        assert_eq!(order, expected);
    }
    Ok(())
}

#[test]
fn bulk_substitutes_only_complete_references_in_their_own_context() -> TestResult {
    let body = json!({"schemas":[BULK_REQUEST_SCHEMA],"Operations":[
        {"method":"POST","path":"/Users","bulkId":"user","data":{}},
        {"method":"POST","path":"/Users","bulkId":"user:1","data":{}},
        {"method":"PATCH","path":"/Groups/bulkId:user:1","data":{
            "schemas":[PATCH_OP_SCHEMA],
            "Operations":[
                {"op":"remove","path":r#"members[value eq "bulkId:user\u003a1" or display eq "about bulkId:foo syntax"]"#},
                {"op":"add","path":"members","value":[{
                    "value":"bulkId:user:1",
                    "$ref":"https://example.com/%FF/Users/bulkId:user:1?next=/bulkId:foo#bulkId:foo",
                    "display":"about bulkId:foo syntax",
                    "path":r#"ignore "bulkId:user""#
                }]}
            ]
        }}
    ]});
    let mut bulk = Scim::default().bulk(body.to_string())?;
    for index in 0..2 {
        let step = bulk.next_step().ok_or("missing create")?;
        assert_eq!(step.index(), index);
        step.record(Ok(BulkSuccess::new(201)));
    }
    let mut step = bulk.next_step().ok_or("missing patch")?;
    assert_eq!(step.references(), ["user:1"]);
    step.resolve_references(|id| (id == "user:1").then_some("a/\"b"))?;
    assert_eq!(step.operation().path, "/Groups/a%2F%22b");
    let data = step.operation().data.as_ref().ok_or("missing data")?;
    assert_eq!(
        data["Operations"][0]["path"],
        r#"members[value eq "a/\"b" or display eq "about bulkId:foo syntax"]"#
    );
    assert_eq!(
        data["Operations"][1]["value"][0],
        json!({
            "value":"a/\"b",
            "$ref":"https://example.com/%FF/Users/a%2F%22b?next=/bulkId:foo#bulkId:foo",
            "display":"about bulkId:foo syntax",
            "path":r#"ignore "bulkId:user""#
        })
    );
    step.patch()?;
    Ok(())
}

#[test]
fn bulk_resolves_the_rfc_7644_reciprocal_groups() -> TestResult {
    use scimera::v2::{Group, CORE_GROUP_SCHEMA};
    let group = |id, name, member| {
        json!({
            "method":"POST","path":"/Groups","bulkId":id,"data":{
                "schemas":[CORE_GROUP_SCHEMA],"displayName":name,
                "members":[{"type":"Group","value":format!("bulkId:{member}")}]
            }
        })
    };
    let mut bulk = Scim::default().bulk(
        json!({"schemas":[BULK_REQUEST_SCHEMA],"Operations":[
            group("qwerty","Group A","ytrewq"), group("ytrewq","Group B","qwerty")
        ]})
        .to_string(),
    )?;
    let mut reserved = std::collections::HashMap::new();
    let mut groups = std::collections::HashMap::new();
    while let Some(mut step) = bulk.next_step() {
        if step.index() == 0 {
            assert_eq!(step.deferred_references(), ["ytrewq"]);
            for (index, operation) in step.cycle() {
                reserved.insert(
                    operation.bulk_id.clone().ok_or("missing id")?,
                    format!("group-{index}"),
                );
            }
        } else {
            assert!(step.deferred_references().is_empty());
        }
        step.resolve_references(|id| reserved.get(id).map(String::as_str))?;
        let id = &reserved[step.operation().bulk_id.as_ref().ok_or("missing id")?];
        groups.insert(id.clone(), step.create::<Group>()?);
        step.record(Ok(BulkSuccess::created(format!("/Groups/{id}"))));
    }
    assert_eq!(
        groups["group-0"].members[0].value.as_deref(),
        Some("group-1")
    );
    assert_eq!(
        groups["group-1"].members[0].value.as_deref(),
        Some("group-0")
    );
    assert_eq!(bulk.finish()?.operations.len(), 2);
    Ok(())
}

#[test]
fn bulk_cycle_conflicts_exclude_consumers_and_respect_the_failure_limit() -> TestResult {
    use scimera::v2::{error::BulkError, ScimError};
    for limit in [1, 5] {
        let mut bulk = Scim::default().bulk_tolerant(
            json!({"failOnErrors":limit,"Operations":[
                {"method":"DELETE","path":"/Users/bulkId:b"},
                {"method":"POST","path":"/Users","bulkId":"b","data":{"ref":"bulkId:c"}},
                {"method":"POST","path":"/Users","bulkId":"c","data":{"ref":"bulkId:b"}},
                {"method":"DELETE","path":"/Users/independent"}
            ]})
            .to_string(),
        )?;
        while let Some(mut step) = bulk.next_step() {
            if step.index() == 3 {
                step.record(Ok(BulkSuccess::no_content("/Users/independent")));
                continue;
            }
            let error = step
                .resolve_references(|_| None)
                .err()
                .ok_or("expected conflict")?;
            if step.index() == 1 {
                assert!(
                    matches!(&error, ScimError::Bulk(BulkError::DependencyCycle { indices }) if indices == &[1,2])
                );
            }
            step.record(Err(error.into()));
        }
        let response = bulk.finish()?;
        let statuses: Vec<_> = response
            .operations
            .iter()
            .map(|op| op.status.as_str())
            .collect();
        if limit == 1 {
            assert_eq!(statuses, ["409"]);
        } else {
            assert_eq!(statuses, ["409", "409", "409", "204"]);
        }
        let error = response.operations[0]
            .response
            .as_ref()
            .ok_or("missing error")?;
        assert_eq!(error["status"], "409");
        assert!(error.get("scimType").is_none());
    }
    Ok(())
}

#[test]
fn bulk_preserves_same_target_order_and_waits_for_external_dependencies() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"PATCH","path":"/Groups/1","data":{"Operations":[{"op":"add","path":"members","value":[{"value":"bulkId:u"}]}]}},
        {"method":"DELETE","path":"/Groups/1"},
        {"method":"POST","path":"/Users","bulkId":"u","data":{"manager":"bulkId:u","other":"bulkId:v"}},
        {"method":"POST","path":"/Users","bulkId":"v","data":{}}
    ]}).to_string())?;
    let mut order = Vec::new();
    while let Some(mut step) = bulk.next_step() {
        order.push(step.index());
        if step.index() == 2 {
            assert_eq!(step.deferred_references(), ["u"]);
            let before = step.operation().clone();
            assert!(step
                .resolve_references(|id| (id == "v").then_some("42"))
                .is_err());
            assert_eq!(step.operation(), &before);
        }
        step.resolve_references(|id| Some(if id == "v" { "42" } else { "43" }))?;
        step.record(Ok(BulkSuccess::new(200)));
    }
    assert_eq!(order, [3, 2, 0, 1]);
    Ok(())
}

#[test]
fn bulk_decodes_uri_segments_once_and_keeps_failed_resolution_atomic() -> TestResult {
    let body = json!({"Operations":[
        {"method":"POST","path":"/Users","bulkId":"a/b","data":{}},
        {"method":"POST","path":"/Users","bulkId":"b","data":{}},
        {"method":"PUT","path":"/Users/bulkId:a%2Fb","data":{
            "$ref":"/Users/bulkId:a%2Fb","manager":{"value":"bulkId:b"}
        }}
    ]});
    let mut bulk = Scim::default().bulk_tolerant(body.to_string())?;
    for _ in 0..2 {
        bulk.next_step()
            .ok_or("missing POST")?
            .record(Ok(BulkSuccess::new(201)));
    }
    let mut step = bulk.next_step().ok_or("missing PUT")?;
    let before = step.operation().clone();
    assert!(step
        .resolve_references(|id| (id == "a/b").then_some("a%2Fb"))
        .is_err());
    assert_eq!(step.operation(), &before);
    step.resolve_references(|id| Some(if id == "a/b" { "a%2Fb" } else { "2" }))?;
    assert_eq!(step.operation().path, "/Users/a%252Fb");
    assert_eq!(
        step.operation().data,
        Some(json!({"$ref":"/Users/a%252Fb","manager":{"value":"2"}}))
    );
    Ok(())
}

#[test]
fn bulk_distinguishes_prefix_text_from_declared_ids_with_spaces() -> TestResult {
    let body = json!({"Operations":[
        {"method":"POST","path":"/Users","bulkId":"new user","data":{}},
        {"method":"PATCH","path":"/Groups/1","data":{"Operations":[
            {"op":"remove","path":r#"members[display eq "bulkId: pending"]"#},
            {"op":"add","path":"members","value":[
                {"value":"bulkId:new user","display":"bulkId: pending migration"},
                {"value":"123","display":"bulkId:"}
            ]}
        ]}}
    ]});
    let mut bulk = Scim::default().bulk_tolerant(body.to_string())?;
    bulk.next_step()
        .ok_or("missing POST")?
        .record(Ok(BulkSuccess::new(201)));
    let mut step = bulk.next_step().ok_or("missing PATCH")?;
    assert_eq!(step.references(), ["new user"]);
    step.resolve_references(|id| (id == "new user").then_some("456"))?;
    let mut expected = body["Operations"][1]["data"].clone();
    expected["Operations"][1]["value"][0]["value"] = json!("456");
    assert_eq!(step.operation().data.as_ref(), Some(&expected));
    Ok(())
}
