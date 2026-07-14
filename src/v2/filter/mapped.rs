//! Mapping SCIM filters to caller-owned query fields.

use crate::v2::{
    error::{FilterError, JsonValueKind},
    CompareOp, Filter, ScimError, ScimPath, ScimValue,
};

/// Neutral query operator for a mapped field filter.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum QueryOperator {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Contains.
    Contains,
    /// Starts with.
    StartsWith,
    /// Ends with.
    EndsWith,
    /// Greater than.
    GreaterThan,
    /// Greater than or equal.
    GreaterOrEqual,
    /// Less than.
    LessThan,
    /// Less than or equal.
    LessOrEqual,
}

impl QueryOperator {
    /// Converts a SCIM comparison operator into a mapped query operator.
    #[must_use]
    pub const fn from_compare_op(operator: CompareOp) -> Self {
        match operator {
            CompareOp::Eq => Self::Eq,
            CompareOp::Ne => Self::Ne,
            CompareOp::Co => Self::Contains,
            CompareOp::Sw => Self::StartsWith,
            CompareOp::Ew => Self::EndsWith,
            CompareOp::Gt => Self::GreaterThan,
            CompareOp::Ge => Self::GreaterOrEqual,
            CompareOp::Lt => Self::LessThan,
            CompareOp::Le => Self::LessOrEqual,
        }
    }
}

/// Value transform applied when a mapped filter is produced.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum QueryValueTransform {
    /// Preserve the SCIM filter value exactly.
    None,
    /// Lowercase string values with ASCII lowercase rules.
    AsciiLowercase,
}

/// A caller-provided mapping from a SCIM path to an application query field.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryFieldMapping {
    scim_path: ScimPath,
    field: String,
    operators: Vec<QueryOperator>,
    value_transform: QueryValueTransform,
    require_non_empty_string: bool,
}

impl QueryFieldMapping {
    /// Creates a mapping that supports equality only.
    pub fn new(scim_path: impl AsRef<str>, field: impl Into<String>) -> Result<Self, ScimError> {
        Ok(Self {
            scim_path: ScimPath::parse(scim_path.as_ref())?,
            field: field.into(),
            operators: vec![QueryOperator::Eq],
            value_transform: QueryValueTransform::None,
            require_non_empty_string: false,
        })
    }

    /// Replaces the supported operators for this mapping.
    #[must_use]
    pub fn operators<I>(mut self, operators: I) -> Self
    where
        I: IntoIterator<Item = QueryOperator>,
    {
        self.operators = operators.into_iter().collect();
        self
    }

    /// Applies ASCII lowercase to string values produced by this mapping.
    #[must_use]
    pub fn ascii_lowercase_values(mut self) -> Self {
        self.value_transform = QueryValueTransform::AsciiLowercase;
        self
    }

    /// Rejects empty string values when this mapping matches.
    #[must_use]
    pub fn require_non_empty_string(mut self) -> Self {
        self.require_non_empty_string = true;
        self
    }

    /// Returns the mapped SCIM path.
    #[must_use]
    pub fn scim_path(&self) -> &ScimPath {
        &self.scim_path
    }

    /// Returns the caller-owned target query field.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }
}

/// A simple mapped filter that callers can translate into their own query layer.
#[derive(Debug, Clone, PartialEq)]
pub struct MappedQueryFilter {
    /// Caller-owned query field.
    pub field: String,
    /// Query operator.
    pub operator: QueryOperator,
    /// Transformed SCIM value.
    pub value: ScimValue,
}

/// Attempts to map a SCIM filter to a single caller-supported query field.
pub fn compile_mapped_filter(
    filter: &Filter,
    mappings: &[QueryFieldMapping],
) -> Result<Option<MappedQueryFilter>, ScimError> {
    let Filter::Compare { path, op, value } = filter else {
        return Ok(None);
    };
    let operator = QueryOperator::from_compare_op(*op);
    let Some(mapping) = mappings.iter().find(|mapping| {
        mapping.scim_path.filter_eq_ignore_attribute_case(path)
            && mapping.operators.contains(&operator)
    }) else {
        return Ok(None);
    };

    let value = transform_value(value.clone(), mapping)?;
    Ok(Some(MappedQueryFilter {
        field: mapping.field.clone(),
        operator,
        value,
    }))
}

fn transform_value(value: ScimValue, mapping: &QueryFieldMapping) -> Result<ScimValue, ScimError> {
    if mapping.require_non_empty_string
        && matches!(&value, ScimValue::String(value) if value.is_empty())
    {
        return Err(FilterError::LiteralTypeMismatch {
            path: mapping.scim_path.to_string(),
            expected: "non-empty string",
            actual: JsonValueKind::String,
        }
        .into());
    }
    Ok(match (value, mapping.value_transform) {
        (ScimValue::String(value), QueryValueTransform::AsciiLowercase) => {
            ScimValue::String(value.to_ascii_lowercase())
        }
        (value, QueryValueTransform::None | QueryValueTransform::AsciiLowercase) => value,
    })
}
