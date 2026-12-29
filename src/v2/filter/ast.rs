//! SCIM filter AST.

use std::str::FromStr;

use crate::v2::{filter::parser, ScimError, ScimPath, ScimValue};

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
/// let ids = LogicalOperands::<Filter>::new(
///     r#"id eq "a""#.parse()?,
///     r#"id eq "b""#.parse()?,
///     [r#"id eq "c""#.parse()?],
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
/// [`Scim::matches`](crate::v2::Scim::matches) evaluates it. A storage backend
/// can also translate the tree into its own query. Paths stay as written, so
/// the backend must read a comparison on a bare multi-valued complex attribute,
/// such as `emails co "example.com"`, as its `value` sub-attribute or reject it.
/// It must also compare a missing value as `null`, so that `ne "x"` matches it,
/// and a boolean `primary` that a list item omits as `false`.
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
    /// Maps this filter to one of the caller's query fields.
    ///
    /// Returns `None` when the filter is not a single comparison that a
    /// mapping covers. The caller then translates the [`Filter`] itself or
    /// rejects the request.
    ///
    /// # Errors
    ///
    /// Returns an error when the matching mapping rejects the value.
    pub fn compile_mapped_filter(
        &self,
        mappings: &[crate::v2::QueryFieldMapping],
    ) -> Result<Option<crate::v2::MappedQueryFilter>, ScimError> {
        crate::v2::filter::mapped::compile_mapped_filter(self, mappings)
    }
}

impl FromStr for Filter {
    type Err = ScimError;

    /// Parses program-written text with [`ScimLimits::default`](crate::v2::ScimLimits).
    ///
    /// Parse request text with [`Scim::filter`](crate::v2::Scim::filter).
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        parser::parse(input, crate::v2::ScimLimits::default())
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
