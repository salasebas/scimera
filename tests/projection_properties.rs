use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use scimera::v2::{
    error::{PathBoundary, PathError, ProjectionError, ProjectionSelector},
    ListQuery, Projection, ScimError, ScimLimits, ScimPath, ScimType,
};

fn projection_path() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just("userName"),
        Just("displayName"),
        Just("name.givenName"),
        Just("emails.value"),
        Just("groups"),
    ]
}

fn path_list() -> impl Strategy<Value = Vec<&'static str>> {
    prop::collection::vec(projection_path(), 0..8)
}

fn comma_list_with_empty_entries(paths: &[&str]) -> String {
    let mut parts = Vec::with_capacity(paths.len() + 4);
    parts.push(String::new());
    for path in paths {
        parts.push(format!(" \t{path} "));
        parts.push(String::new());
    }
    parts.push(" ".to_owned());
    parts.join(",")
}

fn expected_paths(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn to_test_error(error: impl std::fmt::Display) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn projection_ignores_empty_entries_and_trims_whitespace(paths in path_list()) {
        let input = comma_list_with_empty_entries(&paths);
        let projection = Projection::from_query(Some(&input), None).map_err(to_test_error)?;

        prop_assert_eq!(projection.attributes(), expected_paths(&paths));
    }

    #[test]
    fn list_query_uses_projection_list_parsing_for_attributes(paths in path_list()) {
        let input = comma_list_with_empty_entries(&paths);
        let query = ListQuery::from_pairs_with_limits(
            [("attributes", input.as_str())],
            ScimLimits::default(),
        )
        .map_err(to_test_error)?;

        prop_assert_eq!(query.attributes, expected_paths(&paths));
    }

    #[test]
    fn list_query_uses_projection_list_parsing_for_excluded_attributes(paths in path_list()) {
        let input = comma_list_with_empty_entries(&paths);
        let query = ListQuery::from_pairs_with_limits(
            [("excludedAttributes", input.as_str())],
            ScimLimits::default(),
        )
        .map_err(to_test_error)?;

        prop_assert_eq!(query.excluded_attributes, expected_paths(&paths));
    }
}

#[test]
fn projection_enforces_default_path_limit() -> Result<(), Box<dyn std::error::Error>> {
    let input = (0..=ScimLimits::default().max_projection_paths)
        .map(|index| format!("attr{index}"))
        .collect::<Vec<_>>()
        .join(",");
    let error = Projection::from_query(Some(&input), None)
        .err()
        .ok_or_else(|| std::io::Error::other("expected projection path limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn projection_with_limits_enforces_configured_path_limit() -> Result<(), Box<dyn std::error::Error>>
{
    let limits = ScimLimits {
        max_projection_paths: 1,
        ..ScimLimits::default()
    };
    let error = Projection::from_query_with_limits(Some("userName,emails"), None, limits)
        .err()
        .ok_or_else(|| std::io::Error::other("expected configured projection path limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn projection_rejects_invalid_attribute_path() -> Result<(), Box<dyn std::error::Error>> {
    let error = Projection::from_query(Some("name.family.given"), None)
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid projection path error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    assert!(matches!(
        error,
        ScimError::Projection(ProjectionError::Path {
            selector: ProjectionSelector::Attributes,
            index: 0,
            source: PathError::UnsupportedNesting {
                boundary: PathBoundary::Attributes,
                actual: 3,
                maximum: 2,
            },
        })
    ));
    Ok(())
}

#[test]
fn list_query_enforces_configured_projection_path_limit() -> Result<(), Box<dyn std::error::Error>>
{
    let limits = ScimLimits {
        max_projection_paths: 2,
        ..ScimLimits::default()
    };
    let error =
        ListQuery::from_pairs_with_limits([("attributes", "userName,emails,groups")], limits)
            .err()
            .ok_or_else(|| std::io::Error::other("expected list query projection limit error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::TooMany));
    Ok(())
}

#[test]
fn strict_projection_rejects_non_empty_attributes_and_excluded_attributes(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Projection::from_query_strict(Some(" userName "), Some(" emails.value "))
        .err()
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn strict_projection_with_limits_rejects_non_empty_both_lists(
) -> Result<(), Box<dyn std::error::Error>> {
    let error = Projection::from_query_strict_with_limits(
        Some(" userName "),
        Some(" emails.value "),
        ScimLimits::default(),
    )
    .err()
    .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}

#[test]
fn scim_path_from_str_accepts_valid_path() -> Result<(), Box<dyn std::error::Error>> {
    let path = "emails.value".parse::<ScimPath>()?;

    assert_eq!(path.as_str(), "emails.value");
    Ok(())
}

#[test]
fn scim_path_from_str_rejects_invalid_path() -> Result<(), Box<dyn std::error::Error>> {
    let error = "emails.value.type"
        .parse::<ScimPath>()
        .err()
        .ok_or_else(|| std::io::Error::other("expected invalid SCIM path error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidPath));
    Ok(())
}

#[test]
fn list_query_strict_projection_rejects_non_empty_both_lists(
) -> Result<(), Box<dyn std::error::Error>> {
    let query = ListQuery::from_pairs_with_limits(
        [
            ("attributes", " userName ,, displayName "),
            ("excludedAttributes", " emails.value "),
        ],
        ScimLimits::default(),
    )?;
    let error = query
        .validate_strict_projection()
        .err()
        .ok_or_else(|| std::io::Error::other("expected strict projection error"))?;

    assert_eq!(error.scim_type(), Some(ScimType::InvalidValue));
    Ok(())
}
