#![cfg(feature = "testkit")]

use scimera::v2::{
    BulkOperationResponse, BulkPlanner, BulkRequest, CompatibilityProfile, ConformanceCase,
    ConformanceCaseKind, Filter, MaybeFilter, PatchApplier, PatchPath, PatchRequest, Projection,
    SchemaRegistry, ScimConfig, ScimError, ScimType, TolerantListQuery, ValidationMode,
};
use serde::Deserialize;
use serde_json::Value;

const CASES: &[&str] = &[
    include_str!("../fixtures/conformance/projection_strict_rejects_both.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_rfc_comparison.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_rfc_presence.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_rfc_not.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_rfc_and.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_rfc_or.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_rfc_value_path.json"),
    include_str!("../fixtures/conformance/filter_parse_valid_case_insensitive_operators.json"),
    include_str!("../fixtures/conformance/filter_parse_invalid_empty_segment.json"),
    include_str!("../fixtures/conformance/filter_parse_invalid_plus_number.json"),
    include_str!("../fixtures/conformance/filter_parse_invalid_decimal_without_integer.json"),
    include_str!("../fixtures/conformance/filter_parse_invalid_post_bracket_suffix.json"),
    include_str!("../fixtures/conformance/filter_parse_invalid_raw_control_string.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_missing_operator_whitespace.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_not_parenthesis_spacing.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_digit_attr_name.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_dollar_attr_name.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_leading_zero_number.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_number_overflow.json"),
    include_str!("../fixtures/conformance/filter_parse_pending_nested_value_path.json"),
    include_str!("../fixtures/conformance/filter_groups_value_case_insensitive.json"),
    include_str!("../fixtures/conformance/bulk_malformed_response_status.json"),
    include_str!("../fixtures/conformance/vendor_entra_string_primary.json"),
    include_str!("../fixtures/conformance/vendor_custom_null_arrays.json"),
    include_str!("../fixtures/conformance/okta_group_membership_patch.json"),
    include_str!("../fixtures/conformance/patch_rollback_after_failure.json"),
    include_str!("../fixtures/conformance/patch_path_parse_filtered_sub_attr.json"),
    include_str!("../fixtures/conformance/patch_path_parse_filtered_base.json"),
    include_str!("../fixtures/conformance/patch_path_parse_extension_base.json"),
    include_str!("../fixtures/conformance/patch_path_parse_attr_path.json"),
    include_str!("../fixtures/conformance/patch_path_parse_invalid_unterminated_bracket.json"),
    include_str!("../fixtures/conformance/patch_path_parse_invalid_multiple_sub_attrs.json"),
    include_str!("../fixtures/conformance/patch_path_parse_invalid_suffix_without_dot.json"),
    include_str!("../fixtures/conformance/patch_path_parse_pending_quoted_bracket.json"),
    include_str!("../fixtures/conformance/tolerant_query_preserves_invalid_filter.json"),
    include_str!("../fixtures/conformance/schema_validate_strict_user_valid.json"),
    include_str!("../fixtures/conformance/schema_validate_strict_user_missing_required.json"),
    include_str!("../fixtures/conformance/rfc9944_device_minimal_pending.json"),
    include_str!("../fixtures/conformance/rfc9944_endpoint_app_minimal_pending.json"),
    include_str!("../fixtures/conformance/rfc9944_certificate_info_singular_pending.json"),
    include_str!(
        "../fixtures/conformance/rfc9944_certificate_info_empty_local_policy_pending.json"
    ),
    include_str!("../fixtures/conformance/rfc9944_zigbee_eui64_pending.json"),
];

#[test]
fn runs_conformance_corpus() -> Result<(), Box<dyn std::error::Error>> {
    let mut pending = 0;
    for raw_case in CASES {
        let case: ConformanceCase = serde_json::from_str(raw_case)?;
        if case.pending {
            pending += 1;
            continue;
        }
        run_case(&case).map_err(|error| {
            std::io::Error::other(format!("conformance case {:?} failed: {error}", case.name))
        })?;
    }
    eprintln!("conformance corpus skipped {pending} pending cases");
    Ok(())
}

