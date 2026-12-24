//! SCIM filter parsing, evaluation, and neutral query compilation.

pub mod ast;
pub mod compile;
pub mod error;
pub mod evaluate;
mod lexer;
pub mod mapped;
pub(crate) mod parser;
pub mod path;
#[cfg(test)]
mod tests;
pub mod tolerant;
pub mod value;

pub use ast::{CompareOp, Filter, LogicalOperands};
pub use compile::QueryExpr;
pub use mapped::{
    compile_mapped_filter, MappedQueryFilter, QueryFieldMapping, QueryOperator, QueryValueTransform,
};
pub use path::ScimPath;
pub use tolerant::{InvalidFilter, MaybeFilter};
pub use value::ScimValue;
