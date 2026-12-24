//! Bulk dependency planning.

use indexmap::{IndexMap, IndexSet};

use crate::v2::{
    error::{BulkError, OperationContext, OperationPhase},
    BulkMethod, BulkOperation, ScimError,
};

/// Execution order and the bulk ids that each operation refers to.
#[derive(Debug, Clone)]
pub(super) struct Plan {
    pub(super) order: Vec<usize>,
    pub(super) references: Vec<Vec<String>>,
}

impl Plan {
    pub(super) fn new(operations: &[BulkOperation]) -> Result<Self, ScimError> {
        let bulk_ids = bulk_id_index(operations)?;
        let references = references(operations, &bulk_ids)?;
        let order = topological_order(operations.len(), &references, &bulk_ids)?;
        Ok(Self { order, references })
    }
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

fn references(
    operations: &[BulkOperation],
    bulk_ids: &IndexMap<String, usize>,
) -> Result<Vec<Vec<String>>, ScimError> {
    let mut references = Vec::with_capacity(operations.len());
    for (index, operation) in operations.iter().enumerate() {
        let mut refs = IndexSet::new();
        collect_bulk_refs_from_str(&operation.path, &mut refs);
        if let Some(data) = &operation.data {
            collect_bulk_refs(data, &mut refs);
        }
        if refs.iter().any(|bulk_id| !bulk_ids.contains_key(bulk_id)) {
            return Err(BulkError::UnknownBulkId {
                context: operation_context(index, operation.method, OperationPhase::Planning),
            }
            .into());
        }
        references.push(refs.into_iter().collect());
    }
    Ok(references)
}

#[derive(Clone, Copy)]
enum VisitState {
    Unvisited,
    Active,
    Done,
}

fn topological_order(
    count: usize,
    references: &[Vec<String>],
    bulk_ids: &IndexMap<String, usize>,
) -> Result<Vec<usize>, ScimError> {
    let mut targets = vec![Vec::new(); count];
    for (index, bulk_ids_used) in references.iter().enumerate() {
        targets[index].extend(bulk_ids_used.iter().filter_map(|id| bulk_ids.get(id)));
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
