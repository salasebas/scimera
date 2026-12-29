use std::{
    error::Error,
    time::{Duration, Instant},
};

use proptest::prelude::*;
use scimera::v2::{
    error::FilterError, AttributeType, PreparedPassword, PreparedUserName, Schema, SchemaAttribute,
    SchemaRegistry, Scim, ScimError, ScimPath, ScimStatus, ScimType, CORE_USER_SCHEMA,
    ENTERPRISE_USER_SCHEMA,
};

type TestResult = Result<(), Box<dyn Error>>;

const BADGE_SCHEMA: &str = "urn:example:params:scim:schemas:extension:badge:2.0:User";

fn key_in(scim: &Scim, schema: &str, path: &str, value: &str) -> Result<String, ScimError> {
    let path = ScimPath::parse(path)?;
    Ok(scim.comparison_key(schema, &path, value)?.into_owned())
}

fn key(path: &str, value: &str) -> Result<String, ScimError> {
    key_in(&Scim::default(), CORE_USER_SCHEMA, path, value)
}

fn user_name(value: &str) -> Result<String, ScimError> {
    PreparedUserName::new(value).map(PreparedUserName::into_string)
}

fn password(value: &str) -> Result<String, ScimError> {
    Ok(PreparedPassword::new(value)?.as_str().to_owned())
}

/// A schema whose `caseExact` values contradict the attribute types, and which
/// reuses the name `userName`.
fn badge_scim() -> Result<Scim, ScimError> {
    let loose = |name: &str, attribute_type| {
        SchemaAttribute::builder(name, attribute_type)
            .case_exact(false)
            .build()
    };
    let holder = SchemaAttribute::builder("holder", AttributeType::Complex)
        .sub_attribute(loose("userName", AttributeType::String))
        .build();
    let schema = Schema::builder(BADGE_SCHEMA)
        .schema_attribute(loose("photo", AttributeType::Reference))
        .schema_attribute(loose("seal", AttributeType::Binary))
        .schema_attribute(loose("userName", AttributeType::String))
        .schema_attribute(holder)
        .build()?;
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_optional_extension(CORE_USER_SCHEMA, schema)?;
    Ok(Scim::new(registry))
}

#[test]
fn rfc7613_username_examples() -> TestResult {
    for (example, input, expected) in [
        (1, "juliet@example.com", Some("juliet@example.com")),
        (2, "fussball", Some("fussball")),
        (3, "fu\u{DF}ball", Some("fu\u{DF}ball")),
        (4, "\u{3C0}", Some("\u{3C0}")),
        (5, "\u{3A3}", Some("\u{3C3}")),
        (6, "\u{3C3}", Some("\u{3C3}")),
        (7, "\u{3C2}", Some("\u{3C2}")),
        (8, "foo bar", Some("foo bar")),
        (9, "", None),
        (10, "henry\u{2163}", None),
        (11, "\u{265A}", None),
    ] {
        let prepared = user_name(input).ok();
        assert_eq!(prepared.as_deref(), expected, "example {example}");
        if let Some(prepared) = prepared {
            assert_eq!(key("userName", input)?, prepared, "example {example}");
        }
    }
    Ok(())
}

#[test]
fn rfc7613_password_examples() {
    for (example, input, expected) in [
        (
            12,
            "correct horse battery staple",
            Some("correct horse battery staple"),
        ),
        (
            13,
            "Correct Horse Battery Staple",
            Some("Correct Horse Battery Staple"),
        ),
        (14, "\u{3C0}\u{DF}\u{E5}", Some("\u{3C0}\u{DF}\u{E5}")),
        (15, "Jack of \u{2666}s", Some("Jack of \u{2666}s")),
        (16, "foo\u{1680}bar", Some("foo bar")),
        (17, "my cat is a \tby", None),
    ] {
        assert_eq!(
            password(input).ok().as_deref(),
            expected,
            "example {example}"
        );
    }
}

