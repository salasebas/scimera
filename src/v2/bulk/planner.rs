//! Bulk dependency planning.

use std::collections::{BTreeSet, HashMap};

use indexmap::IndexSet;

use crate::v2::{
    bulk::references,
    error::{BulkError, OperationContext, OperationPhase},
    BulkMethod, BulkOperation, ScimError,
};

#[derive(Debug)]
pub(super) struct Plan {
    pub(super) order: Vec<usize>,
    pub(super) references: Vec<Vec<String>>,
    pub(super) deferred: Vec<Vec<String>>,
    components: Vec<Vec<usize>>,
    component: Vec<usize>,
}

impl Plan {
    pub(super) fn new(operations: &mut [BulkOperation]) -> Result<Self, ScimError> {
        let producers: HashMap<_, _> = operations
            .iter()
            .enumerate()
            .filter(|(_, operation)| operation.method == BulkMethod::Post)
            .filter_map(|(index, operation)| operation.bulk_id.clone().map(|id| (id, index)))
            .collect();
        let count = operations.len();
        let mut references = Vec::with_capacity(count);
        let mut dependencies = vec![Vec::new(); count];
        let mut previous = HashMap::new();
        for (index, operation) in operations.iter_mut().enumerate() {
            let method = operation.method;
            let mut ids = IndexSet::new();
            references::visit(operation, |id| {
                let Some(&target) = producers.get(id) else {
                    if id.is_empty() || id.contains(char::is_whitespace) {
                        return Ok(None);
                    }
                    return Err(BulkError::UnknownBulkId {
                        context: OperationContext::new(index, method.as_str())
                            .with_phase(OperationPhase::Planning),
                    }
                    .into());
                };
                if ids.insert(id.to_owned()) {
                    dependencies[index].push(target);
                }
                Ok(None)
            })?;
            references.push(ids.into_iter().collect::<Vec<_>>());
            if method != BulkMethod::Post || operation.path == "/Me" {
                if let Some(earlier) = previous.insert(
                    percent_encoding::percent_decode_str(&operation.path).decode_utf8_lossy(),
                    index,
                ) {
                    dependencies[index].push(earlier);
                }
            }
        }
        let (components, component) = strongly_connected_components(&dependencies);
        let mut deferred = vec![Vec::new(); count];
        for (index, ids) in references.iter().enumerate() {
            for id in ids {
                let target = producers[id];
                if component[index] == component[target] && target >= index {
                    deferred[index].push(id.clone());
                }
            }
        }
        let order = schedule(&dependencies, &components, &component);
        Ok(Self {
            order,
            references,
            deferred,
            components,
            component,
        })
    }

    pub(super) fn cycle(&self, index: usize) -> &[usize] {
        let members = &self.components[self.component[index]];
        if members.len() > 1 || !self.deferred[index].is_empty() {
            members
        } else {
            &[]
        }
    }
}

fn strongly_connected_components(edges: &[Vec<usize>]) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut reverse = vec![Vec::new(); edges.len()];
    for (node, targets) in edges.iter().enumerate() {
        for &target in targets {
            reverse[target].push(node);
        }
    }
    let mut visited = vec![false; edges.len()];
    let mut finished = Vec::with_capacity(edges.len());
    let mut path = Vec::new();
    for root in 0..edges.len() {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        path.push((root, edges[root].iter()));
        while let Some((node, remaining)) = path.last_mut() {
            if let Some(&target) = remaining.next() {
                if !visited[target] {
                    visited[target] = true;
                    path.push((target, edges[target].iter()));
                }
            } else {
                finished.push(*node);
                path.pop();
            }
        }
    }

    let mut components = Vec::new();
    let mut component = vec![usize::MAX; edges.len()];
    for root in finished.into_iter().rev() {
        if component[root] != usize::MAX {
            continue;
        }
        let mut members = Vec::new();
        let mut stack = vec![root];
        component[root] = components.len();
        while let Some(node) = stack.pop() {
            members.push(node);
            for &target in &reverse[node] {
                if component[target] == usize::MAX {
                    component[target] = components.len();
                    stack.push(target);
                }
            }
        }
        members.sort_unstable();
        components.push(members);
    }
    (components, component)
}

fn schedule(edges: &[Vec<usize>], components: &[Vec<usize>], component: &[usize]) -> Vec<usize> {
    let mut pending = vec![0; components.len()];
    let mut consumers = vec![Vec::new(); components.len()];
    for (node, targets) in edges.iter().enumerate() {
        let consumer = component[node];
        for &target in targets {
            let producer = component[target];
            if producer != consumer {
                pending[consumer] += 1;
                consumers[producer].push(consumer);
            }
        }
    }
    let last_member = |group: usize| components[group][components[group].len() - 1];
    let mut ready = BTreeSet::new();
    for (group, &count) in pending.iter().enumerate() {
        if count == 0 {
            ready.insert(last_member(group));
        }
    }
    let mut order = Vec::with_capacity(edges.len());
    while let Some(last) = ready.pop_first() {
        let group = component[last];
        order.extend_from_slice(&components[group]);
        for &next in &consumers[group] {
            pending[next] -= 1;
            if pending[next] == 0 {
                ready.insert(last_member(next));
            }
        }
    }
    order
}
