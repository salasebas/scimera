use scimera::v2::{BulkSuccess, ResourceType, SchemaRegistry, Scim, ScimType, BULK_REQUEST_SCHEMA};
use serde_json::json;

const BASE_URL: &str = "https://example.com/v2";
const LOCATION: &str = "https://example.com/v2/Users/1";

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn uses_registered_endpoints_for_every_bulk_method() -> TestResult {
    let body = json!({"schemas":[BULK_REQUEST_SCHEMA], "Operations":[
        {"method":"POST","path":"/Devices","bulkId":"d","data":{}},
        {"method":"PUT","path":"/Devices/1","data":{}},
        {"method":"PATCH","path":"/Devices/1","data":{"Operations":[]}},
        {"method":"DELETE","path":"/Devices/1"}
    ]})
    .to_string();
    for endpoint in ["/Devices", "Devices"] {
        let mut registry = SchemaRegistry::scim_v2();
        registry.register_resource_type(ResourceType {
            endpoint: endpoint.into(),
            ..ResourceType::user()
        })?;
        let scim = Scim::new(registry);
        assert!(scim.bulk(&body, BASE_URL)?.rejections().is_empty());
        assert!(scim.bulk_tolerant(&body, BASE_URL)?.rejections().is_empty());
        for path in ["/Users/1", "/devices/1"] {
            let bulk = scim.bulk_tolerant(
                json!({"Operations":[{"method":"DELETE","path":path}]}).to_string(),
                BASE_URL,
            )?;
            assert_eq!(bulk.rejections().len(), 1, "{path}");
        }
    }
    Ok(())
}

#[test]
fn rejects_reserved_and_unregistered_targets() -> TestResult {
    for path in [
        "/Schemas",
        "/ResourceTypes",
        "/ServiceProviderConfig",
        "/Bulk",
        "/Me",
        "/.search",
        "/Users/.search",
        "/Devices",
    ] {
        for operation in [
            json!({"method":"POST","path":path,"bulkId":"a","data":{}}),
            json!({"method":"DELETE","path":format!("{path}/1")}),
        ] {
            let bulk = Scim::default()
                .bulk_tolerant(json!({"Operations":[operation]}).to_string(), BASE_URL)?;
            let error = bulk.rejections().first().ok_or("accepted invalid target")?;
            assert_eq!(error.scim_type(), Some(ScimType::InvalidPath), "{path}");
        }
    }
    Ok(())
}

#[test]
fn runs_the_earliest_ready_operation() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"POST","path":"/Groups","bulkId":"g","data":{"members":[{"value":"bulkId:u"}]}},
        {"method":"DELETE","path":"/Users/old"},
        {"method":"POST","path":"/Users","bulkId":"u","data":{"userName":"ada"}},
        {"method":"DELETE","path":"/Users/other"}
    ]}).to_string(), BASE_URL)?;
    let mut order = Vec::new();
    while let Some(step) = bulk.next_step() {
        order.push(step.index());
        step.record(Ok(BulkSuccess::ok(LOCATION)));
    }
    assert_eq!(order, [1, 2, 0, 3]);
    Ok(())
}

#[test]
fn matches_complete_ids_and_ignores_prose() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(
        json!({"Operations":[
            {"method":"POST","path":"/Users","bulkId":"user","data":{}},
            {"method":"POST","path":"/Users","bulkId":"user:1","data":{}},
            {"method":"POST","path":"/Groups","bulkId":"g","data":{
                "displayName":"about bulkId:foo syntax","members":[{"value":"bulkId:user:1"}]}}
        ]})
        .to_string(),
        BASE_URL,
    )?;
    for index in 0..3 {
        let step = bulk.next_step().ok_or("missing step")?;
        assert_eq!(step.index(), index);
        if index == 2 {
            assert_eq!(step.references(), ["user:1"]);
        }
        step.record(Ok(BulkSuccess::ok(LOCATION)));
    }
    Ok(())
}

#[test]
fn keeps_writes_on_the_same_target_in_order() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"PATCH","path":"/Groups/g","data":{"Operations":[{"op":"add","path":"members","value":[{"value":"bulkId:u"}]}]}},
        {"method":"DELETE","path":"/Groups/%67"},
        {"method":"POST","path":"/Users","bulkId":"u","data":{}}
    ]}).to_string(), BASE_URL)?;
    let mut order = Vec::new();
    while let Some(step) = bulk.next_step() {
        order.push(step.index());
        step.record(Ok(BulkSuccess::ok(LOCATION)));
    }
    assert_eq!(order, [2, 0, 1]);
    Ok(())
}

