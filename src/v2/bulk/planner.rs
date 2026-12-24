//! Bulk request dependency planner.

use indexmap::{IndexMap, IndexSet};

use crate::v2::{
    error::{BulkError, InternalError, OperationContext, OperationPhase},
    BulkDependency, BulkMethod, BulkOperation, BulkRequest, BulkResponse, ScimError, ScimLimits,
};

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
        if let Some(actual) = self
            .payload_size_bytes
            .filter(|size| *size > self.max_payload_size)
        {
            return Err(BulkError::PayloadLimit {
                actual,
                maximum: self.max_payload_size,
            }
            .into());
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
        self.validate_response_prefix(responses)?;
        let Some(limit) = self.request.fail_on_errors.map(|limit| limit.max(1)) else {
            return Ok(false);
        };
        Ok(error_count_validated(responses) >= limit)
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
        self.validate_response_prefix(&responses)?;
        self.validate_response_count(&responses)?;
        Ok(BulkResponse::new(
            self.apply_validated_fail_on_errors(responses),
        ))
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

    fn apply_validated_fail_on_errors(
        &self,
        responses: Vec<crate::v2::BulkOperationResponse>,
    ) -> Vec<crate::v2::BulkOperationResponse> {
        let Some(limit) = self.request.fail_on_errors.map(|limit| limit.max(1)) else {
            return responses;
        };
        let mut failures = 0;
        let mut kept = Vec::new();
        for response in responses {
            if operation_failed_validated(&response) {
                failures += 1;
            }
            kept.push(response);
            if failures >= limit {
                break;
            }
        }
        kept
    }

    fn validate_response_prefix(
        &self,
        responses: &[crate::v2::BulkOperationResponse],
    ) -> Result<(), ScimError> {
        if responses.len() > self.order.len() {
            return Err(response_fault(
                self.order.len(),
                None,
                "adapter returned more Bulk responses than planned operations",
            ));
        }
        for (index, response) in responses.iter().enumerate() {
            response.validate_at(index)?;
            let expected = self
                .order
                .get(index)
                .and_then(|request_index| self.request.operations.get(*request_index))
                .ok_or_else(|| {
                    response_fault(
                        index,
                        None,
                        "Bulk response order references an absent planned operation",
                    )
                })?;
            if response.method != expected.method.as_str() {
                return Err(response_fault(
                    index,
                    Some(expected.method),
                    "Bulk response method does not match planned operation order",
                ));
            }
        }
        Ok(())
    }

    fn validate_response_count(
        &self,
        responses: &[crate::v2::BulkOperationResponse],
    ) -> Result<(), ScimError> {
        let actual = responses.len();
        if actual == self.order.len() || self.stopped_at_fail_on_errors(responses) {
            return Ok(());
        }
        let method = self
            .order
            .get(actual)
            .and_then(|request_index| self.request.operations.get(*request_index))
            .map(|operation| operation.method);
        Err(response_fault(
            actual.min(self.order.len()),
            method,
            "adapter returned a Bulk response count different from the plan",
        ))
    }

    fn stopped_at_fail_on_errors(&self, responses: &[crate::v2::BulkOperationResponse]) -> bool {
        let Some(limit) = self.request.fail_on_errors.map(|limit| limit.max(1)) else {
            return false;
        };
        let mut failures = 0;
        for (index, response) in responses.iter().enumerate() {
            failures += usize::from(operation_failed_validated(response));
            if failures >= limit {
                return index + 1 == responses.len();
            }
        }
        false
    }
}

fn error_count(responses: &[crate::v2::BulkOperationResponse]) -> usize {
    responses
        .iter()
        .filter(|response| operation_failed_or_invalid(response))
        .count()
}

fn operation_failed(response: &crate::v2::BulkOperationResponse) -> Result<bool, ScimError> {
    response.validate()?;
    Ok(operation_failed_validated(response))
}

fn operation_failed_or_invalid(response: &crate::v2::BulkOperationResponse) -> bool {
    operation_failed(response).unwrap_or(true)
}

fn error_count_validated(responses: &[crate::v2::BulkOperationResponse]) -> usize {
    responses
        .iter()
        .filter(|response| operation_failed_validated(response))
        .count()
}

fn operation_failed_validated(response: &crate::v2::BulkOperationResponse) -> bool {
    response
        .status
        .parse::<u16>()
        .is_ok_and(|status| status >= 400)
}

fn bulk_id_index(operations: &[BulkOperation]) -> Result<IndexMap<String, usize>, ScimError> {
    let mut ids = IndexMap::new();
    for (index, operation) in operations.iter().enumerate() {
        if let Some(bulk_id) = &operation.bulk_id {
            if let Some(first_index) = ids.insert(bulk_id.clone(), index) {
                return Err(BulkError::DuplicateBulkId {
                    first_index,
                    context: operation_context(index, operation.method, OperationPhase::Planning),
                }
                .into());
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
                return Err(BulkError::UnknownBulkId {
                    context: operation_context(index, operation.method, OperationPhase::Planning),
                }
                .into());
            }
        }
    }
    Ok(dependencies)
}

#[derive(Clone, Copy)]
enum VisitState {
    Unvisited,
    Active,
    Done,
}

fn topological_order(
    count: usize,
    dependencies: &[BulkDependency],
    bulk_ids: &IndexMap<String, usize>,
) -> Result<Vec<usize>, ScimError> {
    let mut targets = vec![Vec::new(); count];
    for dependency in dependencies {
        if let Some(target) = bulk_ids.get(&dependency.bulk_id) {
            targets[dependency.operation_index].push(*target);
        }
    }

    let mut ordered = Vec::with_capacity(count);
    let mut states = vec![VisitState::Unvisited; count];
    let mut path = Vec::new();
    for root in 0..count {
        if !matches!(states[root], VisitState::Unvisited) {
            continue;
        }
        states[root] = VisitState::Active;
        path.push((root, targets[root].iter()));
        while let Some((index, remaining)) = path.last_mut() {
            let Some(&target) = remaining.next() else {
                states[*index] = VisitState::Done;
                ordered.push(*index);
                path.pop();
                continue;
            };
            match states[target] {
                VisitState::Unvisited => {
                    states[target] = VisitState::Active;
                    path.push((target, targets[target].iter()));
                }
                VisitState::Active => {
                    return Err(BulkError::DependencyCycle {
                        indices: path
                            .iter()
                            .map(|(index, _)| *index)
                            .skip_while(|index| *index != target)
                            .collect(),
                    }
                    .into());
                }
                VisitState::Done => {}
            }
        }
    }
    Ok(ordered)
}

fn response_fault(index: usize, method: Option<BulkMethod>, diagnostic: &'static str) -> ScimError {
    let operation = method.map_or("", BulkMethod::as_str);
    BulkError::ResponseValidation {
        context: OperationContext::new(index, operation)
            .with_phase(OperationPhase::ResponseValidation),
        source: Box::new(
            InternalError::Invariant {
                diagnostic: diagnostic.to_owned(),
            }
            .into(),
        ),
    }
    .into()
}

fn operation_context(index: usize, method: BulkMethod, phase: OperationPhase) -> OperationContext {
    OperationContext::new(index, method.as_str()).with_phase(phase)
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
