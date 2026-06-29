//! SCIM filter evaluation.

use time::{format_description::well_known::Rfc3339, OffsetDateTime};

use crate::v2::{
    schema::{validation::is_base64_or_base64url, AttributeType, SchemaAttribute},
    CompareOp, Filter, SchemaRegistry, ScimError, ScimPath, ScimValue,
};

/// Evaluates a filter against JSON.
pub fn evaluate_json(filter: &Filter, value: &serde_json::Value) -> Result<bool, ScimError> {
    EvaluationContext {
        registry: None,
        root: value,
        relative_attribute: None,
    }
    .evaluate(filter, value)
}

/// Evaluates a filter against JSON using schema metadata when available.
pub fn evaluate_json_with_registry(
    filter: &Filter,
    value: &serde_json::Value,
    registry: &SchemaRegistry,
) -> Result<bool, ScimError> {
    EvaluationContext {
        registry: Some(registry),
        root: value,
        relative_attribute: None,
    }
    .evaluate(filter, value)
}

pub(crate) fn evaluate_json_with_relative_attribute(
    filter: &Filter,
    value: &serde_json::Value,
    attribute: &SchemaAttribute,
) -> Result<bool, ScimError> {
    EvaluationContext {
        registry: None,
        root: value,
        relative_attribute: Some(attribute),
    }
    .evaluate(filter, value)
}

struct EvaluationContext<'a> {
    registry: Option<&'a SchemaRegistry>,
    root: &'a serde_json::Value,
    relative_attribute: Option<&'a SchemaAttribute>,
}

impl<'a> EvaluationContext<'a> {
    fn evaluate(&self, filter: &Filter, value: &serde_json::Value) -> Result<bool, ScimError> {
        match filter {
            Filter::Compare {
                path,
                op,
                value: expected,
            } => {
                let attribute = self.attribute_for_path(path)?;
                if let Some(attribute) = attribute {
                    validate_compare_filter_for_attribute(*op, expected, attribute, path)?;
                }
                let actual_values = values_at_path(value, path);
                for actual in actual_values {
                    if compare(actual, *op, expected, path, attribute)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Filter::Present { path } => {
                self.attribute_for_path(path)?;
                Ok(values_at_path(value, path).iter().any(is_present))
            }
            Filter::And(left, right) => {
                Ok(self.evaluate(left, value)? && self.evaluate(right, value)?)
            }
            Filter::Or(left, right) => {
                Ok(self.evaluate(left, value)? || self.evaluate(right, value)?)
            }
            Filter::Not(inner) => Ok(!self.evaluate(inner, value)?),
            Filter::ValuePath {
                path,
                filter,
                sub_attr,
            } => {
                let relative_attribute = self.attribute_for_value_path(path)?;
                if let Some(sub_attr) = sub_attr {
                    ensure_known_value_path_sub_attribute(relative_attribute, sub_attr)?;
                }
                let scoped_context = Self {
                    registry: self.registry,
                    root: self.root,
                    relative_attribute,
                };
                for candidate in values_at_path(value, path) {
                    if let serde_json::Value::Array(items) = candidate {
                        for item in items {
                            if scoped_context.evaluate(filter, item)? {
                                if let Some(sub_attr) = sub_attr {
                                    if values_at_components(item, &[sub_attr.to_owned()])
                                        .iter()
                                        .any(is_present)
                                    {
                                        return Ok(true);
                                    }
                                } else {
                                    return Ok(true);
                                }
                            }
                        }
                    }
                }
                Ok(false)
            }
        }
    }

    fn attribute_for_path(
        &self,
        path: &ScimPath,
    ) -> Result<Option<&'a SchemaAttribute>, ScimError> {
        if let Some(attribute) = self.relative_attribute {
            if let Some(attribute) = attribute_for_relative_path(attribute, path) {
                return Ok(Some(attribute));
            }
            if !path_is_extension(path) {
                return Err(unknown_filter_attribute(path));
            }
        }
        let Some(registry) = self.registry else {
            return Ok(None);
        };
        let Some(schemas) = self
            .root
            .get("schemas")
            .and_then(serde_json::Value::as_array)
        else {
            return Err(ScimError::invalid_filter(
                "registry-aware filter evaluation requires resource schemas",
            ));
        };
        let schemas = schemas
            .iter()
            .map(|schema| {
                schema.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                    ScimError::invalid_filter(
                        "registry-aware filter evaluation requires schemas entries to be strings",
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(schema) = registry.unknown_schema_id(&schemas) {
            return Err(ScimError::invalid_filter(format!(
                "unknown schema in resource schemas: {schema}"
            )));
        }
        registry
            .attribute_for_path(&schemas, path)
            .map(Some)
            .ok_or_else(|| unknown_filter_attribute(path))
    }

    fn attribute_for_value_path(
        &self,
        path: &ScimPath,
    ) -> Result<Option<&'a SchemaAttribute>, ScimError> {
        let Some(attribute) = self.attribute_for_path(path)? else {
            return Ok(None);
        };
        if !attribute.multi_valued || attribute.attribute_type != AttributeType::Complex {
            return Err(ScimError::invalid_filter(format!(
                "value-path filter requires a multi-valued complex attribute: {path}"
            )));
        }
        Ok(Some(attribute))
    }
}

fn path_is_extension(path: &ScimPath) -> bool {
    path.json_components()
        .first()
        .is_some_and(|component| component.starts_with("urn:"))
}

fn attribute_for_relative_path<'a>(
    attribute: &'a SchemaAttribute,
    path: &ScimPath,
) -> Option<&'a SchemaAttribute> {
    let components = path.json_components();
    if components
        .first()
        .is_some_and(|component| component.starts_with("urn:"))
    {
        return None;
    }
    find_sub_attribute(attribute, &components)
}

fn ensure_known_value_path_sub_attribute(
    attribute: Option<&SchemaAttribute>,
    sub_attr: &str,
) -> Result<(), ScimError> {
    let Some(attribute) = attribute else {
        return Ok(());
    };
    let path = ScimPath::parse(sub_attr)?;
    if attribute_for_relative_path(attribute, &path).is_none() {
        return Err(unknown_filter_attribute(&path));
    }
    Ok(())
}

fn unknown_filter_attribute(path: &ScimPath) -> ScimError {
    ScimError::invalid_filter(format!("unknown filter attribute: {path}"))
}

fn find_sub_attribute<'a>(
    attribute: &'a SchemaAttribute,
    components: &[String],
) -> Option<&'a SchemaAttribute> {
    let Some((first, rest)) = components.split_first() else {
        return Some(attribute);
    };
    let attribute = attribute
        .sub_attributes
        .iter()
        .find(|candidate| candidate.name == *first)?;
    find_sub_attribute(attribute, rest)
}