#[test]
fn resolves_rfc_7644_circular_groups_with_reserved_ids() -> TestResult {
    use scimera::v2::{Group, CORE_GROUP_SCHEMA};
    let mut bulk = Scim::default().bulk(json!({"schemas":[BULK_REQUEST_SCHEMA],"Operations":[
        {"method":"POST","path":"/Groups","bulkId":"qwerty","data":{
            "schemas":[CORE_GROUP_SCHEMA],"displayName":"Group A","members":[{"value":"bulkId:ytrewq"}]}},
        {"method":"POST","path":"/Groups","bulkId":"ytrewq","data":{
            "schemas":[CORE_GROUP_SCHEMA],"displayName":"Group B","members":[{"value":"bulkId:qwerty"}]}}
    ]}).to_string(), BASE_URL)?;
    for (index, (id, member)) in [("a", "b"), ("b", "a")].into_iter().enumerate() {
        let mut step = bulk.next_step().ok_or("missing Group")?;
        assert_eq!(step.index(), index);
        if index == 0 {
            assert_eq!(step.deferred_references(), ["ytrewq"]);
        } else {
            assert!(step.deferred_references().is_empty());
        }
        step.resolve_references(|key| match key {
            "qwerty" => Some("a".into()),
            "ytrewq" => Some("b".into()),
            _ => None,
        })?;
        let group: Group = step.create()?;
        assert_eq!(serde_json::to_value(group)?["members"][0]["value"], member);
        step.record(Ok(BulkSuccess::created(format!("/Groups/{id}"))));
    }
    assert_eq!(bulk.finish()?.operations.len(), 2);
    Ok(())
}

#[test]
fn failed_cycle_reports_only_participants_and_respects_fail_on_errors() -> TestResult {
    use scimera::v2::{error::BulkError, ScimError, ScimStatus};
    for limit in [None, Some(1)] {
        let mut bulk = Scim::default().bulk_tolerant(
            json!({"failOnErrors":limit,"Operations":[
                {"method":"POST","bulkId":"a","path":"/Groups","data":{"ref":"bulkId:b"}},
                {"method":"POST","bulkId":"b","path":"/Groups","data":{"ref":"bulkId:c"}},
                {"method":"POST","bulkId":"c","path":"/Groups","data":{"ref":"bulkId:b"}},
                {"method":"DELETE","path":"/Users/1"}
            ]})
            .to_string(),
            BASE_URL,
        )?;
        let mut order = Vec::new();
        while let Some(mut step) = bulk.next_step() {
            order.push(step.index());
            if step.index() == 3 {
                step.record(Ok(BulkSuccess::no_content("/Users/1")));
                continue;
            }
            let error = step
                .resolve_references(|_| None)
                .err()
                .ok_or("missing conflict")?;
            if step.index() == 1 {
                assert!(
                    matches!(&error, ScimError::Bulk(BulkError::DependencyCycle { indices }) if indices == &[1,2])
                );
            }
            assert_eq!(error.status(), ScimStatus::CONFLICT);
            assert_eq!(error.scim_type(), None);
            step.record(Err(error.into()));
        }
        let response = bulk.finish()?;
        assert_eq!(response.operations[0].status, "409");
        assert_eq!(
            response.operations[0]
                .response
                .as_ref()
                .ok_or("error body")?["status"],
            "409"
        );
        if limit.is_some() {
            assert_eq!(order, [1]);
        } else {
            assert_eq!(order, [1, 0, 2, 3]);
            assert_eq!(response.operations[3].status, "204");
        }
    }
    Ok(())
}

#[test]
fn substitutes_once_in_paths_filters_uris_and_plain_values() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"POST","path":"/Groups","bulkId":"user","data":{}},
        {"method":"POST","path":"/Groups","bulkId":"user:1","data":{}},
        {"method":"PATCH","path":"/Groups/bulkId:user%3A1","data":{
            "schemas":[scimera::v2::PATCH_OP_SCHEMA],
            "Operations":[
                {"op":"replace","path":r#"members[value eq "bulkId:user\u003a1" or display eq "about bulkId:user"]"#,
                    "value":[{"value":"bulkId:user:1","$ref":"https://host/Users/bulkId:user:1?x=bulkId:user#f","display":"about bulkId:user"}]},
                {"op":"replace","path":"members","value":[{"$ref":"/Users/bulkId:user:1"},{"$ref":"bulkId:user:1"}]},
                {"op":"replace","path":"displayName","value":"/Users/bulkId:user"}
            ]}}
    ]}).to_string(), BASE_URL)?;
    for _ in 0..2 {
        bulk.next_step()
            .ok_or("missing POST")?
            .record(Ok(BulkSuccess::ok(LOCATION)));
    }
    let mut step = bulk.next_step().ok_or("missing PATCH")?;
    assert_eq!(step.references(), ["user:1"]);
    let original = step.operation().clone();
    assert!(step.resolve_references(|_| Some("..".into())).is_err());
    assert_eq!(step.operation(), &original);
    let mut lookups = 0;
    step.resolve_references(|id| {
        lookups += 1;
        assert_eq!(id, "user:1");
        Some("x/\"%é".into())
    })?;
    step.resolve_references(|_| None)?;
    assert_eq!(lookups, 1);
    assert_eq!(step.operation().path, "/Groups/x%2F%22%25%C3%A9");
    let ops = &step.operation().data.as_ref().ok_or("missing data")?["Operations"];
    assert_eq!(
        ops[0]["path"],
        r#"members[value eq "x/\"%é" or display eq "about bulkId:user"]"#
    );
    assert_eq!(
        ops[0]["value"][0],
        json!({"value":"x/\"%é","$ref":"https://host/Users/x%2F%22%25%C3%A9?x=bulkId:user#f","display":"about bulkId:user"})
    );
    assert_eq!(ops[1]["value"][0]["$ref"], "/Users/x%2F%22%25%C3%A9");
    assert_eq!(ops[1]["value"][1]["$ref"], "x%2F%22%25%C3%A9");
    assert_eq!(ops[2]["value"], "/Users/bulkId:user");
    step.patch()?;
    Ok(())
}

