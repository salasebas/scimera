//! SCIM filter AST.

use std::str::FromStr;

use crate::v2::{
    error::{FilterError, JsonError},
    filter::parser,
    QueryExpr, ScimError, ScimPath, ScimValue,
};

/// SCIM comparison operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum CompareOp {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Contains.
    Co,
    /// Starts with.
    Sw,
    /// Ends with.
    Ew,
    /// Greater than.
    Gt,
    /// Greater than or equal.
    Ge,
    /// Less than.
    Lt,
    /// Less than or equal.
    Le,
}

impl CompareOp {
    /// Parses an operator.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "eq" => Some(Self::Eq),
            "ne" => Some(Self::Ne),
            "co" => Some(Self::Co),
            "sw" => Some(Self::Sw),
            "ew" => Some(Self::Ew),
            "gt" => Some(Self::Gt),
            "ge" => Some(Self::Ge),
            "lt" => Some(Self::Lt),
            "le" => Some(Self::Le),
            _ => None,
        }
    }

    /// Returns the SCIM wire operator.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Co => "co",
            Self::Sw => "sw",
            Self::Ew => "ew",
            Self::Gt => "gt",
            Self::Ge => "ge",
            Self::Lt => "lt",
            Self::Le => "le",
        }
    }
}

impl std::fmt::Display for CompareOp {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Operands of one `and` or `or` chain, in source order.
///
/// A chain always holds at least two operands, so an empty chain cannot be
/// built and read as "match everything".
///
/// # Examples
///
/// ```
/// use scimera::v2::{Filter, LogicalOperands};
///
/// # fn main() -> Result<(), scimera::v2::ScimError> {
/// let ids = LogicalOperands::new(
///     Filter::parse(r#"id eq "a""#)?,
///     Filter::parse(r#"id eq "b""#)?,
///     [Filter::parse(r#"id eq "c""#)?],
/// );
/// assert_eq!(
///     Filter::Or(ids).to_string(),
///     r#"id eq "a" or id eq "b" or id eq "c""#
/// );
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct LogicalOperands<T>(Vec<T>);

impl<T> LogicalOperands<T> {
    /// Creates a chain from its first two operands and any further ones.
    #[must_use]
    pub fn new(first: T, second: T, rest: impl IntoIterator<Item = T>) -> Self {
        let mut operands = vec![first, second];
        operands.extend(rest);
        Self(operands)
    }

    /// Returns the operands as a slice of at least two items.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    /// Iterates over the operands in source order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }

    pub(crate) fn try_map<U, E>(
        &self,
        map: impl FnMut(&T) -> Result<U, E>,
    ) -> Result<LogicalOperands<U>, E> {
        self.0
            .iter()
            .map(map)
            .collect::<Result<_, _>>()
            .map(LogicalOperands)
    }
}

impl<T> IntoIterator for LogicalOperands<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a LogicalOperands<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// SCIM filter expression.
///
/// `Debug` redacts comparison literals. `Display` writes the SCIM text with
/// its literals, so do not log it.
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    /// Comparison expression.
    Compare {
        /// Attribute path.
        path: ScimPath,
        /// Comparison operator.
        op: CompareOp,
        /// Comparison value.
        value: ScimValue,
    },
    /// Presence expression.
    Present {
        /// Attribute path.
        path: ScimPath,
    },
    /// Logical AND of every term in one chain.
    And(LogicalOperands<Filter>),
    /// Logical OR of every term in one chain.
    Or(LogicalOperands<Filter>),
    /// Logical NOT.
    Not(Box<Filter>),
    /// Value-path filter for multi-valued complex attributes.
    ValuePath {
        /// Multi-valued attribute path.
        path: ScimPath,
        /// Nested value filter.
        filter: Box<Filter>,
        /// Optional sub-attribute after the bracket.
        sub_attr: Option<String>,
    },
}

impl Filter {
    /// Parses a JSON string containing a SCIM filter and preserves semantic errors.
    pub fn from_json_str(input: &str) -> Result<Self, ScimError> {
        let raw: String = serde_json::from_str(input).map_err(|source| {
            ScimError::from(JsonError::Decode {
                target: "Filter".to_owned(),
                source: source.into(),
            })
        })?;
        Self::parse(&raw)
    }

    /// Parses JSON bytes containing a SCIM filter and preserves semantic errors.
    pub fn from_json_slice(input: &[u8]) -> Result<Self, ScimError> {
        let raw: String = serde_json::from_slice(input).map_err(|source| {
            ScimError::from(JsonError::Decode {
                target: "Filter".to_owned(),
                source: source.into(),
            })
        })?;
        Self::parse(&raw)
    }

