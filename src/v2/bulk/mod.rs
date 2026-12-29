//! SCIM Bulk requests, execution, and responses.

mod base_url;
mod operation;
mod planner;
mod received;
mod references;
mod request;
mod response;
mod session;

pub use operation::{BulkMethod, BulkOperation};
pub use request::BulkRequest;
pub use response::{BulkOperationResponse, BulkResponse};
pub use session::{Bulk, BulkFailure, BulkStep, BulkSuccess};