fn run_case(case: &ConformanceCase) -> Result<(), Box<dyn std::error::Error>> {
    match case.kind {
        ConformanceCaseKind::ProjectionStrict => run_projection_strict(&case.input, &case.expect),
        ConformanceCaseKind::FilterParse => run_filter_parse(&case.input, &case.expect),
        ConformanceCaseKind::FilterEvaluate => run_filter_evaluate(&case.input, &case.expect),
        ConformanceCaseKind::BulkResponse => run_bulk_response(&case.input, &case.expect),
        ConformanceCaseKind::VendorNormalize => run_vendor_normalize(&case.input, &case.expect),
        ConformanceCaseKind::PatchApply => run_patch_apply(&case.input, &case.expect),
        ConformanceCaseKind::PatchPathParse => run_patch_path_parse(&case.input, &case.expect),
        ConformanceCaseKind::SchemaValidate => run_schema_validate(&case.input, &case.expect),
        ConformanceCaseKind::TolerantQuery => run_tolerant_query(&case.input, &case.expect),
        ConformanceCaseKind::BulkPlan => Err(unsupported_case_kind(case.kind)),
    }
}

fn run_schema_validate(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        resource: Value,
        registry: String,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let registry = match input.registry.as_str() {
        "scim-v2" => SchemaRegistry::scim_v2(),
        value => {
            return Err(
                std::io::Error::other(format!("unsupported registry fixture {value:?}")).into(),
            );
        }
    };
    let result = registry
        .validator()
        .mode(ValidationMode::Strict)
        .validate_resource(&input.resource);
    if expected_scim_type(expect)?.is_some() {
        return assert_scim_result(result, expect);
    }

    assert!(
        expect_bool(expect, "valid")?,
        "valid schema case must be true"
    );
    result?;
    Ok(())
}

fn run_filter_parse(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        filter: String,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let result = Filter::parse(&input.filter);
    if expected_scim_type(expect)?.is_some() {
        return assert_scim_result(result.map(|_| ()), expect);
    }

    assert!(
        expect_bool(expect, "valid")?,
        "valid filter case must be true"
    );
    let filter = result?;
    if let Some(display) = optional_str(expect, "display")? {
        assert_eq!(filter.to_string(), display);
    }
    Ok(())
}

fn run_projection_strict(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        attributes: Option<String>,
        #[serde(rename = "excludedAttributes")]
        excluded_attributes: Option<String>,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let result = Projection::from_query_strict(
        input.attributes.as_deref(),
        input.excluded_attributes.as_deref(),
    )
    .map(|_| ());
    assert_scim_result(result, expect)
}

fn run_filter_evaluate(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        filter: String,
        resource: Value,
        registry: Option<String>,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let filter = Filter::parse(&input.filter)?;
    let result = match input.registry.as_deref() {
        Some("scim-v2") => {
            filter.evaluate_json_with_registry(&input.resource, &SchemaRegistry::scim_v2())?
        }
        None => filter.evaluate_json(&input.resource)?,
        Some(value) => {
            return Err(
                std::io::Error::other(format!("unsupported registry fixture {value:?}")).into(),
            );
        }
    };
    assert_eq!(result, expect_bool(expect, "matches")?);
    Ok(())
}

fn run_bulk_response(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        request: Value,
        responses: Vec<BulkOperationResponse>,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let request = BulkRequest::from_json_value_tolerant(input.request)?;
    let plan = BulkPlanner::new(request).resolve_dependencies()?;
    let result = plan.try_build_response(input.responses).map(|_| ());
    assert_scim_result(result, expect)
}

