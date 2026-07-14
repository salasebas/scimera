//! SCIM sorting.

use std::cmp::Ordering;

use time::{format_description::well_known::Rfc3339, OffsetDateTime};

use crate::v2::{
    error::{JsonValueKind, PathBoundary, PathError, SearchError},
    schema::{AttributeType, SchemaAttribute},
    SchemaRegistry, ScimError, ScimPath,
};

/// SCIM sort order.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    /// Ascending sort.
    Ascending,
    /// Descending sort.
    Descending,
}

/// Parsed SCIM sorting directive.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct SortSpec {
    path: ScimPath,
    order: SortOrder,
}

impl SortSpec {
    /// Creates a sorting directive.
    pub fn new(sort_by: impl AsRef<str>, order: SortOrder) -> Result<Self, ScimError> {
        let raw = sort_by.as_ref().trim();
        validate_sort_path(raw)?;
        Ok(Self {
            path: ScimPath::parse_at_boundary(raw, PathBoundary::Sort)
                .map_err(|source| ScimError::from(SearchError::SortPath { source }))?,
            order,
        })
    }

    /// Builds a sorting directive from request options.
    pub fn from_options(
        sort_by: Option<&str>,
        sort_order: Option<SortOrder>,
    ) -> Result<Option<Self>, ScimError> {
        let Some(sort_by) = sort_by else {
            return Ok(None);
        };
        Self::new(sort_by, sort_order.unwrap_or(SortOrder::Ascending)).map(Some)
    }

    /// Returns the sort path.
    #[must_use]
    pub const fn path(&self) -> &ScimPath {
        &self.path
    }

    /// Returns the sort order.
    #[must_use]
    pub const fn order(&self) -> SortOrder {
        self.order
    }

    /// Sorts JSON resources using schema-free SCIM sorting semantics.
    pub fn sort_json_values(&self, resources: &mut [serde_json::Value]) -> Result<(), ScimError> {
        sort_json_values(resources, self)
    }

    /// Sorts JSON resources using registry metadata for type and `caseExact`.
    pub fn sort_json_values_with_registry(
        &self,
        resources: &mut [serde_json::Value],
        registry: &SchemaRegistry,
    ) -> Result<(), ScimError> {
        sort_json_values_with_registry(resources, self, registry)
    }
}

/// Sorts JSON resources using schema-free SCIM sorting semantics.
pub fn sort_json_values(
    resources: &mut [serde_json::Value],
    spec: &SortSpec,
) -> Result<(), ScimError> {
    sort_json_values_inner(resources, spec, None)
}

/// Sorts JSON resources using registry metadata for type and `caseExact`.
pub fn sort_json_values_with_registry(
    resources: &mut [serde_json::Value],
    spec: &SortSpec,
    registry: &SchemaRegistry,
) -> Result<(), ScimError> {
    sort_json_values_inner(resources, spec, Some(registry))
}

fn sort_json_values_inner(
    resources: &mut [serde_json::Value],
    spec: &SortSpec,
    registry: Option<&SchemaRegistry>,
) -> Result<(), ScimError> {
    let keys = resources
        .iter()
        .map(|resource| sort_key(resource, spec, registry))
        .collect::<Result<Vec<_>, _>>()?;
    validate_consistent_key_types(&keys, spec)?;

    let mut decorated = resources
        .iter_mut()
        .zip(keys)
        .map(|(resource, key)| (key, std::mem::take(resource)))
        .collect::<Vec<_>>();
    decorated.sort_by(|left, right| compare_keys(&left.0, &right.0, spec.order));

    for (resource, (_, sorted)) in resources.iter_mut().zip(decorated) {
        *resource = sorted;
    }
    Ok(())
}

