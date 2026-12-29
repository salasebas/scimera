//! Mapping SCIM filters to caller-owned query fields.

use crate::v2::{
    error::{FilterError, JsonValueKind},
    string_preparation::StringPreparation,
    CompareOp, Filter, Scim, ScimError, ScimPath, ScimValue,
};

/// A caller-provided mapping from a SCIM path to an application query field.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryFieldMapping {
    scim_path: ScimPath,
    field: String,
    operators: Vec<CompareOp>,
    strings: Option<StringPreparation>,
    require_non_empty_string: bool,
}

impl QueryFieldMapping {
    /// Creates a mapping that supports equality only.
    pub fn new(scim_path: impl AsRef<str>, field: impl Into<String>) -> Result<Self, ScimError> {
        Ok(Self {
            scim_path: ScimPath::parse(scim_path.as_ref())?,
            field: field.into(),
            operators: vec![CompareOp::Eq],
            strings: None,
            require_non_empty_string: false,
        })
    }

    /// Replaces the supported operators for this mapping.
    #[must_use]
    pub fn operators<I>(mut self, operators: I) -> Self
    where
        I: IntoIterator<Item = CompareOp>,
    {
        self.operators = operators.into_iter().collect();
        self
    }

    /// Replaces each string value with its [`Scim::comparison_key`].
    ///
    /// `schema` is the URN of the schema that defines the mapped attribute. The
    /// field must store the same key, and the store must compare it byte by byte.
    /// The query then matches the strings that [`Scim::matches`] matches. Without
    /// this call the value keeps the text of the filter.
    ///
    /// # Errors
    ///
    /// Returns an error when [`Scim::comparison_key`] refuses the attribute.
    pub fn comparison_keys(mut self, scim: &Scim, schema: &str) -> Result<Self, ScimError> {
        self.strings = Some(scim.preparation_for_path(schema, &self.scim_path)?);
        Ok(self)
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
    pub operator: CompareOp,
    /// Transformed SCIM value.
    pub value: ScimValue,
}

pub(super) fn compile_mapped_filter(
    filter: &Filter,
    mappings: &[QueryFieldMapping],
) -> Result<Option<MappedQueryFilter>, ScimError> {
    let Filter::Compare { path, op, value } = filter else {
        return Ok(None);
    };
    let operator = *op;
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
    Ok(match (value, mapping.strings) {
        (ScimValue::String(value), Some(strings)) => {
            ScimValue::String(strings.key(&value).into_owned())
        }
        (value, _) => value,
    })
}