fn run_vendor_normalize(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        profile: String,
        #[serde(rename = "customProfile")]
        custom_profile: Option<String>,
        resource: Value,
    }

    let mut input: Input = serde_json::from_value(input.clone())?;
    let profile = compatibility_profile(&input.profile, input.custom_profile)?;
    ScimConfig::new()
        .profile(profile)
        .normalize_resource(&mut input.resource);
    assert_json_pointer(&input.resource, expect)
}

fn run_patch_apply(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        target: Value,
        patch: Option<PatchRequest>,
        #[serde(rename = "patchFixture")]
        patch_fixture: Option<String>,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let mut target = input.target;
    let original = target.clone();
    let patch = patch_request(input.patch, input.patch_fixture.as_deref())?;
    let result = PatchApplier::schema_free()
        .apply_json(&mut target, patch)
        .map(|_| ());
    if expected_scim_type(expect)?.is_some() {
        assert_scim_result(result, expect)?;
        if expect_bool_default(expect, "targetUnchanged", false)? {
            assert_eq!(target, original);
        }
        return Ok(());
    }
    result?;
    assert_json_pointer(&target, expect)
}

fn run_patch_path_parse(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        path: String,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let result = PatchPath::parse(&input.path);
    if expected_scim_type(expect)?.is_some() {
        return assert_scim_result(result.map(|_| ()), expect);
    }

    assert!(
        expect_bool(expect, "valid")?,
        "valid PATCH path case must be true"
    );
    let path = result?;
    assert_eq!(path.base.to_string(), expect_str(expect, "base")?);
    if let Some(filter_display) = optional_str(expect, "filterDisplay")? {
        let filter = path
            .filter
            .as_ref()
            .ok_or_else(|| std::io::Error::other("expected PATCH path filter"))?;
        assert_eq!(filter.to_string(), filter_display);
    }
    if let Some(sub_attr) = optional_str(expect, "subAttr")? {
        assert_eq!(path.sub_attr.as_deref(), Some(sub_attr));
    }
    assert_eq!(path.to_string(), expect_str(expect, "display")?);
    Ok(())
}

fn run_tolerant_query(input: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Deserialize)]
    struct Input {
        pairs: Vec<[String; 2]>,
    }

    let input: Input = serde_json::from_value(input.clone())?;
    let query = TolerantListQuery::from_pairs(
        input
            .pairs
            .iter()
            .map(|pair| (pair[0].as_str(), pair[1].as_str())),
    )?;
    let invalid = matches!(query.filter.as_ref(), Some(MaybeFilter::Invalid(_)));
    assert_eq!(invalid, expect_bool(expect, "invalidFilter")?);

    if let Some(expected) = expected_scim_type(expect)? {
        let error = query
            .into_strict()
            .err()
            .ok_or_else(|| std::io::Error::other("expected invalid tolerant query"))?
            .into_scim_error();
        assert_eq!(error.scim_type(), Some(expected));
    }
    Ok(())
}

fn assert_scim_result(
    result: Result<(), ScimError>,
    expect: &Value,
) -> Result<(), Box<dyn std::error::Error>> {
    let expected_type = expected_scim_type(expect)?;
    let expected_status = expect
        .get("errorStatus")
        .map(|value| {
            value
                .as_u64()
                .ok_or_else(|| std::io::Error::other("errorStatus must be an unsigned integer"))
        })
        .transpose()?;
    if expected_type.is_none() && expected_status.is_none() {
        result?;
        return Ok(());
    }

    let error = result
        .err()
        .ok_or_else(|| std::io::Error::other("expected SCIM error"))?;
    if let Some(expected) = expected_status {
        assert_eq!(u64::from(error.status().as_u16()), expected);
    }
    assert_eq!(error.scim_type(), expected_type);
    Ok(())
}

fn assert_json_pointer(resource: &Value, expect: &Value) -> Result<(), Box<dyn std::error::Error>> {
    let path = expect_str(expect, "path")?;
    let expected = expect
        .get("value")
        .ok_or_else(|| std::io::Error::other("missing expected value"))?;
    let actual = resource
        .pointer(path)
        .ok_or_else(|| std::io::Error::other(format!("missing JSON pointer {path}")))?;
    assert_eq!(actual, expected);
    Ok(())
}

