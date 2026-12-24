use scimera::v2::{
    error::{FilterError, PathBoundary, PathError},
    schema_free, CompareOp, Filter, PatchPath, Scim, ScimError, ScimLimits, ScimType, ScimValue,
};

fn filter(input: &str) -> Result<Filter, ScimError> {
    input.parse()
}

#[test]
fn parses_logical_filter_into_tree() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"userName co "@example.com" and active eq true"#)?;

    assert!(matches!(parsed, Filter::And(_)));
    Ok(())
}

#[test]
fn parses_all_compare_operators() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (r#"userName eq "a""#, CompareOp::Eq),
        (r#"userName ne "a""#, CompareOp::Ne),
        (r#"userName co "a""#, CompareOp::Co),
        (r#"userName sw "a""#, CompareOp::Sw),
        (r#"userName ew "a""#, CompareOp::Ew),
        (r#"count gt 1"#, CompareOp::Gt),
        (r#"count ge 1"#, CompareOp::Ge),
        (r#"count lt 1"#, CompareOp::Lt),
        (r#"count le 1"#, CompareOp::Le),
    ];

    for (input, expected) in cases {
        let Filter::Compare { op, .. } = filter(input)? else {
            return Err(format!("expected comparison filter for {input}").into());
        };
        assert_eq!(op, expected, "parsed {input}");
    }
    Ok(())
}

#[test]
fn parses_presence_or_and_not() -> Result<(), Box<dyn std::error::Error>> {
    let Filter::Not(inner) = filter(r#"not (userName pr or active eq false)"#)? else {
        return Err("expected not filter".into());
    };
    let Filter::Or(operands) = *inner else {
        return Err("expected or filter".into());
    };

    assert!(matches!(
        operands.as_slice(),
        [
            Filter::Present { .. },
            Filter::Compare {
                op: CompareOp::Eq,
                ..
            }
        ]
    ));
    Ok(())
}

#[test]
fn parses_value_path_filter_with_rfc_inner_comparison() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"emails[type eq "work" and value co "@example.com"]"#)?;

    let Filter::ValuePath {
        path,
        filter,
        sub_attr,
    } = parsed
    else {
        return Err("expected value-path filter".into());
    };
    assert_eq!(path.to_string(), "emails");
    assert_eq!(sub_attr, None);
    assert!(matches!(*filter, Filter::And(_)));
    Ok(())
}

#[test]
fn parses_value_path_sub_attribute_presence() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"emails[type eq "work" and value pr]"#)?;

    let Filter::ValuePath {
        path,
        filter,
        sub_attr,
    } = parsed
    else {
        return Err("expected value-path filter".into());
    };
    assert_eq!(path.to_string(), "emails");
    assert_eq!(sub_attr, None);
    assert!(matches!(*filter, Filter::And(_)));
    Ok(())
}

#[test]
fn parses_decimal_number_literal() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"cost ge 3.5"#)?;

    let Filter::Compare { op, value, .. } = parsed else {
        return Err(std::io::Error::other("expected comparison filter").into());
    };

    assert_eq!(op, CompareOp::Ge);
    let expected = serde_json::Number::from_f64(3.5)
        .ok_or_else(|| std::io::Error::other("expected finite JSON number"))?;
    assert_eq!(value, ScimValue::Number(expected));
    Ok(())
}

fn with_depth(max_filter_depth: usize) -> Scim {
    Scim::default().with_limits(ScimLimits {
        max_filter_depth,
        ..ScimLimits::default()
    })
}

#[test]
fn rejects_too_deep_filter() -> Result<(), Box<dyn std::error::Error>> {
    let error = with_depth(1)
        .filter(r#"not (active eq true)"#)
        .err()
        .ok_or("expected filter depth error")?;

    assert!(matches!(
        error,
        ScimError::Filter(FilterError::DepthLimit {
            actual: 2,
            maximum: 1,
        })
    ));
    Ok(())
}

fn chain(term: &str, operator: &str, terms: usize) -> String {
    vec![term; terms].join(&format!(" {operator} "))
}

#[test]
fn chain_length_does_not_count_as_nesting() -> Result<(), Box<dyn std::error::Error>> {
    for operator in ["and", "or"] {
        for terms in [33, 100] {
            let flat = chain("value pr", operator, terms);
            filter(&flat)?;
            filter(&format!("members[{flat}]"))?;
            format!("members[{flat}]").parse::<PatchPath>()?;
        }
    }

    with_depth(1).filter("a pr and b pr or c pr")?;
    Ok(())
}

#[test]
fn nesting_is_bounded_at_the_default_depth() -> Result<(), Box<dyn std::error::Error>> {
    let nest = |open: &str, close: &str, levels: usize| {
        format!("{}a pr{}", open.repeat(levels), close.repeat(levels))
    };
    let cases = [
        ("group", "", "", "(", ")", 31),
        ("mixed groups", "", "", "b pr or c pr and (", ")", 31),
        ("trailing chain", "", "", "(", " and b pr or c pr)", 31),
        ("not", "", "", "not (", ")", 31),
        ("value path group", "x[", "]", "(", ")", 30),
        ("value path not", "x[", "]", "not (", ")", 30),
    ];

    for (name, prefix, suffix, open, close, deepest) in cases {
        let accepted = format!("{prefix}{}{suffix}", nest(open, close, deepest));
        let parsed = filter(&accepted)?;
        assert_eq!(filter(&parsed.to_string())?, parsed, "{name}");

        let rejected = format!("{prefix}{}{suffix}", nest(open, close, deepest + 1));
        assert!(
            matches!(
                filter(&rejected),
                Err(ScimError::Filter(FilterError::DepthLimit {
                    actual: 33,
                    maximum: 32,
                }))
            ),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn longest_default_chain_supports_every_operation() -> Result<(), Box<dyn std::error::Error>> {
    let max_length = ScimLimits::default().max_filter_length;
    for (operator, term, resource) in [
        ("or", "b pr", serde_json::json!({ "a": 1 })),
        ("and", "a pr", serde_json::json!({ "a": 1 })),
    ] {
        let separator = operator.len() + 2;
        let terms = (max_length + separator) / (term.len() + separator);
        let input = chain(term, operator, terms);
        let parsed = filter(&input)?;

        assert!(filter(&chain(term, operator, terms + 1)).is_err());
        assert_eq!(parsed.to_string(), input);
        assert_eq!(parsed.clone(), parsed);
        assert_eq!(schema_free::matches(&parsed, &resource)?, operator == "and");

        let (Filter::And(operands) | Filter::Or(operands)) = &parsed else {
            return Err("expected logical filter".into());
        };
        assert_eq!(operands.as_slice().len(), terms);
    }
    Ok(())
}

#[test]
fn chain_evaluation_reaches_the_last_operand() -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({ "a": 1 });

    assert!(schema_free::matches(
        &filter("b pr or c pr or a pr")?,
        &resource
    )?);
    assert!(!schema_free::matches(
        &filter("a pr and a pr and b pr")?,
        &resource
    )?);
    Ok(())
}

#[test]
fn display_keeps_explicit_groups() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        "(a pr or b pr) or c pr",
        "a pr and (b pr and c pr)",
        "(a pr or b pr) and c pr",
        "a pr and b pr or c pr",
    ] {
        assert_eq!(filter(input)?.to_string(), input);
    }
    Ok(())
}

#[test]
fn parses_not_only_with_parenthesized_filter() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"not (active eq true)"#)?;
    assert_eq!(parsed.to_string(), "not (active eq true)");

    let nested = filter(r#"not (not (active eq true))"#)?;
    assert_eq!(nested.to_string(), "not (not (active eq true))");

    for input in [r#"not active eq true"#, r#"not not (active eq true)"#] {
        let error = filter(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn enforces_operator_and_not_spacing() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        filter(r#"userName eq "bjensen""#)?.to_string(),
        r#"userName eq "bjensen""#
    );
    assert_eq!(
        filter(r#"not (active eq true)"#)?.to_string(),
        "not (active eq true)"
    );

    for input in [
        r#"userName eq"bjensen""#,
        r#"userNameeq "bjensen""#,
        "not(active eq true)",
        r#"active eq trueand userName pr"#,
    ] {
        let error = filter(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn rejects_non_rfc_attribute_names() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        r#"1userName eq "bjensen""#,
        r#"user$Name eq "bjensen""#,
        r#"name..familyName eq "Jensen""#,
    ] {
        let error = filter(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
        assert!(matches!(
            error,
            ScimError::Filter(FilterError::Path {
                source: PathError::MalformedComponent {
                    boundary: PathBoundary::Filter,
                    ..
                },
            }) | ScimError::Filter(FilterError::Grammar { .. })
        ));
    }
    Ok(())
}

#[test]
fn rejects_non_json_filter_literals() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        "active eq TRUE",
        "active eq False",
        "nickName eq NULL",
        "cost eq 01",
        "cost eq +1",
        "cost eq .5",
        "cost eq 1e309",
    ] {
        let error = filter(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn invalid_filter_error_response_redacts_raw_filter_text() -> Result<(), Box<dyn std::error::Error>>
{
    let secret = "secret-like-token-123";
    let raw = format!(r#"userName eq"{secret}""#);
    let error = Scim::default()
        .query_tolerant([("filter", &raw)])?
        .into_strict()
        .err()
        .ok_or("expected invalid filter")?;

    let response = ScimError::from(error).to_error_response();
    let detail = response
        .detail
        .as_deref()
        .ok_or_else(|| std::io::Error::other("expected error detail"))?;

    assert_eq!(response.scim_type.as_deref(), Some("invalidFilter"));
    assert!(!detail.contains(secret));
    Ok(())
}

#[test]
fn filter_parse_preserves_semantic_reason() -> Result<(), Box<dyn std::error::Error>> {
    let error = Scim::default()
        .filter("userName eq")
        .err()
        .ok_or("expected invalid filter")?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    assert!(matches!(
        error,
        ScimError::Filter(FilterError::Grammar { .. })
    ));
    Ok(())
}

#[test]
fn filter_lexical_error_preserves_serde_source() -> Result<(), Box<dyn std::error::Error>> {
    let error = filter(r#"userName eq "\q""#)
        .err()
        .ok_or_else(|| std::io::Error::other("expected lexical error"))?;

    assert!(matches!(
        error,
        ScimError::Filter(FilterError::Lexical {
            source: Some(_),
            ..
        })
    ));
    Ok(())
}

#[test]
fn filter_serializes_as_scim_string() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"userName eq "sebas@example.com" and active eq true"#)?;
    let value = serde_json::to_value(&parsed)?;

    assert_eq!(
        value,
        r#"userName eq "sebas@example.com" and active eq true"#
    );
    let roundtrip = filter(value.as_str().ok_or("expected filter string")?)?;
    assert_eq!(roundtrip.to_string(), parsed.to_string());
    Ok(())
}

#[test]
fn rejects_invalid_string_escapes() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        r#"userName eq "\q""#,
        r#"userName eq "\uGHIJ""#,
        "userName eq \"unterminated",
    ] {
        let error = filter(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn decodes_json_unicode_string_literals() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = filter(r#"userName eq "\uD800\uDC00""#)?;

    let Filter::Compare { value, .. } = parsed else {
        return Err(std::io::Error::other("expected comparison filter").into());
    };

    assert_eq!(value, ScimValue::String("\u{10000}".to_owned()));
    Ok(())
}

#[test]
fn rejects_attr_paths_with_more_than_one_sub_attribute() {
    for input in [
        "name.family.given pr",
        r#"emails[name.family.given eq "x"]"#,
        r#"urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.displayName.extra eq "x""#,
    ] {
        assert!(filter(input).is_err(), "expected {input:?} to fail");
    }
}

#[test]
fn parses_schema_qualified_single_sub_attribute_path() -> Result<(), Box<dyn std::error::Error>> {
    let input = r#"urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.displayName eq "Ada""#;
    let parsed = filter(input)?;

    let Filter::Compare { path, .. } = parsed else {
        return Err(std::io::Error::other("expected comparison filter").into());
    };

    assert_eq!(
        path.to_string(),
        "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.displayName"
    );
    Ok(())
}

#[test]
fn rejects_invalid_patch_value_path_suffixes() {
    for input in [
        r#"emails[type eq "work"].value.extra"#,
        r#"emails[type eq "work"].urn:foo:bar"#,
        r#"emails[type eq "work"]suffix"#,
        "name.family.given",
    ] {
        assert!(
            input.parse::<PatchPath>().is_err(),
            "expected {input:?} to fail"
        );
    }
}

#[test]
fn rejects_patch_only_suffixes_in_normal_filters() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        r#"emails[type eq "work"].value"#,
        r#"emails[type eq "work"].value co "@example.com""#,
    ] {
        let error = filter(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}
