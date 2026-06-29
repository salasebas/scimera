//! Bulk dependency model.

/// A dependency from one operation to another `bulkId`.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct BulkDependency {
    /// Operation index that depends on `bulk_id`.
    pub operation_index: usize,
    /// Referenced bulk id.
    pub bulk_id: String,
}