#[test]
fn defers_only_internal_edges_and_retries_without_partial_substitution() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(
        json!({"Operations":[
            {"method":"POST","path":"/Groups","bulkId":"g","data":{
                "members":[{"value":"bulkId:u"},{"value":"bulkId:g"}]}},
            {"method":"POST","path":"/Users","bulkId":"u","data":{}}
        ]})
        .to_string(),
        BASE_URL,
    )?;
    let first = bulk.next_step().ok_or("missing prerequisite")?;
    assert_eq!(first.index(), 1);
    first.record(Ok(BulkSuccess::ok(LOCATION)));
    let mut group = bulk.next_step().ok_or("missing group")?;
    assert_eq!(group.deferred_references(), ["g"]);
    let original = group.operation().clone();
    assert!(group
        .resolve_references(|id| (id == "u").then(|| "1".into()))
        .is_err());
    assert_eq!(&original, group.operation());
    group.resolve_references(|id| Some(format!("permanent-{id}")))?;
    assert_eq!(
        group.operation().data,
        Some(json!({"members":[{"value":"permanent-u"},{"value":"permanent-g"}]}))
    );
    Ok(())
}

#[test]
fn only_posts_supply_permanent_ids() -> TestResult {
    let body = json!({"Operations":[
        {"method":"DELETE","path":"/Users/old","bulkId":"u"},
        {"method":"DELETE","path":"/Users/bulkId:u"}
    ]});
    assert!(matches!(
        Scim::default()
            .bulk_tolerant(body.to_string(), BASE_URL)?
            .rejections(),
        [scimera::v2::ScimError::Bulk(
            scimera::v2::error::BulkError::UnknownBulkId { .. }
        )]
    ));
    Ok(())
}

#[test]
fn releases_each_cycle_member_without_waiting_for_its_peers() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"POST","path":"/Groups","bulkId":"a","data":{"displayName":"X","members":[{"value":"bulkId:b"}]}},
        {"method":"PATCH","path":"/Groups/bulkId:a","data":{"Operations":[{"op":"replace","path":"displayName","value":"Y"}]}},
        {"method":"POST","path":"/Groups","bulkId":"c","data":{"displayName":"X"}},
        {"method":"POST","path":"/Groups","bulkId":"b","data":{"members":[{"value":"bulkId:a"}]}}
    ]}).to_string(), BASE_URL)?;
    let mut order = Vec::new();
    while let Some(mut step) = bulk.next_step() {
        order.push(step.index());
        step.resolve_references(|id| Some(format!("permanent-{id}")))?;
        step.record(Ok(BulkSuccess::ok(LOCATION)));
    }
    assert_eq!(order, [0, 1, 2, 3]);
    Ok(())
}

#[test]
fn reports_the_request_index_for_invalid_id_segments() -> TestResult {
    use scimera::v2::{error::BulkError, ScimError};
    for id in ["a b", "50%", "%FF", "%2e%2e", "%2Esearch"] {
        let body = json!({"Operations":[
            {"method":"DELETE","path":"/Users/1"},
            {"method":"DELETE","path":format!("/Users/{id}")}
        ]});
        let bulk = Scim::default().bulk_tolerant(body.to_string(), BASE_URL)?;
        let error = bulk.rejections().first().ok_or("invalid id accepted")?;
        assert!(
            matches!(error, ScimError::Bulk(BulkError::PathRule {context,..}) if context.index == 1)
        );
    }
    Ok(())
}

#[test]
fn delete_waits_for_earlier_consumers_of_its_temporary_id() -> TestResult {
    let mut bulk = Scim::default().bulk_tolerant(json!({"Operations":[
        {"method":"POST","path":"/Groups","bulkId":"g","data":{"members":[{"value":"bulkId:u"},{"value":"bulkId:y"}]}},
        {"method":"POST","path":"/Users","bulkId":"u","data":{}},
        {"method":"DELETE","path":"/Users/bulkId:%75"},
        {"method":"POST","path":"/Users","bulkId":"y","data":{}}
    ]}).to_string(), BASE_URL)?;
    let mut order = Vec::new();
    while let Some(mut step) = bulk.next_step() {
        order.push(step.index());
        step.resolve_references(|id| Some(format!("permanent-{id}")))?;
        step.record(Ok(BulkSuccess::ok(LOCATION)));
    }
    assert_eq!(order, [1, 3, 0, 2]);
    Ok(())
}
