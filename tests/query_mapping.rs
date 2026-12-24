use scimera::v2::{Filter, QueryFieldMapping, QueryOperator, ScimValue};

#[test]
fn maps_user_name_eq_to_caller_field() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName eq "User-A@example.com""#)?;
    let mappings = [QueryFieldMapping::new("userName", "email")?
        .ascii_lowercase_values()
        .require_non_empty_string()];

    let mapped = filter
        .compile_mapped_filter(&mappings)?
        .ok_or("expected mapped filter")?;

    assert_eq!(mapped.field, "email");
    assert_eq!(mapped.operator, QueryOperator::Eq);
    assert_eq!(
        mapped.value,
        ScimValue::String("user-a@example.com".to_owned())
    );
    Ok(())
}

#[test]
fn maps_attribute_names_case_insensitively() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"USERNAME eq "User-A@example.com""#)?;
    let mappings = [QueryFieldMapping::new("userName", "email")?];

    let mapped = filter
        .compile_mapped_filter(&mappings)?
        .ok_or("expected mapped filter")?;

    assert_eq!(mapped.field, "email");
    assert_eq!(mapped.operator, QueryOperator::Eq);
    assert_eq!(
        mapped.value,
        ScimValue::String("User-A@example.com".to_owned())
    );
    Ok(())
}

#[test]
fn unsupported_operator_does_not_map() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName co "user""#)?;
    let mappings = [QueryFieldMapping::new("userName", "email")?];

    assert!(filter.compile_mapped_filter(&mappings)?.is_none());
    Ok(())
}

#[test]
fn unsupported_attribute_does_not_map() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"displayName eq "Ada Lovelace""#)?;
    let mappings = [QueryFieldMapping::new("userName", "email")?];

    assert!(filter.compile_mapped_filter(&mappings)?.is_none());
    Ok(())
}

#[test]
fn bare_multi_valued_path_does_not_use_the_value_mapping() -> Result<(), Box<dyn std::error::Error>>
{
    let filter = Filter::parse(r#"emails co "example.com""#)?;
    let mappings =
        [QueryFieldMapping::new("emails.value", "email")?.operators([QueryOperator::Contains])];

    assert!(filter.compile_mapped_filter(&mappings)?.is_none());
    Ok(())
}

#[test]
fn logical_filter_does_not_map_to_single_field() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName eq "ada@example.com" and active eq true"#)?;
    let mappings = [QueryFieldMapping::new("userName", "email")?];

    assert!(filter.compile_mapped_filter(&mappings)?.is_none());
    Ok(())
}

#[test]
fn rejects_empty_string_when_mapping_requires_value() -> Result<(), Box<dyn std::error::Error>> {
    let filter = Filter::parse(r#"userName eq """#)?;
    let mappings = [QueryFieldMapping::new("userName", "email")?.require_non_empty_string()];

    assert!(filter.compile_mapped_filter(&mappings).is_err());
    Ok(())
}

#[test]
fn maps_extension_attribute_to_caller_field() -> Result<(), Box<dyn std::error::Error>> {
    let path = "urn:example:params:scim:schemas:extension:directory:2.0:User:employeeNumber";
    let filter = Filter::parse(
        "urn:example:params:scim:schemas:extension:directory:2.0:User:EMPLOYEENUMBER eq \"E-123\"",
    )?;
    let mappings = [QueryFieldMapping::new(path, "employee_number")?];

    let mapped = filter
        .compile_mapped_filter(&mappings)?
        .ok_or("expected mapped filter")?;

    assert_eq!(mapped.field, "employee_number");
    assert_eq!(mapped.value, ScimValue::String("E-123".to_owned()));
    Ok(())
}