fn patch_request(
    patch: Option<PatchRequest>,
    patch_fixture: Option<&str>,
) -> Result<PatchRequest, Box<dyn std::error::Error>> {
    match (patch, patch_fixture) {
        (Some(patch), None) => Ok(patch),
        (None, Some("fixtures/vendors/okta_group_patch_members.json")) => Ok(serde_json::from_str(
            include_str!("../fixtures/vendors/okta_group_patch_members.json"),
        )?),
        (None, Some(value)) => {
            Err(std::io::Error::other(format!("unsupported patch fixture {value:?}")).into())
        }
        (None, None) => Err(std::io::Error::other("missing patch").into()),
        (Some(_), Some(_)) => {
            Err(std::io::Error::other("patch and patchFixture are exclusive").into())
        }
    }
}

fn compatibility_profile(
    profile: &str,
    custom_profile: Option<String>,
) -> Result<CompatibilityProfile, Box<dyn std::error::Error>> {
    match profile {
        "StrictRfc" => Ok(CompatibilityProfile::StrictRfc),
        "Okta" => Ok(CompatibilityProfile::Okta),
        "MicrosoftEntra" => Ok(CompatibilityProfile::MicrosoftEntra),
        "GoogleWorkspace" => Ok(CompatibilityProfile::GoogleWorkspace),
        "OneLogin" => Ok(CompatibilityProfile::OneLogin),
        "Custom" => Ok(CompatibilityProfile::Custom(
            custom_profile.unwrap_or_else(|| "custom".to_owned()),
        )),
        value => Err(std::io::Error::other(format!("unsupported profile {value:?}")).into()),
    }
}

fn expected_scim_type(expect: &Value) -> Result<Option<ScimType>, Box<dyn std::error::Error>> {
    let value = match (expect.get("scimType"), expect.get("errorScimType")) {
        (Some(value), None) | (None, Some(value)) => value,
        (None, None) => return Ok(None),
        (Some(_), Some(_)) => {
            return Err(
                std::io::Error::other("scimType and errorScimType are mutually exclusive").into(),
            );
        }
    };
    let value = value
        .as_str()
        .ok_or_else(|| std::io::Error::other("scimType must be a string"))?;
    ScimType::parse(value)
        .map(Some)
        .ok_or_else(|| std::io::Error::other(format!("unknown scimType {value:?}")).into())
}

fn expect_bool(expect: &Value, key: &str) -> Result<bool, Box<dyn std::error::Error>> {
    expect.get(key).and_then(Value::as_bool).ok_or_else(|| {
        std::io::Error::other(format!("missing boolean expect field {key:?}")).into()
    })
}

fn expect_bool_default(
    expect: &Value,
    key: &str,
    default: bool,
) -> Result<bool, Box<dyn std::error::Error>> {
    match expect.get(key) {
        Some(value) => value.as_bool().ok_or_else(|| {
            std::io::Error::other(format!("expect field {key:?} must be boolean")).into()
        }),
        None => Ok(default),
    }
}

fn expect_str<'a>(expect: &'a Value, key: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    expect
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| std::io::Error::other(format!("missing string expect field {key:?}")).into())
}

fn optional_str<'a>(
    expect: &'a Value,
    key: &str,
) -> Result<Option<&'a str>, Box<dyn std::error::Error>> {
    expect
        .get(key)
        .map(|value| {
            value.as_str().ok_or_else(|| {
                std::io::Error::other(format!("expect field {key:?} must be string")).into()
            })
        })
        .transpose()
}

fn unsupported_case_kind(kind: ConformanceCaseKind) -> Box<dyn std::error::Error> {
    std::io::Error::other(format!("unsupported corpus case kind {kind:?}")).into()
}
