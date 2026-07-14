use scim_rs::v2::{
    error::{FilterError, PathBoundary, PathError},
    CompareOp, Filter, MaybeFilter, PatchPath, QueryExpr, ScimError, ScimType, ScimValue,
};

#[test]
fn parses_and_compiles_filter() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName co "@example.com" and active eq true"#)?;
    let query = filter.compile_to_query_expr()?;

    assert!(matches!(query, QueryExpr::And(_, _)));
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
            | QueryExpr::And(_, _)
            | QueryExpr::Or(_, _)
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
    let QueryExpr::Or(left, right) = *inner else {
        return Err(std::io::Error::other("expected or query").into());
    };

    assert!(matches!(*left, QueryExpr::Present { .. }));
    assert!(matches!(*right, QueryExpr::Eq { .. }));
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
    assert!(matches!(*filter, QueryExpr::And(_, _)));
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
    assert!(matches!(*filter, QueryExpr::And(_, _)));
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
    let limits = scim_rs::v2::ScimLimits {
        max_filter_depth: 1,
        ..scim_rs::v2::ScimLimits::default()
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

#[test]
fn rejects_too_deep_logical_chain() {
    let limits = scim_rs::v2::ScimLimits {
        max_filter_depth: 4,
        ..scim_rs::v2::ScimLimits::default()
    };
    let input = "a pr and a pr and a pr and a pr and a pr";

    assert!(Filter::parse_with_limits(input, limits).is_err());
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
