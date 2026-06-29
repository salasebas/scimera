//! Neutral query expression compiler for SCIM filters.

use crate::v2::{CompareOp, Filter, ScimError, ScimPath, ScimValue};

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
    /// Logical AND.
    And(Box<QueryExpr>, Box<QueryExpr>),
    /// Logical OR.
    Or(Box<QueryExpr>, Box<QueryExpr>),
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
pub fn compile(filter: &Filter) -> Result<QueryExpr, ScimError> {
    Ok(match filter {
        Filter::Compare { path, op, value } => compile_compare(path.clone(), *op, value.clone()),
        Filter::Present { path } => QueryExpr::Present { path: path.clone() },
        Filter::And(left, right) => {
            QueryExpr::And(Box::new(compile(left)?), Box::new(compile(right)?))
        }
        Filter::Or(left, right) => {
            QueryExpr::Or(Box::new(compile(left)?), Box::new(compile(right)?))
        }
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
