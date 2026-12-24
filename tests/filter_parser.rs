use scimera::v2::{
    error::{FilterError, PathBoundary, PathError},
    CompareOp, Filter, MaybeFilter, PatchPath, QueryExpr, ScimError, ScimType, ScimValue,
};

#[test]
fn parses_and_compiles_filter() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName co "@example.com" and active eq true"#)?;
    let query = filter.compile_to_query_expr()?;

    assert!(matches!(query, QueryExpr::And(_)));
    Ok(())
}

#[test]
fn compiles_all_compare_operators_to_neutral_query_exprs() -> Result<(), Box<dyn std::error::Error>>
{
    let cases = [
        (r#"userName eq "a""#, "Eq"),
        (r#"userName ne "a""#, "Ne"),
        (r#"userName co "a""#, "Contains"),
        (r#"userName sw "a""#, "StartsWith"),
        (r#"userName ew "a""#, "EndsWith"),
        (r#"count gt 1"#, "GreaterThan"),
        (r#"count ge 1"#, "GreaterOrEqual"),
        (r#"count lt 1"#, "LessThan"),
        (r#"count le 1"#, "LessOrEqual"),
    ];

    for (input, expected) in cases {
        let query = Filter::parse(input)?.compile_to_query_expr()?;
        let actual = match query {
            QueryExpr::Eq { .. } => "Eq",
            QueryExpr::Ne { .. } => "Ne",
            QueryExpr::Contains { .. } => "Contains",
            QueryExpr::StartsWith { .. } => "StartsWith",
            QueryExpr::EndsWith { .. } => "EndsWith",
            QueryExpr::GreaterThan { .. } => "GreaterThan",
            QueryExpr::GreaterOrEqual { .. } => "GreaterOrEqual",
            QueryExpr::LessThan { .. } => "LessThan",
            QueryExpr::LessOrEqual { .. } => "LessOrEqual",
            QueryExpr::Present { .. }
            | QueryExpr::And(_)
            | QueryExpr::Or(_)
            | QueryExpr::Not(_)
            | QueryExpr::ValuePath { .. } => "Other",
        };
        assert_eq!(actual, expected, "compiled {input}");
    }
    Ok(())
}

#[test]
fn compiles_presence_or_and_not_to_neutral_query_exprs() -> Result<(), Box<dyn std::error::Error>> {
    let query =
        Filter::parse(r#"not (userName pr or active eq false)"#)?.compile_to_query_expr()?;

    let QueryExpr::Not(inner) = query else {
        return Err(std::io::Error::other("expected not query").into());
    };
    let QueryExpr::Or(operands) = *inner else {
        return Err(std::io::Error::other("expected or query").into());
    };

    assert!(matches!(
        operands.as_slice(),
        [QueryExpr::Present { .. }, QueryExpr::Eq { .. }]
    ));
    Ok(())
}

#[test]
fn parses_value_path_filter_with_rfc_inner_comparison() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"emails[type eq "work" and value co "@example.com"]"#)?;
    let query = filter.compile_to_query_expr()?;

    let QueryExpr::ValuePath {
        path,
        filter,
        sub_attr,
    } = query
    else {
        return Err(std::io::Error::other("expected value-path query").into());
    };
    assert_eq!(path.to_string(), "emails");
    assert_eq!(sub_attr, None);
    assert!(matches!(*filter, QueryExpr::And(_)));
    Ok(())
}

#[test]
fn compiles_value_path_sub_attribute_presence() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"emails[type eq "work" and value pr]"#)?;
    let query = filter.compile_to_query_expr()?;

    let QueryExpr::ValuePath {
        path,
        filter,
        sub_attr,
    } = query
    else {
        return Err(std::io::Error::other("expected value-path query").into());
    };
    assert_eq!(path.to_string(), "emails");
    assert_eq!(sub_attr, None);
    assert!(matches!(*filter, QueryExpr::And(_)));
    Ok(())
}

#[test]
fn parses_decimal_number_literal() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"cost ge 3.5"#)?;

    let Filter::Compare { op, value, .. } = filter else {
        return Err(std::io::Error::other("expected comparison filter").into());
    };

    assert_eq!(op, CompareOp::Ge);
    let expected = serde_json::Number::from_f64(3.5)
        .ok_or_else(|| std::io::Error::other("expected finite JSON number"))?;
    assert_eq!(value, ScimValue::Number(expected));
    Ok(())
}

#[test]
fn rejects_too_deep_filter() -> Result<(), Box<dyn std::error::Error>> {
    let limits = scimera::v2::ScimLimits {
        max_filter_depth: 1,
        ..scimera::v2::ScimLimits::default()
    };
    let error = Filter::parse_with_limits(r#"not (active eq true)"#, limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected filter depth error"))?;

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
            Filter::parse(&flat)?;
            Filter::parse(&format!("members[{flat}]"))?;
            PatchPath::parse(&format!("members[{flat}]"))?;
        }
    }

    let limits = scimera::v2::ScimLimits {
        max_filter_depth: 1,
        ..scimera::v2::ScimLimits::default()
    };
    Filter::parse_with_limits("a pr and b pr or c pr", limits)?;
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
        let filter = Filter::parse(&accepted)?;
        assert_eq!(Filter::parse(&filter.to_string())?, filter, "{name}");

        let rejected = format!("{prefix}{}{suffix}", nest(open, close, deepest + 1));
        assert!(
            matches!(
                Filter::parse(&rejected),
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
    let max_length = scimera::v2::ScimLimits::default().max_filter_length;
    for (operator, term, resource) in [
        ("or", "b pr", serde_json::json!({ "a": 1 })),
        ("and", "a pr", serde_json::json!({ "a": 1 })),
    ] {
        let separator = operator.len() + 2;
        let terms = (max_length + separator) / (term.len() + separator);
        let input = chain(term, operator, terms);
        let filter = Filter::parse(&input)?;

        assert!(Filter::parse(&chain(term, operator, terms + 1)).is_err());
        assert_eq!(filter.to_string(), input);
        assert_eq!(filter.clone(), filter);
        assert_eq!(filter.evaluate_json(&resource)?, operator == "and");

        let query = filter.compile_to_query_expr()?;
        let (QueryExpr::And(operands) | QueryExpr::Or(operands)) = &query else {
            return Err(std::io::Error::other("expected logical query").into());
        };
        assert_eq!(operands.as_slice().len(), terms);
        assert_eq!(query.clone(), query);
    }
    Ok(())
}

#[test]
fn chain_evaluation_reaches_the_last_operand() -> Result<(), Box<dyn std::error::Error>> {
    let resource = serde_json::json!({ "a": 1 });

    assert!(Filter::parse("b pr or c pr or a pr")?.evaluate_json(&resource)?);
    assert!(!Filter::parse("a pr and a pr and b pr")?.evaluate_json(&resource)?);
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
        assert_eq!(Filter::parse(input)?.to_string(), input);
    }
    Ok(())
}

#[test]
fn parses_not_only_with_parenthesized_filter() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"not (active eq true)"#)?;
    assert_eq!(filter.to_string(), "not (active eq true)");

    let nested = Filter::parse(r#"not (not (active eq true))"#)?;
    assert_eq!(nested.to_string(), "not (not (active eq true))");

    for input in [r#"not active eq true"#, r#"not not (active eq true)"#] {
        let error = Filter::parse(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn enforces_operator_and_not_spacing() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        Filter::parse(r#"userName eq "bjensen""#)?.to_string(),
        r#"userName eq "bjensen""#
    );
    assert_eq!(
        Filter::parse(r#"not (active eq true)"#)?.to_string(),
        "not (active eq true)"
    );

    for input in [
        r#"userName eq"bjensen""#,
        r#"userNameeq "bjensen""#,
        "not(active eq true)",
        r#"active eq trueand userName pr"#,
    ] {
        let error = Filter::parse(input)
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
        let error = Filter::parse(input)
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
        let error = Filter::parse(input)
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
    let filter = MaybeFilter::parse(&format!(r#"userName eq"{secret}""#));
    let MaybeFilter::Invalid(error) = filter else {
        return Err(std::io::Error::other("expected invalid filter").into());
    };

    let response = error.into_scim_error().to_error_response();
    let detail = response
        .detail
        .as_deref()
        .ok_or_else(|| std::io::Error::other("expected error detail"))?;

    assert_eq!(response.scim_type.as_deref(), Some("invalidFilter"));
    assert!(!detail.contains(secret));
    Ok(())
}

#[test]
fn filter_json_helpers_preserve_semantic_reason() -> Result<(), Box<dyn std::error::Error>> {
    let raw_filter = "userName eq";
    let json_filter = serde_json::to_string(raw_filter)?;
    let errors = [
        Filter::from_json_str(&json_filter).err(),
        Filter::from_json_slice(json_filter.as_bytes()).err(),
        Filter::from_json_value(serde_json::Value::String(raw_filter.to_owned())).err(),
    ];

    for error in errors {
        let error = error.ok_or_else(|| std::io::Error::other("expected invalid filter"))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
        assert!(matches!(
            error,
            ScimError::Filter(FilterError::Grammar { .. })
        ));
    }
    Ok(())
}

#[test]
fn filter_lexical_error_preserves_serde_source() -> Result<(), Box<dyn std::error::Error>> {
    let error = Filter::parse(r#"userName eq "\q""#)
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
    let filter = Filter::parse(r#"userName eq "sebas@example.com" and active eq true"#)?;
    let value = serde_json::to_value(&filter)?;

    assert_eq!(
        value,
        r#"userName eq "sebas@example.com" and active eq true"#
    );
    let roundtrip: Filter = serde_json::from_value(value)?;
    assert_eq!(roundtrip.to_string(), filter.to_string());
    Ok(())
}

#[test]
fn rejects_invalid_string_escapes() -> Result<(), Box<dyn std::error::Error>> {
    for input in [
        r#"userName eq "\q""#,
        r#"userName eq "\uGHIJ""#,
        "userName eq \"unterminated",
    ] {
        let error = Filter::parse(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}

#[test]
fn decodes_json_unicode_string_literals() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName eq "\uD800\uDC00""#)?;

    let Filter::Compare { value, .. } = filter else {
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
        assert!(Filter::parse(input).is_err(), "expected {input:?} to fail");
    }
}

#[test]
fn parses_schema_qualified_single_sub_attribute_path() -> Result<(), Box<dyn std::error::Error>> {
    let input = r#"urn:ietf:params:scim:schemas:extension:enterprise:2.0:User:manager.displayName eq "Ada""#;
    let filter = Filter::parse(input)?;

    let Filter::Compare { path, .. } = filter else {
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
            PatchPath::parse(input).is_err(),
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
        let error = Filter::parse(input)
            .err()
            .ok_or_else(|| std::io::Error::other(format!("expected {input:?} to fail")))?;
        assert_eq!(error.scim_type(), Some(ScimType::InvalidFilter));
    }
    Ok(())
}