pub(crate) fn values_at_path<'a>(
    value: &'a serde_json::Value,
    path: &ScimPath,
) -> Vec<&'a serde_json::Value> {
    values_at_components(value, &path.json_components())
}

pub(crate) fn values_at_components<'a>(
    value: &'a serde_json::Value,
    components: &[String],
) -> Vec<&'a serde_json::Value> {
    if components.is_empty() {
        return vec![value];
    }

    match value {
        serde_json::Value::Object(map) => map
            .get(&components[0])
            .map(|next| values_at_components(next, &components[1..]))
            .unwrap_or_default(),
        serde_json::Value::Array(values) => values
            .iter()
            .flat_map(|item| values_at_components(item, components))
            .collect(),
        serde_json::Value::Null
        | serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::String(_) => Vec::new(),
    }
}

fn is_present(value: &&serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null => false,
        serde_json::Value::Array(values) => !values.is_empty(),
        serde_json::Value::Object(values) => !values.is_empty(),
        serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::String(_) => true,
    }
}

fn compare(
    actual: &serde_json::Value,
    op: CompareOp,
    expected: &ScimValue,
    path: &ScimPath,
    attribute: Option<&SchemaAttribute>,
) -> Result<bool, ScimError> {
    if let Some(attribute) = attribute {
        validate_operator_for_attribute(op, attribute, path)?;
    }

    if let Some(actual_value) = ScimValue::from_json(actual) {
        if attribute.is_some_and(|attribute| attribute.attribute_type == AttributeType::DateTime) {
            return compare_datetime(&actual_value, op, expected);
        }
        let case_exact = attribute
            .map(|attribute| attribute.case_exact)
            .unwrap_or_else(|| fallback_case_exact_path(path));
        match op {
            CompareOp::Eq => Ok(eq_value(&actual_value, expected, case_exact)),
            CompareOp::Ne => Ok(!eq_value(&actual_value, expected, case_exact)),
            CompareOp::Co => Ok(string_pair(&actual_value, expected).is_some_and(
                |(left, right)| compare_strings(left, CompareOp::Co, right, case_exact),
            )),
            CompareOp::Sw => Ok(string_pair(&actual_value, expected).is_some_and(
                |(left, right)| compare_strings(left, CompareOp::Sw, right, case_exact),
            )),
            CompareOp::Ew => Ok(string_pair(&actual_value, expected).is_some_and(
                |(left, right)| compare_strings(left, CompareOp::Ew, right, case_exact),
            )),
            CompareOp::Gt => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Gt,
            )),
            CompareOp::Ge => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Ge,
            )),
            CompareOp::Lt => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Lt,
            )),
            CompareOp::Le => Ok(ord_value(
                &actual_value,
                expected,
                case_exact,
                CompareOp::Le,
            )),
        }
    } else if let serde_json::Value::Array(values) = actual {
        for value in values {
            if compare(value, op, expected, path, attribute)? {
                return Ok(true);
            }
        }
        Ok(false)
    } else {
        Ok(false)
    }
}