#[test]
fn equivalent_spellings_share_a_key() -> TestResult {
    for (left, right, same_display_name) in [
        ("JOSÉ", "josé", true),
        ("jose\u{301}", "jos\u{E9}", true),
        ("\u{FF41}\u{FF44}\u{FF41}", "ada", false),
    ] {
        assert_eq!(key("userName", left)?, key("userName", right)?, "{left}");
        assert_eq!(
            PreparedUserName::new(left)?,
            PreparedUserName::new(right)?,
            "{left}"
        );
        assert_eq!(
            key("displayName", left)? == key("displayName", right)?,
            same_display_name,
            "{left}"
        );
    }
    Ok(())
}

#[test]
fn case_insensitive_text_uses_simple_case_folding() -> TestResult {
    let family_name = |value| key("name.familyName", value);
    assert_eq!(family_name("ΝΙΚΟΣ")?, family_name("νικος")?);
    assert_ne!(family_name("straße")?, family_name("STRASSE")?);
    assert_eq!(family_name("STRA\u{1E9E}E")?, family_name("straße")?);
    assert_eq!(family_name("\u{1FB3}")?, family_name("\u{3B1}\u{345}")?);
    Ok(())
}

#[test]
fn case_exact_text_is_composed_and_not_folded() -> TestResult {
    let external_id = |value| key("externalId", value);
    assert_ne!(external_id("JOSÉ")?, external_id("josé")?);
    assert_eq!(external_id("jose\u{301}")?, external_id("jos\u{E9}")?);
    Ok(())
}

#[test]
fn reference_and_binary_ignore_case_exact() -> TestResult {
    let scim = badge_scim()?;
    for path in ["photo", "seal"] {
        for value in ["https://EXAMPLE.com/A", "QUJD", "Jose\u{301}"] {
            assert_eq!(key_in(&scim, BADGE_SCHEMA, path, value)?, value, "{path}");
        }
    }
    Ok(())
}

#[test]
fn only_the_core_user_name_uses_the_username_profile() -> TestResult {
    let scim = badge_scim()?;
    let fullwidth = "\u{FF21}da";
    for path in ["userName", "holder.userName"] {
        let badge_key = key_in(&scim, BADGE_SCHEMA, path, fullwidth)?;
        assert_eq!(badge_key, "\u{FF41}da", "{path}");
    }
    assert_eq!(
        key_in(&scim, CORE_USER_SCHEMA, "userName", fullwidth)?,
        "ada"
    );
    Ok(())
}

#[test]
fn paths_ignore_case_and_accept_a_schema_urn() -> TestResult {
    let scim = badge_scim()?;
    let fullwidth = "\u{FF21}da";
    for (schema, path, expected) in [
        (CORE_USER_SCHEMA, "USERNAME".to_owned(), "ada"),
        (
            CORE_USER_SCHEMA,
            format!("{CORE_USER_SCHEMA}:username"),
            "ada",
        ),
        (BADGE_SCHEMA, format!("{CORE_USER_SCHEMA}:userName"), "ada"),
        (
            CORE_USER_SCHEMA,
            format!("{BADGE_SCHEMA}:UserName"),
            "\u{FF41}da",
        ),
        (CORE_USER_SCHEMA, "NAME.familyname".to_owned(), "\u{FF41}da"),
        (
            CORE_USER_SCHEMA,
            format!("{ENTERPRISE_USER_SCHEMA}:Department"),
            "\u{FF41}da",
        ),
    ] {
        assert_eq!(key_in(&scim, schema, &path, fullwidth)?, expected, "{path}");
    }
    Ok(())
}

#[test]
fn case_exact_metadata_cannot_disable_user_name_case_mapping() -> TestResult {
    let mut registry = SchemaRegistry::scim_v2();
    registry.register_schema(
        Schema::builder(CORE_USER_SCHEMA)
            .schema_attribute(
                SchemaAttribute::builder("userName", AttributeType::String)
                    .case_exact(true)
                    .build(),
            )
            .build()?,
    )?;
    let scim = Scim::new(registry);
    assert_eq!(key_in(&scim, CORE_USER_SCHEMA, "userName", "ADA")?, "ada");
    Ok(())
}

