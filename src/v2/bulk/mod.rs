//! SCIM Bulk request/response types and dependency planner.

pub mod dependency;
pub mod error;
pub mod operation;
pub mod planner;
pub mod request;
pub mod response;
#[cfg(test)]
mod tests;

pub use dependency::BulkDependency;
pub use operation::{BulkMethod, BulkOperation};
pub use planner::{BulkPlan, BulkPlanner};
pub use request::BulkRequest;
pub use response::{BulkOperationResponse, BulkResponse};
