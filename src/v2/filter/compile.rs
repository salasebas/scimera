//! Neutral query expression compiler for SCIM filters.

use crate::v2::{CompareOp, Filter, LogicalOperands, ScimError, ScimPath, ScimValue};

/// Neutral query expression AST.
#[derive(Debug, Clone, PartialEq)]
pub enum QueryExpr {
    /// Equality.
    Eq { path: ScimPath, value: ScimValue },
    /// Inequality.
    Ne { path: ScimPath, value: ScimValue },
    /// Contains.
    Contains { path: ScimPath, value: ScimValue },
    /// Starts with.
    StartsWith { path: ScimPath, value: ScimValue },
    /// Ends with.
    EndsWith { path: ScimPath, value: ScimValue },
    /// Greater than.
    GreaterThan { path: ScimPath, value: ScimValue },
    /// Greater than or equal.
    GreaterOrEqual { path: ScimPath, value: ScimValue },
    /// Less than.
    LessThan { path: ScimPath, value: ScimValue },
    /// Less than or equal.
    LessOrEqual { path: ScimPath, value: ScimValue },
    /// Attribute presence.
    Present { path: ScimPath },
    /// Logical AND of every term in one chain.
    And(LogicalOperands<QueryExpr>),
    /// Logical OR of every term in one chain.
    Or(LogicalOperands<QueryExpr>),
    /// Logical NOT.
    Not(Box<QueryExpr>),
    /// Multi-valued value-path expression.
    ValuePath {
        path: ScimPath,
        filter: Box<QueryExpr>,
        sub_attr: Option<String>,
    },
}

/// Compiles a filter to query expression.
///
/// Paths stay as written. A comparison on a bare multi-valued complex attribute,
/// such as `emails co "example.com"`, means its `value` sub-attribute.
pub fn compile(filter: &Filter) -> Result<QueryExpr, ScimError> {
    Ok(match filter {
        Filter::Compare { path, op, value } => compile_compare(path.clone(), *op, value.clone()),
        Filter::Present { path } => QueryExpr::Present { path: path.clone() },
        Filter::And(operands) => QueryExpr::And(operands.try_map(compile)?),
        Filter::Or(operands) => QueryExpr::Or(operands.try_map(compile)?),
        Filter::Not(inner) => QueryExpr::Not(Box::new(compile(inner)?)),
        Filter::ValuePath {
            path,
            filter,
            sub_attr,
        } => QueryExpr::ValuePath {
            path: path.clone(),
            filter: Box::new(compile(filter)?),
            sub_attr: sub_attr.clone(),
        },
    })
}

fn compile_compare(path: ScimPath, op: CompareOp, value: ScimValue) -> QueryExpr {
    match op {
        CompareOp::Eq => QueryExpr::Eq { path, value },
        CompareOp::Ne => QueryExpr::Ne { path, value },
        CompareOp::Co => QueryExpr::Contains { path, value },
        CompareOp::Sw => QueryExpr::StartsWith { path, value },
        CompareOp::Ew => QueryExpr::EndsWith { path, value },
        CompareOp::Gt => QueryExpr::GreaterThan { path, value },
        CompareOp::Ge => QueryExpr::GreaterOrEqual { path, value },
        CompareOp::Lt => QueryExpr::LessThan { path, value },
        CompareOp::Le => QueryExpr::LessOrEqual { path, value },
    }
}