fn validate_operator_for_attribute(
    op: CompareOp,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    match op {
        CompareOp::Eq | CompareOp::Ne => {
            if attribute.attribute_type == AttributeType::Complex {
                return Err(invalid_operator_for_attribute(op, attribute, path));
            }
        }
        CompareOp::Co | CompareOp::Sw | CompareOp::Ew => {
            if !matches!(
                attribute.attribute_type,
                AttributeType::String | AttributeType::Binary | AttributeType::Reference
            ) {
                return Err(invalid_operator_for_attribute(op, attribute, path));
            }
        }
        CompareOp::Gt | CompareOp::Ge | CompareOp::Lt | CompareOp::Le => {
            if !matches!(
                attribute.attribute_type,
                AttributeType::String
                    | AttributeType::Decimal
                    | AttributeType::Integer
                    | AttributeType::DateTime
            ) {
                return Err(invalid_operator_for_attribute(op, attribute, path));
            }
        }
    }
    Ok(())
}

fn validate_compare_filter_for_attribute(
    op: CompareOp,
    expected: &ScimValue,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    validate_operator_for_attribute(op, attribute, path)?;
    validate_literal_for_attribute(op, expected, attribute, path)
}

fn validate_literal_for_attribute(
    op: CompareOp,
    expected: &ScimValue,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> Result<(), ScimError> {
    if matches!(expected, ScimValue::Null) {
        if matches!(op, CompareOp::Eq | CompareOp::Ne) {
            return Ok(());
        }
        return Err(invalid_literal_for_attribute(expected, attribute, path));
    }

    match attribute.attribute_type {
        AttributeType::String | AttributeType::Reference => {
            if matches!(expected, ScimValue::String(_)) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Binary => {
            let ScimValue::String(value) = expected else {
                return Err(invalid_literal_for_attribute(expected, attribute, path));
            };
            if is_base64_or_base64url(value) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Boolean => {
            if matches!(expected, ScimValue::Bool(_)) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Decimal => {
            if matches!(expected, ScimValue::Number(value) if value.is_finite()) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::Integer => {
            if matches!(expected, ScimValue::Number(value) if is_integer_literal(*value)) {
                Ok(())
            } else {
                Err(invalid_literal_for_attribute(expected, attribute, path))
            }
        }
        AttributeType::DateTime => {
            let ScimValue::String(value) = expected else {
                return Err(invalid_literal_for_attribute(expected, attribute, path));
            };
            parse_filter_datetime(value).map(|_| ())
        }
        AttributeType::Complex => Ok(()),
    }
}

fn is_integer_literal(value: f64) -> bool {
    value.is_finite() && value.fract().abs() < f64::EPSILON
}

fn invalid_operator_for_attribute(
    op: CompareOp,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> ScimError {
    ScimError::invalid_filter(format!(
        "operator {op} is not valid for {} attribute {}",
        attribute_type_name(attribute.attribute_type),
        path
    ))
}

fn invalid_literal_for_attribute(
    expected: &ScimValue,
    attribute: &SchemaAttribute,
    path: &ScimPath,
) -> ScimError {
    ScimError::invalid_filter(format!(
        "literal {expected} is not valid for {} attribute {}",
        attribute_type_name(attribute.attribute_type),
        path
    ))
}

fn attribute_type_name(attribute_type: AttributeType) -> &'static str {
    match attribute_type {
        AttributeType::String => "string",
        AttributeType::Boolean => "boolean",
        AttributeType::Decimal => "decimal",
        AttributeType::Integer => "integer",
        AttributeType::DateTime => "dateTime",
        AttributeType::Binary => "binary",
        AttributeType::Reference => "reference",
        AttributeType::Complex => "complex",
    }
}

fn eq_value(left: &ScimValue, right: &ScimValue, case_exact: bool) -> bool {
    match (left, right) {
        (ScimValue::String(left), ScimValue::String(right)) => {
            compare_strings(left, CompareOp::Eq, right, case_exact)
        }
        (ScimValue::Bool(left), ScimValue::Bool(right)) => left == right,
        (ScimValue::Number(left), ScimValue::Number(right)) => {
            (*left - *right).abs() < f64::EPSILON
        }
        (ScimValue::Null, ScimValue::Null) => true,
        _ => false,
    }
}

fn string_pair<'a>(left: &'a ScimValue, right: &'a ScimValue) -> Option<(&'a str, &'a str)> {
    match (left, right) {
        (ScimValue::String(left), ScimValue::String(right)) => Some((left, right)),
        _ => None,
    }
}

fn ord_value(left: &ScimValue, right: &ScimValue, case_exact: bool, op: CompareOp) -> bool {
    match (left, right) {
        (ScimValue::Number(left), ScimValue::Number(right)) => match op {
            CompareOp::Gt => left > right,
            CompareOp::Ge => left >= right,
            CompareOp::Lt => left < right,
            CompareOp::Le => left <= right,
            CompareOp::Eq | CompareOp::Ne | CompareOp::Co | CompareOp::Sw | CompareOp::Ew => false,
        },
        (ScimValue::String(left), ScimValue::String(right)) => {
            compare_strings(left, op, right, case_exact)
        }
        _ => false,
    }
}

fn compare_datetime(left: &ScimValue, op: CompareOp, right: &ScimValue) -> Result<bool, ScimError> {
    let ScimValue::String(left) = left else {
        return Err(ScimError::invalid_value(
            "resource dateTime attribute must be a string",
        ));
    };
    let ScimValue::String(right) = right else {
        return Err(ScimError::invalid_filter(
            "dateTime filter comparisons require a string literal",
        ));
    };
    let left = parse_resource_datetime(left)?;
    let right = parse_filter_datetime(right)?;
    let matches = match op {
        CompareOp::Eq => left == right,
        CompareOp::Ne => left != right,
        CompareOp::Gt => left > right,
        CompareOp::Ge => left >= right,
        CompareOp::Lt => left < right,
        CompareOp::Le => left <= right,
        CompareOp::Co | CompareOp::Sw | CompareOp::Ew => false,
    };
    Ok(matches)
}

fn parse_resource_datetime(value: &str) -> Result<OffsetDateTime, ScimError> {
    OffsetDateTime::parse(value, &Rfc3339)
        .map_err(|error| ScimError::invalid_value(format!("invalid resource dateTime: {error}")))
}

fn parse_filter_datetime(value: &str) -> Result<OffsetDateTime, ScimError> {
    OffsetDateTime::parse(value, &Rfc3339)
        .map_err(|error| ScimError::invalid_filter(format!("invalid filter dateTime: {error}")))
}

fn compare_strings(left: &str, op: CompareOp, right: &str, case_exact: bool) -> bool {
    if !case_exact {
        return compare_strings(
            &left.to_ascii_lowercase(),
            op,
            &right.to_ascii_lowercase(),
            true,
        );
    }

    match op {
        CompareOp::Eq => left == right,
        CompareOp::Ne => left != right,
        CompareOp::Co => left.contains(right),
        CompareOp::Sw => left.starts_with(right),
        CompareOp::Ew => left.ends_with(right),
        CompareOp::Gt => left > right,
        CompareOp::Ge => left >= right,
        CompareOp::Lt => left < right,
        CompareOp::Le => left <= right,
    }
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
