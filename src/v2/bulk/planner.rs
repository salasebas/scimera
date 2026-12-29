//! Bulk dependency planning.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use indexmap::IndexSet;
use petgraph::{
    algo::kosaraju_scc,
    graph::{DiGraph, NodeIndex},
    Direction::Incoming,
};

use super::{received::Rejected, references};
use crate::v2::{
    error::{BulkError, OperationContext, OperationPhase},
    BulkMethod, BulkOperation, ScimError, ScimLimits,
};

#[derive(Debug)]
pub(super) struct Plan {
    pub(super) order: Vec<usize>,
    pub(super) references: Vec<Vec<String>>,
    pub(super) deferred: Vec<Vec<String>>,
    cycles: Vec<Vec<usize>>,
    component: Vec<usize>,
}

impl Plan {
    pub(super) fn new(
        operations: &mut [Result<BulkOperation, Rejected>],
        limits: ScimLimits,
    ) -> Result<Self, ScimError> {
        let count = operations.len();
        let mut graph = DiGraph::<(), (), usize>::with_capacity(count, count);
        let mut ids = HashMap::new();
        for entry in operations.iter() {
            let node = graph.add_node(());
            let (method, bulk_id) = match entry {
                Ok(operation) => (operation.method.as_str(), &operation.bulk_id),
                Err(rejected) => (rejected.method.as_str(), &rejected.bulk_id),
            };
            if let (true, Some(id)) = (method == BulkMethod::Post.as_str(), bulk_id) {
                ids.insert(id.clone(), node);
            }
        }

        let mut references = Vec::with_capacity(count);
        let mut previous = HashMap::new();
        let mut consumers = vec![Vec::new(); count];
        for (index, entry) in operations.iter_mut().enumerate() {
            let node = NodeIndex::new(index);
            let Ok(operation) = entry else {
                references.push(Vec::new());
                continue;
            };
            let mut found = IndexSet::new();
            references::visit(operation, limits, |id| {
                found.insert(id.to_owned());
                None
            })?;
            let targets: Option<Vec<_>> = found.iter().map(|id| ids.get(id).copied()).collect();
            let Some(targets) = targets else {
                let method = operation.method.as_str();
                *entry = Err(Rejected {
                    method: method.to_owned(),
                    bulk_id: operation.bulk_id.take(),
                    path: std::mem::take(&mut operation.path),
                    error: BulkError::UnknownBulkId {
                        context: OperationContext::new(index, method)
                            .with_phase(OperationPhase::Planning),
                    }
                    .into(),
                });
                references.push(Vec::new());
                continue;
            };
            for target in targets {
                graph.add_edge(target, node, ());
                let uses = &mut consumers[target.index()];
                if operation.method == BulkMethod::Delete {
                    for earlier in uses.drain(..) {
                        graph.add_edge(earlier, node, ());
                    }
                }
                uses.push(node);
            }
            if operation.method != BulkMethod::Post {
                let (endpoint, id) = references::resource_key(&operation.path)?;
                if let Some(earlier) = previous.insert((endpoint.to_owned(), id), node) {
                    graph.add_edge(earlier, node, ());
                }
            }
            references.push(found.into_iter().collect::<Vec<_>>());
        }

        Ok(Self::schedule(graph, references, &ids))
    }

    fn schedule(
        mut graph: DiGraph<(), (), usize>,
        references: Vec<Vec<String>>,
        ids: &HashMap<String, NodeIndex<usize>>,
    ) -> Self {
        let count = graph.node_count();
        let mut component = vec![0; count];
        let mut cycles = Vec::new();
        for nodes in kosaraju_scc(&graph) {
            let mut members = Vec::with_capacity(nodes.len());
            for node in nodes {
                component[node.index()] = cycles.len();
                members.push(node.index());
            }
            members.sort_unstable();
            cycles.push(members);
        }
        graph.retain_edges(|graph, edge| {
            let Some((source, target)) = graph.edge_endpoints(edge) else {
                return false;
            };
            source < target || component[source.index()] != component[target.index()]
        });

        let mut ready = BinaryHeap::new();
        let mut waiting = Vec::with_capacity(count);
        for node in graph.node_indices() {
            let pending = graph.neighbors_directed(node, Incoming).count();
            waiting.push(pending);
            if pending == 0 {
                ready.push(Reverse(node));
            }
        }
        let mut order = Vec::with_capacity(count);
        let mut deferred = vec![Vec::new(); count];
        let mut done = vec![false; count];
        while let Some(Reverse(node)) = ready.pop() {
            let index = node.index();
            order.push(index);
            for id in &references[index] {
                if !done[ids[id].index()] {
                    deferred[index].push(id.clone());
                }
            }
            done[index] = true;
            for other in graph.neighbors(node) {
                waiting[other.index()] -= 1;
                if waiting[other.index()] == 0 {
                    ready.push(Reverse(other));
                }
            }
        }
        Self {
            order,
            references,
            deferred,
            cycles,
            component,
        }
    }

    pub(super) fn cycle(&self, index: usize) -> &[usize] {
        &self.cycles[self.component[index]]
    }
}
