use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use scimera::v2::{PatchPath, ScimType};

fn base_attr() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("userName"),
        Just("displayName"),
        Just("active"),
        Just("emails"),
        Just("addresses"),
        Just("phoneNumbers"),
    ]
}

fn parent_attr() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("name"), Just("emails"), Just("addresses")]
}

fn sub_attr() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("givenName"),
        Just("familyName"),
        Just("value"),
        Just("type"),
        Just("primary"),
    ]
}

fn filter_attr() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("type"), Just("value"), Just("primary")]
}

fn filter_literal() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("\"work\"".to_owned()),
        Just("\"home\"".to_owned()),
        Just("\"primary\"".to_owned()),
        any::<bool>().prop_map(|value| value.to_string()),
    ]
}

fn simple_path() -> BoxedStrategy<String> {
    prop_oneof![
        base_attr().prop_map(str::to_owned),
        (parent_attr(), sub_attr()).prop_map(|(parent, sub_attr)| format!("{parent}.{sub_attr}")),
    ]
    .boxed()
}

fn filtered_path() -> BoxedStrategy<String> {
    (
        prop_oneof![Just("emails"), Just("addresses"), Just("phoneNumbers")],
        filter_attr(),
        filter_literal(),
        prop::option::of(sub_attr()),
    )
        .prop_map(|(base, filter_attr, literal, sub_attr)| {
            let path = format!("{base}[{filter_attr} eq {literal}]");
            sub_attr.map_or(path.clone(), |sub_attr| format!("{path}.{sub_attr}"))
        })
        .boxed()
}

fn patch_path() -> BoxedStrategy<String> {
    prop_oneof![simple_path(), filtered_path()].boxed()
}

fn parse_patch_path(input: &str) -> Result<PatchPath, TestCaseError> {
    input.parse::<PatchPath>().map_err(|error| {
        TestCaseError::fail(format!(
            "failed to parse generated PATCH path {input:?}: {error}"
        ))
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn generated_patch_paths_reparse_after_display(input in patch_path()) {
        let path = parse_patch_path(&input)?;
        let display = path.to_string();
        let reparsed = parse_patch_path(&display)?;

        prop_assert_eq!(reparsed.to_string(), display);
    }

    #[test]
    fn simple_attr_paths_display_without_normalization(input in simple_path()) {
        let path = parse_patch_path(&input)?;

        prop_assert_eq!(path.to_string(), input);
    }

    #[test]
    fn filtered_paths_keep_value_filter_and_optional_sub_attr(input in filtered_path()) {
        let path = parse_patch_path(&input)?;
        let display = path.to_string();
        let reparsed = parse_patch_path(&display)?;

        prop_assert!(reparsed.filter().is_some());
        prop_assert_eq!(reparsed.to_string(), display);
    }
}

#[test]
fn rejects_unterminated_value_filters() -> Result<(), Box<dyn std::error::Error>> {
    let error = r#"emails[type eq "work""#
        .parse::<PatchPath>()
        .err()
        .ok_or_else(|| std::io::Error::other("expected unterminated filter to fail"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    Ok(())
}

#[test]
fn rejects_nested_value_paths_inside_value_filters() -> Result<(), Box<dyn std::error::Error>> {
    let error = r#"emails[value[type eq "work"]].value"#
        .parse::<PatchPath>()
        .err()
        .ok_or_else(|| std::io::Error::other("expected nested value path to fail"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    Ok(())
}

#[test]
fn rejects_multiple_sub_attributes_after_value_filters() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        r#"emails[type eq "work"].value.type"#,
        r#"addresses[type eq "work"].streetAddress.formatted"#,
    ] {
        let error = input
            .parse::<PatchPath>()
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    }
    Ok(())
}
