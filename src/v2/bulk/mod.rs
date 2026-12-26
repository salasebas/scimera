//! SCIM Bulk requests, execution, and responses.

mod operation;
mod planner;
mod references;
mod request;
mod response;
mod session;

pub use operation::{BulkMethod, BulkOperation};
pub use request::BulkRequest;
pub use response::{BulkOperationResponse, BulkResponse};
pub use session::{Bulk, BulkFailure, BulkStep, BulkSuccess};