#[test]
fn spaces_separate_the_parts_of_a_name() {
    for accepted in ["foo bar", "foo  bar", "a \u{5D0}"] {
        assert_eq!(user_name(accepted).ok().as_deref(), Some(accepted));
    }
    for rejected in [
        " ",
        " foo",
        "foo ",
        "foo\u{3000}bar",
        "foo\u{A0}bar",
        "foo\tbar",
    ] {
        assert!(user_name(rejected).is_err(), "{rejected:?}");
    }
}

#[test]
fn right_to_left_names_follow_the_bidi_rule_per_part() {
    for accepted in [
        "\u{5D0}\u{5B0}\u{5D1}",
        "\u{628}\u{64E}\u{62A}",
        "\u{5D0}\u{5B0}",
        "abc \u{5D0}\u{5D1}",
    ] {
        assert_eq!(user_name(accepted).ok().as_deref(), Some(accepted));
    }
    for rejected in ["abc\u{5D0}\u{5D1}", "\u{5D0}a", "abc \u{5D0}-"] {
        assert!(user_name(rejected).is_err(), "{rejected:?}");
    }
}

#[test]
fn passwords_keep_what_names_lose() {
    for value in [
        "Secret",
        "secret",
        "\u{FF33}ecret",
        "  a  b  ",
        "\u{1F914}",
        "abc\u{5D0}",
    ] {
        assert_eq!(password(value).ok().as_deref(), Some(value));
    }
}

#[test]
fn passwords_reject_disallowed_code_points() {
    for rejected in ["", "a\u{378}", "a\u{E000}", "a\u{0}", "a\u{200B}"] {
        assert!(password(rejected).is_err(), "{rejected:?}");
    }
}

#[test]
fn rejected_names_never_share_the_key_of_an_accepted_name() -> TestResult {
    for (rejected, accepted) in [("\u{212A}athy", "kathy"), ("L\u{B7}L", "l\u{B7}l")] {
        assert!(user_name(rejected).is_err());
        assert_eq!(user_name(accepted)?, accepted);
        assert_ne!(key("userName", rejected)?, key("userName", accepted)?);
        assert_eq!(key("userName", rejected)?, key("userName", rejected)?);
    }
    Ok(())
}

#[test]
fn rejected_names_still_ignore_case() -> TestResult {
    assert!(user_name("★BOB").is_err());
    assert_eq!(key("userName", "★BOB")?, key("userName", "★bob")?);
    Ok(())
}

#[test]
fn incomplete_names_work_as_substrings_of_a_key() -> TestResult {
    let stored = key("userName", "Foo Bar")?;
    assert!(stored.starts_with(&key("userName", "FOO ")?));
    assert!(stored.contains(&key("userName", " ")?));
    assert!(stored.ends_with(&key("userName", " BAR")?));
    assert!(stored.contains(&key("userName", "")?));
    Ok(())
}

#[test]
fn rejection_does_not_reveal_the_value() -> TestResult {
    let secret = "tell-nobody\u{0}";
    for (error, attribute) in [
        (user_name(secret).err(), "userName"),
        (password(secret).err(), "password"),
    ] {
        let error = error.ok_or("the value must be rejected")?;
        assert_eq!(error.status(), ScimStatus::BAD_REQUEST);
        assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
        assert!(error.to_string().contains(attribute));
        let response = error.to_error_response().to_json_string()?;
        for text in [error.to_string(), format!("{error:?}"), response] {
            assert!(!text.contains("tell-nobody"), "{text}");
        }
    }
    Ok(())
}

#[test]
fn debug_hides_the_password() -> TestResult {
    let prepared = PreparedPassword::new("tell-nobody")?;
    assert_eq!(format!("{prepared:?}"), "PreparedPassword([REDACTED])");
    Ok(())
}