fn validate_sort_path(path: &str) -> Result<(), ScimError> {
    if path.is_empty() {
        return Err(SearchError::SortPath {
            source: PathError::Empty,
        }
        .into());
    }
    if path.contains('[') || path.contains(']') || path.chars().any(char::is_whitespace) {
        return Err(SearchError::SortPath {
            source: PathError::Malformed {
                diagnostic: "sortBy must be a simple attribute path".to_owned(),
            },
        }
        .into());
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
enum SortKey {
    Missing,
    Bool(bool),
    Number(f64),
    String(String),
    DateTime(OffsetDateTime),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum SortKeyKind {
    Bool,
    Number,
    String,
    DateTime,
}

impl SortKey {
    fn kind(&self) -> Option<SortKeyKind> {
        match self {
            Self::Missing => None,
            Self::Bool(_) => Some(SortKeyKind::Bool),
            Self::Number(_) => Some(SortKeyKind::Number),
            Self::String(_) => Some(SortKeyKind::String),
            Self::DateTime(_) => Some(SortKeyKind::DateTime),
        }
    }
}

fn sort_key(
    resource: &serde_json::Value,
    spec: &SortSpec,
    registry: Option<&SchemaRegistry>,
) -> Result<SortKey, ScimError> {
    let attribute = match registry {
        Some(registry) => Some(attribute_for_resource_path(resource, spec, registry)?),
        None => None,
    };
    let value = sort_value(resource, spec)?;
    sort_key_from_value(value, attribute, spec)
}

fn attribute_for_resource_path<'a>(
    resource: &serde_json::Value,
    spec: &SortSpec,
    registry: &'a SchemaRegistry,
) -> Result<&'a SchemaAttribute, ScimError> {
    let schemas = resource_schemas_for_sort(resource, registry)?;
    registry
        .attribute_for_path(&schemas, &spec.path)
        .ok_or_else(|| {
            ScimError::from(SearchError::UnknownSortAttribute {
                path: spec.path.to_string(),
            })
        })
}

fn resource_schemas_for_sort(
    resource: &serde_json::Value,
    registry: &SchemaRegistry,
) -> Result<Vec<String>, ScimError> {
    let schemas = resource
        .get("schemas")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| ScimError::from(SearchError::MissingResourceSchemas))?;
    let schemas = schemas
        .iter()
        .map(|schema| {
            schema.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                ScimError::from(SearchError::ResourceFault {
                    diagnostic: "resource schemas entry is not a string".to_owned(),
                })
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(schema) = registry.unknown_schema_id(&schemas) {
        return Err(SearchError::ResourceFault {
            diagnostic: format!("resource references unknown schema {schema}"),
        }
        .into());
    }
    Ok(schemas)
}

fn sort_value<'a>(
    resource: &'a serde_json::Value,
    spec: &SortSpec,
) -> Result<Option<&'a serde_json::Value>, ScimError> {
    let components = spec.path.json_components();
    let (base_components, rest_components) = base_and_rest_components(&components)?;
    let Some(base_value) = value_at_exact_components(resource, base_components) else {
        return Ok(None);
    };

    if let serde_json::Value::Array(values) = base_value {
        let Some(selected) = primary_or_first(values) else {
            return Ok(None);
        };
        if rest_components.is_empty() {
            return Ok(Some(selected));
        }
        return Ok(value_at_exact_components(selected, rest_components));
    }

    if rest_components.is_empty() {
        Ok(Some(base_value))
    } else {
        Ok(value_at_exact_components(base_value, rest_components))
    }
}

fn base_and_rest_components(components: &[String]) -> Result<(&[String], &[String]), ScimError> {
    let Some(first) = components.first() else {
        return Err(SearchError::SortPath {
            source: PathError::Empty,
        }
        .into());
    };
    if first.starts_with("urn:") {
        if components.len() < 2 {
            return Err(SearchError::SortPath {
                source: PathError::SchemaPrefix {
                    boundary: PathBoundary::Sort,
                },
            }
            .into());
        }
        Ok((&components[..2], &components[2..]))
    } else {
        Ok((&components[..1], &components[1..]))
    }
}

fn value_at_exact_components<'a>(
    value: &'a serde_json::Value,
    components: &[String],
) -> Option<&'a serde_json::Value> {
    let mut current = value;
    for component in components {
        let serde_json::Value::Object(map) = current else {
            return None;
        };
        current = map.get(component)?;
    }
    Some(current)
}

fn primary_or_first(values: &[serde_json::Value]) -> Option<&serde_json::Value> {
    values
        .iter()
        .find(|value| value.get("primary").and_then(serde_json::Value::as_bool) == Some(true))
        .or_else(|| values.first())
}

fn sort_key_from_value(
    value: Option<&serde_json::Value>,
    attribute: Option<&SchemaAttribute>,
    spec: &SortSpec,
) -> Result<SortKey, ScimError> {
    let Some(value) = value else {
        return Ok(SortKey::Missing);
    };
    if value.is_null() {
        return Ok(SortKey::Missing);
    }
    match attribute.map(|attribute| attribute.attribute_type) {
        Some(AttributeType::String | AttributeType::Binary | AttributeType::Reference) => {
            string_sort_key(
                value,
                attribute.is_some_and(|attribute| attribute.case_exact),
                spec,
            )
        }
        Some(AttributeType::Boolean) => bool_sort_key(value, spec),
        Some(AttributeType::Decimal | AttributeType::Integer) => number_sort_key(value, spec),
        Some(AttributeType::DateTime) => datetime_sort_key(value, spec),
        Some(AttributeType::Complex) => Err(SearchError::InvalidValue {
            field: "sortBy".to_owned(),
        }
        .into()),
        None => inferred_sort_key(value, spec),
    }
}

