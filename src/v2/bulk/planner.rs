//! Bulk request dependency planner.

use indexmap::{IndexMap, IndexSet};

use crate::v2::{BulkDependency, BulkOperation, BulkRequest, BulkResponse, ScimError, ScimLimits};

/// Bulk planner.
#[derive(Debug, Clone)]
pub struct BulkPlanner {
    request: BulkRequest,
    max_operations: usize,
    max_payload_size: usize,
    payload_size_bytes: Option<usize>,
}

impl BulkPlanner {
    /// Creates a planner.
    #[must_use]
    pub fn new(request: BulkRequest) -> Self {
        let limits = ScimLimits::default();
        Self {
            request,
            max_operations: limits.max_bulk_operations,
            max_payload_size: limits.max_bulk_payload_size,
            payload_size_bytes: None,
        }
    }

    /// Applies bulk-related protocol limits.
    #[must_use]
    pub fn limits(mut self, limits: ScimLimits) -> Self {
        self.max_operations = limits.max_bulk_operations;
        self.max_payload_size = limits.max_bulk_payload_size;
        self
    }

    /// Sets maximum operations.
    #[must_use]
    pub fn max_operations(mut self, value: usize) -> Self {
        self.max_operations = value;
        self
    }

    /// Sets maximum externally measured payload size in bytes.
    #[must_use]
    pub fn max_payload_size(mut self, value: usize) -> Self {
        self.max_payload_size = value;
        self
    }

    /// Supplies the externally measured request payload size in bytes.
    ///
    /// The planner does not read from a transport. Callers that already parsed a
    /// [`BulkRequest`] can pass the raw body length here to keep payload-size
    /// enforcement in the protocol layer.
    #[must_use]
    pub fn payload_size_bytes(mut self, value: usize) -> Self {
        self.payload_size_bytes = Some(value);
        self
    }

    /// Resolves dependencies and returns an execution plan.
    pub fn resolve_dependencies(self) -> Result<BulkPlan, ScimError> {
        if self
            .payload_size_bytes
            .is_some_and(|size| size > self.max_payload_size)
        {
            return Err(ScimError::too_many("bulk payload size limit exceeded"));
        }

        let limits = ScimLimits {
            max_bulk_operations: self.max_operations,
            max_bulk_payload_size: self.max_payload_size,
            ..ScimLimits::default()
        };
        self.request.validate_with_limits(limits)?;

        let bulk_ids = bulk_id_index(&self.request.operations)?;
        let dependencies = dependencies(&self.request.operations, &bulk_ids)?;
        let order = topological_order(self.request.operations.len(), &dependencies, &bulk_ids)?;
        Ok(BulkPlan {
            request: self.request,
            order,
            dependencies,
        })
    }
}

/// Resolved bulk execution plan.
#[derive(Debug, Clone)]
pub struct BulkPlan {
    request: BulkRequest,
    order: Vec<usize>,
    dependencies: Vec<BulkDependency>,
}

impl BulkPlan {
    /// Operations in dependency order.
    #[must_use]
    pub fn operations(&self) -> Vec<&BulkOperation> {
        self.order
            .iter()
            .filter_map(|index| self.request.operations.get(*index))
            .collect()
    }

    /// Dependencies discovered in the request.
    #[must_use]
    pub fn dependencies(&self) -> &[BulkDependency] {
        &self.dependencies
    }

    /// Returns the request `failOnErrors` limit.
    #[must_use]
    pub fn fail_on_errors(&self) -> Option<usize> {
        self.request.fail_on_errors
    }

    /// Returns true when collected operation responses have reached `failOnErrors`.
    #[must_use]
    pub fn should_stop_after_errors(&self, responses: &[crate::v2::BulkOperationResponse]) -> bool {
        self.request
            .fail_on_errors
            .is_some_and(|limit| error_count(responses) >= limit.max(1))
    }

    /// Returns true when collected operation responses have reached `failOnErrors`.
    ///
    /// Unlike [`BulkPlan::should_stop_after_errors`], malformed operation
    /// response status strings are returned as errors instead of being counted
    /// as failures.
    pub fn try_should_stop_after_errors(
        &self,
        responses: &[crate::v2::BulkOperationResponse],
    ) -> Result<bool, ScimError> {
        let Some(limit) = self.request.fail_on_errors.map(|limit| limit.max(1)) else {
            return Ok(false);
        };
        Ok(try_error_count(responses)? >= limit)
    }

    /// Builds a BulkResponse from operation responses.
    #[must_use]
    pub fn build_response(&self, responses: Vec<crate::v2::BulkOperationResponse>) -> BulkResponse {
        BulkResponse::new(self.apply_fail_on_errors(responses))
    }

    /// Builds a BulkResponse from operation responses, validating status strings first.
    pub fn try_build_response(
        &self,
        responses: Vec<crate::v2::BulkOperationResponse>,
    ) -> Result<BulkResponse, ScimError> {
        Ok(BulkResponse::new(self.try_apply_fail_on_errors(responses)?))
    }

    fn apply_fail_on_errors(
        &self,
        responses: Vec<crate::v2::BulkOperationResponse>,
    ) -> Vec<crate::v2::BulkOperationResponse> {
        let Some(limit) = self.request.fail_on_errors.map(|limit| limit.max(1)) else {
            return responses;
        };
        let mut failures = 0;
        let mut kept = Vec::new();
        for response in responses {
            if operation_failed_or_invalid(&response) {
                failures += 1;
            }
            kept.push(response);
            if failures >= limit {
                break;
            }
        }
        kept
    }

