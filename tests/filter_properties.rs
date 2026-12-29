use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use scimera::v2::{Filter, Scim, ScimLimits};

fn attr_name() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("userName".to_owned()),
        Just("active".to_owned()),
        Just("name.givenName".to_owned()),
        Just("emails.value".to_owned()),
    ]
}

fn compare_op() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("eq"),
        Just("ne"),
        Just("co"),
        Just("sw"),
        Just("ew"),
        Just("gt"),
        Just("ge"),
        Just("lt"),
        Just("le"),
    ]
}

fn simple_literal() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z]{1,8}".prop_map(|value| format!("\"{value}\"")),
        (0i32..100).prop_map(|value| value.to_string()),
        any::<bool>().prop_map(|value| value.to_string()),
    ]
}

fn leaf_filter() -> BoxedStrategy<String> {
    prop_oneof![
        attr_name().prop_map(|path| format!("{path} pr")),
        (attr_name(), compare_op(), simple_literal())
            .prop_map(|(path, op, value)| format!("{path} {op} {value}")),
    ]
    .boxed()
}

fn valid_filter() -> BoxedStrategy<String> {
    leaf_filter()
        .prop_recursive(3, 12, 2, |inner| {
            prop_oneof![
                inner.clone().prop_map(|filter| format!("not ({filter})")),
                inner.clone().prop_map(|filter| format!("not({filter})")),
                inner.clone().prop_map(|filter| format!("({filter})")),
                (inner.clone(), prop_oneof![Just("and"), Just("or")], inner)
                    .prop_map(|(left, op, right)| format!("{left} {op} {right}")),
            ]
        })
        .boxed()
}

fn malformed_spacing_filter() -> BoxedStrategy<String> {
    prop_oneof![
        (attr_name(), simple_literal()).prop_map(|(path, value)| format!("{path} eq{value}")),
        (attr_name(), simple_literal()).prop_map(|(path, value)| format!("{path}eq {value}")),
        leaf_filter().prop_map(|filter| format!("not {filter}")),
        (leaf_filter(), leaf_filter()).prop_map(|(left, right)| format!("{left}and {right}")),
    ]
    .boxed()
}

fn control_characters() -> &'static [char] {
    &[
        '\u{0000}', '\u{0001}', '\u{0008}', '\u{000b}', '\u{000c}', '\u{001f}',
    ]
}

fn parse_filter(input: &str) -> Result<Filter, TestCaseError> {
    input.parse().map_err(|error| {
        TestCaseError::fail(format!(
            "failed to parse generated filter {input:?}: {error}"
        ))
    })
}

fn to_test_error(error: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn display_output_reparses_to_the_same_filter(input in valid_filter()) {
        let filter = parse_filter(&input)?;
        let display = filter.to_string();
        let reparsed = parse_filter(&display)?;

        prop_assert_eq!(&reparsed, &filter);
        prop_assert_eq!(reparsed.to_string(), display);
    }

    #[test]
    fn json_string_round_trips_through_display_form(input in valid_filter()) {
        let filter = parse_filter(&input)?;
        let display = filter.to_string();
        let value = serde_json::to_value(&filter).map_err(to_test_error)?;
        let expected_value = serde_json::Value::String(display.clone());

        prop_assert_eq!(&value, &expected_value);

        let roundtrip = parse_filter(value.as_str().unwrap_or_default())?;
        prop_assert_eq!(roundtrip.to_string(), display);
    }

    #[test]
    fn malformed_spacing_is_rejected(input in malformed_spacing_filter()) {
        prop_assert!(input.parse::<Filter>().is_err(), "{input:?} should be rejected");
    }

    #[test]
    fn generated_filters_respect_configured_length_limits(repetitions in 2usize..24) {
        let input = (0..repetitions)
            .map(|_| "userName pr")
            .collect::<Vec<_>>()
            .join(" and ");
        let limits = ScimLimits {
            max_filter_length: input.len() - 1,
            ..ScimLimits::default()
        };

        prop_assert!(Scim::default().with_limits(limits).filter(&input).is_err());
    }
}

#[test]
fn unescaped_control_characters_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
    for ch in control_characters() {
        for input in [
            format!("user{ch}Name pr"),
            format!("userName eq \"a{ch}b\""),
        ] {
            if input.parse::<Filter>().is_ok() {
                return Err(
                    std::io::Error::other(format!("expected {input:?} to be rejected")).into(),
                );
            }
        }
    }
    Ok(())
}