fn inferred_sort_key(value: &serde_json::Value, spec: &SortSpec) -> Result<SortKey, ScimError> {
    match value {
        serde_json::Value::Null => Ok(SortKey::Missing),
        serde_json::Value::Bool(_) => bool_sort_key(value, spec),
        serde_json::Value::Number(_) => number_sort_key(value, spec),
        serde_json::Value::String(_) => {
            string_sort_key(value, fallback_case_exact_path(&spec.path), spec)
        }
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
            Err(sort_value_type_error(value, spec, "scalar"))
        }
    }
}

fn bool_sort_key(value: &serde_json::Value, spec: &SortSpec) -> Result<SortKey, ScimError> {
    value
        .as_bool()
        .map(SortKey::Bool)
        .ok_or_else(|| sort_value_type_error(value, spec, "boolean"))
}

fn number_sort_key(value: &serde_json::Value, spec: &SortSpec) -> Result<SortKey, ScimError> {
    value
        .as_f64()
        .map(SortKey::Number)
        .ok_or_else(|| sort_value_type_error(value, spec, "number"))
}

fn string_sort_key(
    value: &serde_json::Value,
    case_exact: bool,
    spec: &SortSpec,
) -> Result<SortKey, ScimError> {
    let value = value
        .as_str()
        .ok_or_else(|| sort_value_type_error(value, spec, "string"))?;
    if case_exact {
        Ok(SortKey::String(value.to_owned()))
    } else {
        Ok(SortKey::String(value.to_lowercase()))
    }
}

fn datetime_sort_key(value: &serde_json::Value, spec: &SortSpec) -> Result<SortKey, ScimError> {
    let value = value
        .as_str()
        .ok_or_else(|| sort_value_type_error(value, spec, "dateTime string"))?;
    OffsetDateTime::parse(value, &Rfc3339)
        .map(SortKey::DateTime)
        .map_err(|source| {
            ScimError::from(SearchError::ResourceDateTime {
                path: spec.path.to_string(),
                source,
            })
        })
}

fn sort_value_type_error(
    value: &serde_json::Value,
    spec: &SortSpec,
    expected: &'static str,
) -> ScimError {
    SearchError::SortValueType {
        path: spec.path.to_string(),
        expected,
        actual: JsonValueKind::of(value),
    }
    .into()
}

fn fallback_case_exact_path(path: &ScimPath) -> bool {
    let components = path.json_components();
    match components.as_slice() {
        [attribute] if matches!(attribute.as_str(), "id" | "externalId" | "meta") => true,
        [attribute, ..] if attribute == "meta" => true,
        [attribute] if attribute == "displayName" => true,
        [attribute, sub_attribute] if attribute == "groups" && sub_attribute == "value" => true,
        [_, attribute, sub_attribute] if attribute == "manager" && sub_attribute == "value" => true,
        _ => false,
    }
}

fn validate_consistent_key_types(keys: &[SortKey], spec: &SortSpec) -> Result<(), ScimError> {
    let mut expected = None;
    for key in keys {
        let Some(kind) = key.kind() else {
            continue;
        };
        match expected {
            None => expected = Some(kind),
            Some(expected) if expected == kind => {}
            Some(_) => {
                return Err(SearchError::ResourceFault {
                    diagnostic: format!(
                        "sort path {} resolved to inconsistent scalar types",
                        spec.path
                    ),
                }
                .into());
            }
        }
    }
    Ok(())
}

fn compare_keys(left: &SortKey, right: &SortKey, order: SortOrder) -> Ordering {
    match (left, right) {
        (SortKey::Missing, SortKey::Missing) => Ordering::Equal,
        (SortKey::Missing, _) => missing_ordering(order),
        (_, SortKey::Missing) => missing_ordering(order).reverse(),
        _ => {
            let ordering = compare_present_keys(left, right);
            match order {
                SortOrder::Ascending => ordering,
                SortOrder::Descending => ordering.reverse(),
            }
        }
    }
}

fn missing_ordering(order: SortOrder) -> Ordering {
    match order {
        SortOrder::Ascending => Ordering::Greater,
        SortOrder::Descending => Ordering::Less,
    }
}

fn compare_present_keys(left: &SortKey, right: &SortKey) -> Ordering {
    match (left, right) {
        (SortKey::Bool(left), SortKey::Bool(right)) => left.cmp(right),
        (SortKey::Number(left), SortKey::Number(right)) => {
            left.partial_cmp(right).unwrap_or(Ordering::Equal)
        }
        (SortKey::String(left), SortKey::String(right)) => left.cmp(right),
        (SortKey::DateTime(left), SortKey::DateTime(right)) => left.cmp(right),
        _ => Ordering::Equal,
    }
}