    /// Parses a JSON value containing a SCIM filter and preserves semantic errors.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, ScimError> {
        let raw: String = serde_json::from_value(value).map_err(|source| {
            ScimError::from(JsonError::Decode {
                target: "Filter".to_owned(),
                source: source.into(),
            })
        })?;
        Self::parse(&raw)
    }

    /// Parses a SCIM filter.
    pub fn parse(input: &str) -> Result<Self, ScimError> {
        parser::parse(input, crate::v2::ScimLimits::default())
    }

    /// Parses a SCIM filter with explicit limits.
    pub fn parse_with_limits(
        input: &str,
        limits: crate::v2::ScimLimits,
    ) -> Result<Self, ScimError> {
        parser::parse(input, limits)
    }

    /// Evaluates the filter against JSON.
    ///
    /// A comparison on a bare multi-valued complex attribute tests its `value`
    /// sub-attribute.
    ///
    /// # Errors
    ///
    /// Returns `invalidFilter` when a comparison reaches a stored complex value that
    /// has no `value` sub-attribute to compare. An absent attribute does not match.
    pub fn evaluate_json(&self, value: &serde_json::Value) -> Result<bool, ScimError> {
        crate::v2::filter::evaluate::evaluate_json(self, value)
    }

    /// Evaluates the filter against JSON using schema metadata.
    pub fn evaluate_json_with_registry(
        &self,
        value: &serde_json::Value,
        registry: &crate::v2::SchemaRegistry,
    ) -> Result<bool, ScimError> {
        crate::v2::filter::evaluate::evaluate_json_with_registry(self, value, registry)
    }

    /// Evaluates the filter against a typed User.
    pub fn evaluate_user(&self, user: &crate::v2::User) -> Result<bool, ScimError> {
        let value = serde_json::to_value(user).map_err(|source| {
            ScimError::from(FilterError::Output {
                source: source.into(),
            })
        })?;
        self.evaluate_json(&value)
    }

    /// Evaluates the filter against a typed User using schema metadata.
    pub fn evaluate_user_with_registry(
        &self,
        user: &crate::v2::User,
        registry: &crate::v2::SchemaRegistry,
    ) -> Result<bool, ScimError> {
        let value = serde_json::to_value(user).map_err(|source| {
            ScimError::from(FilterError::Output {
                source: source.into(),
            })
        })?;
        self.evaluate_json_with_registry(&value, registry)
    }

    /// Evaluates the filter against a typed Group.
    pub fn evaluate_group(&self, group: &crate::v2::Group) -> Result<bool, ScimError> {
        let value = serde_json::to_value(group).map_err(|source| {
            ScimError::from(FilterError::Output {
                source: source.into(),
            })
        })?;
        self.evaluate_json(&value)
    }

    /// Evaluates the filter against a typed Group using schema metadata.
    pub fn evaluate_group_with_registry(
        &self,
        group: &crate::v2::Group,
        registry: &crate::v2::SchemaRegistry,
    ) -> Result<bool, ScimError> {
        let value = serde_json::to_value(group).map_err(|source| {
            ScimError::from(FilterError::Output {
                source: source.into(),
            })
        })?;
        self.evaluate_json_with_registry(&value, registry)
    }

    /// Compiles the filter to a neutral query expression AST.
    ///
    /// Paths stay as written. A comparison on a bare multi-valued complex attribute,
    /// such as `emails co "example.com"`, means its `value` sub-attribute.
    pub fn compile_to_query_expr(&self) -> Result<QueryExpr, ScimError> {
        crate::v2::filter::compile::compile(self)
    }

    /// Attempts to map this filter to a single caller-supported query field.
    pub fn compile_mapped_filter(
        &self,
        mappings: &[crate::v2::QueryFieldMapping],
    ) -> Result<Option<crate::v2::MappedQueryFilter>, ScimError> {
        crate::v2::filter::mapped::compile_mapped_filter(self, mappings)
    }
}

impl FromStr for Filter {
    type Err = ScimError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl std::fmt::Display for Filter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compare { path, op, value } => write!(formatter, "{path} {op} {value}"),
            Self::Present { path } => write!(formatter, "{path} pr"),
            Self::And(operands) => write_chain(formatter, operands, " and ", |operand| {
                matches!(operand, Self::And(_) | Self::Or(_))
            }),
            Self::Or(operands) => write_chain(formatter, operands, " or ", |operand| {
                matches!(operand, Self::Or(_))
            }),
            Self::Not(inner) => write!(formatter, "not ({inner})"),
            Self::ValuePath {
                path,
                filter,
                sub_attr,
            } => {
                write!(formatter, "{path}[{filter}]")?;
                if let Some(sub_attr) = sub_attr {
                    write!(formatter, ".{sub_attr}")?;
                }
                Ok(())
            }
        }
    }
}

fn write_chain(
    formatter: &mut std::fmt::Formatter<'_>,
    operands: &LogicalOperands<Filter>,
    separator: &str,
    needs_group: impl Fn(&Filter) -> bool,
) -> std::fmt::Result {
    for (index, operand) in operands.iter().enumerate() {
        if index > 0 {
            formatter.write_str(separator)?;
        }
        if needs_group(operand) {
            write!(formatter, "({operand})")?;
        } else {
            write!(formatter, "{operand}")?;
        }
    }
    Ok(())
}

impl serde::Serialize for Filter {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for Filter {
    /// Deserializes through serde's text-only error channel.
    ///
    /// Use [`Filter::from_json_str`], [`Filter::from_json_slice`], or
    /// [`Filter::from_json_value`] when callers need a structured [`ScimError`].
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::parse(&value).map_err(serde::de::Error::custom)
    }
}