#[test]
fn attributes_without_a_text_key_are_refused() -> TestResult {
    let scim = Scim::default();
    let refusal = |schema: &str, path: &str| key_in(&scim, schema, path, "tell-nobody").err();
    for (schema, path) in [
        (CORE_USER_SCHEMA, "nickname.first"),
        (CORE_USER_SCHEMA, "unknown"),
        ("urn:example:unknown", "userName"),
    ] {
        assert!(
            matches!(
                refusal(schema, path),
                Some(ScimError::Filter(FilterError::UnknownAttribute { .. }))
            ),
            "{path}"
        );
    }
    let qualified_password = format!("{CORE_USER_SCHEMA}:password");
    for path in [
        "active",
        "name",
        "password",
        "PASSWORD",
        &qualified_password,
    ] {
        let error = refusal(CORE_USER_SCHEMA, path).ok_or("the path must be refused")?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter), "{path}");
        assert!(!error.to_string().contains("tell-nobody"), "{path}");
        assert!(
            matches!(
                error,
                ScimError::Filter(FilterError::AttributeTypeMismatch { .. })
            ),
            "{path}"
        );
    }
    Ok(())
}

fn tricky_text() -> impl Strategy<Value = String> {
    let tricky = "aAkKlLiIsS1 \u{B7}\u{DF}\u{130}\u{131}\u{149}\u{300}\u{301}\u{307}\u{327}\u{345}\
        \u{3A3}\u{3C2}\u{3C3}\u{3F4}\u{5D0}\u{5B0}\u{5F3}\u{627}\u{628}\u{64E}\u{660}\u{6F0}\
        \u{915}\u{94D}\u{1100}\u{1161}\u{11A8}\u{13A0}\u{AB70}\u{1E9E}\u{1F88}\u{1FB3}\u{200C}\
        \u{200D}\u{2126}\u{212A}\u{212B}\u{3000}\u{3099}\u{30AB}\u{30FB}\u{FB01}\u{FF21}\u{FF76}\
        \u{FF9E}\u{FFA0}\u{FFA1}\u{FFC2}\u{FFE3}";
    let c = prop_oneof![
        3 => proptest::sample::select(tricky.chars().collect::<Vec<_>>()),
        1 => any::<char>(),
    ];
    proptest::collection::vec(c, 0..12).prop_map(String::from_iter)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn a_key_is_its_own_key(value in tricky_text()) {
        for path in ["userName", "displayName", "externalId"] {
            let once = key(path, &value)?;
            prop_assert_eq!(&key(path, &once)?, &once, "{}", path);
        }
    }

    #[test]
    fn a_prepared_name_is_its_key(value in tricky_text()) {
        let key = key("userName", &value)?;
        match user_name(&value) {
            Ok(prepared) => prop_assert_eq!(prepared, key),
            Err(_) => prop_assert!(user_name(&key).is_err()),
        }
    }
}

fn mebibyte_of(unit: &str) -> String {
    unit.repeat((1 << 20) / unit.len())
}

/// A quadratic scan of one mebibyte takes many minutes.
fn assert_accepted_in_linear_time(value: &str) {
    let started = Instant::now();
    assert!(password(value).is_ok_and(|prepared| prepared == value));
    assert!(user_name(value).is_ok_and(|prepared| prepared == value));
    assert!(started.elapsed() < Duration::from_secs(60));
}

#[test]
fn long_digit_runs_cost_linear_time() {
    assert_accepted_in_linear_time(&format!("\u{627}{}", mebibyte_of("\u{660}")));
}

#[test]
fn long_joiner_runs_cost_linear_time() {
    assert_accepted_in_linear_time(&format!("\u{915}{}", mebibyte_of("\u{94D}\u{200D}")));
}

#[test]
fn long_non_joiner_runs_cost_linear_time() {
    let run = mebibyte_of("\u{64E}\u{200C}\u{64E}\u{628}");
    assert_accepted_in_linear_time(&format!("\u{628}{run}"));
}

#[test]
fn long_mark_runs_cost_linear_time() {
    let marks = mebibyte_of("\u{64E}");
    assert_accepted_in_linear_time(&format!("\u{628}{marks}\u{200C}\u{628}"));
}