    fn try_apply_fail_on_errors(
        &self,
        responses: Vec<crate::v2::BulkOperationResponse>,
    ) -> Result<Vec<crate::v2::BulkOperationResponse>, ScimError> {
        for response in &responses {
            response.validate()?;
        }
        let Some(limit) = self.request.fail_on_errors.map(|limit| limit.max(1)) else {
            return Ok(responses);
        };
        let mut failures = 0;
        let mut kept = Vec::new();
        for response in responses {
            if operation_failed(&response)? {
                failures += 1;
            }
            kept.push(response);
            if failures >= limit {
                break;
            }
        }
        Ok(kept)
    }
}

fn error_count(responses: &[crate::v2::BulkOperationResponse]) -> usize {
    responses
        .iter()
        .filter(|response| operation_failed_or_invalid(response))
        .count()
}

fn try_error_count(responses: &[crate::v2::BulkOperationResponse]) -> Result<usize, ScimError> {
    responses.iter().try_fold(0, |count, response| {
        operation_failed(response).map(|failed| count + usize::from(failed))
    })
}

fn operation_failed(response: &crate::v2::BulkOperationResponse) -> Result<bool, ScimError> {
    response.validate()?;
    let status = response.status.parse::<u16>().map_err(|_| {
        ScimError::invalid_value(format!("invalid status code: {}", response.status))
    })?;
    Ok(status >= 400)
}

fn operation_failed_or_invalid(response: &crate::v2::BulkOperationResponse) -> bool {
    operation_failed(response).unwrap_or(true)
}

fn bulk_id_index(operations: &[BulkOperation]) -> Result<IndexMap<String, usize>, ScimError> {
    let mut ids = IndexMap::new();
    for (index, operation) in operations.iter().enumerate() {
        if let Some(bulk_id) = &operation.bulk_id {
            if ids.insert(bulk_id.clone(), index).is_some() {
                return Err(ScimError::invalid_value(format!(
                    "duplicate bulkId: {bulk_id}"
                )));
            }
        }
    }
    Ok(ids)
}

fn dependencies(
    operations: &[BulkOperation],
    bulk_ids: &IndexMap<String, usize>,
) -> Result<Vec<BulkDependency>, ScimError> {
    let mut dependencies = Vec::new();
    for (index, operation) in operations.iter().enumerate() {
        let mut refs = IndexSet::new();
        collect_bulk_refs_from_str(&operation.path, &mut refs);
        if let Some(data) = &operation.data {
            collect_bulk_refs(data, &mut refs);
        }
        for bulk_id in refs {
            if bulk_ids.contains_key(&bulk_id) {
                dependencies.push(BulkDependency {
                    operation_index: index,
                    bulk_id,
                });
            } else {
                return Err(ScimError::invalid_value(format!(
                    "unknown bulkId reference: {bulk_id}"
                )));
            }
        }
    }
    Ok(dependencies)
}

fn topological_order(
    count: usize,
    dependencies: &[BulkDependency],
    bulk_ids: &IndexMap<String, usize>,
) -> Result<Vec<usize>, ScimError> {
    let mut ordered = Vec::with_capacity(count);
    let mut temporary = vec![false; count];
    let mut permanent = vec![false; count];

    for index in 0..count {
        visit(
            index,
            dependencies,
            bulk_ids,
            &mut temporary,
            &mut permanent,
            &mut ordered,
        )?;
    }
    Ok(ordered)
}

fn visit(
    index: usize,
    dependencies: &[BulkDependency],
    bulk_ids: &IndexMap<String, usize>,
    temporary: &mut [bool],
    permanent: &mut [bool],
    ordered: &mut Vec<usize>,
) -> Result<(), ScimError> {
    if permanent[index] {
        return Ok(());
    }
    if temporary[index] {
        return Err(ScimError::invalid_value("bulkId dependency cycle detected"));
    }

    temporary[index] = true;
    for dependency in dependencies
        .iter()
        .filter(|dependency| dependency.operation_index == index)
    {
        if let Some(dep_index) = bulk_ids.get(&dependency.bulk_id) {
            visit(
                *dep_index,
                dependencies,
                bulk_ids,
                temporary,
                permanent,
                ordered,
            )?;
        }
    }
    temporary[index] = false;
    permanent[index] = true;
    ordered.push(index);
    Ok(())
}

fn collect_bulk_refs(value: &serde_json::Value, refs: &mut IndexSet<String>) {
    match value {
        serde_json::Value::String(value) => collect_bulk_refs_from_str(value, refs),
        serde_json::Value::Array(values) => {
            for value in values {
                collect_bulk_refs(value, refs);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values() {
                collect_bulk_refs(value, refs);
            }
        }
        serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {}
    }
}

fn collect_bulk_refs_from_str(value: &str, refs: &mut IndexSet<String>) {
    let mut rest = value;
    while let Some(start) = rest.find("bulkId:") {
        let after = &rest[start + "bulkId:".len()..];
        let id: String = after
            .chars()
            .take_while(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
            .collect();
        rest = after.get(id.len()..).unwrap_or_default();
        if !id.is_empty() {
            refs.insert(id);
        }
    }
}
