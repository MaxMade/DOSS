//! Pass manager.

use alloc::boxed;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use graphlib::VertexId;

use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// Entry marker
#[derive(Debug)]
struct RootPass {}

impl Pass for RootPass {
    fn pass_identifiers(&self) -> &[super::pass::PassIdentifier] {
        &[]
    }

    fn required_passes(&self) -> &[super::pass::PassIdentifier] {
        &[]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        _jit: &mut crate::jit::JITCompiler,
    ) -> Result<(), super::pass::PassError> {
        Ok(())
    }
}

/// [`Pass`] manager.
///
/// The [`Pass`] resolves the dependency graph and invoke the registered [`Pass`]es
/// in topological order.
#[derive(Debug)]
pub struct PassManager<'a> {
    dependency_graph: graphlib::Graph<boxed::Box<dyn Pass + 'a>>,
    root_pass_vert_id: graphlib::VertexId,
}

impl<'a> PassManager<'a> {
    /// Create an empty [`PassManager`].
    pub fn new() -> Self {
        // Create empty graph
        let mut graph = graphlib::Graph::new();

        // Add initial root node
        let root_pass: boxed::Box<dyn Pass> = boxed::Box::new(RootPass {});
        let root_pass_vert_id = graph.add_vertex(root_pass);

        Self {
            dependency_graph: graph,
            root_pass_vert_id,
        }
    }

    /// Register new pass.
    pub fn register_pass<T: Pass + 'a>(&mut self, pass: T) {
        self.dependency_graph.add_vertex(boxed::Box::new(pass));
    }

    /// Try to compute dependency graph and run all register passes in topological order.
    pub fn run_passes(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        // Check if identical pass already exists
        log::debug!("Check if duplicate passes exists");
        let mut vert_id_to_pass_ids: BTreeMap<VertexId, BTreeSet<PassIdentifier>> = BTreeMap::new();
        let mut vert_id_to_required_pass_ids: BTreeMap<VertexId, BTreeSet<PassIdentifier>> =
            BTreeMap::new();
        let mut pass_id_to_vert_id: BTreeMap<PassIdentifier, VertexId> = BTreeMap::new();

        for vert_id in self.dependency_graph.vertices().cloned() {
            let pass = self.dependency_graph.fetch(&vert_id).unwrap();
            vert_id_to_pass_ids.insert(vert_id, BTreeSet::new());
            vert_id_to_required_pass_ids.insert(vert_id, BTreeSet::new());
            for pass_id in pass.pass_identifiers() {
                // Fill lookup maps
                vert_id_to_pass_ids
                    .get_mut(&vert_id)
                    .unwrap()
                    .insert(*pass_id);

                vert_id_to_required_pass_ids
                    .get_mut(&vert_id)
                    .unwrap()
                    .extend(pass.required_passes());

                let previous = pass_id_to_vert_id.insert(*pass_id, vert_id);
                if previous.is_some() {
                    let err = PassError::DuplicatePass;
                    log::error!(
                        "Unable to calculate dependency graph: {} ({})",
                        err,
                        pass_id
                    );
                    return Err(err);
                }
            }
        }

        // Add edge from root analysis pass to pass if no required dependencies
        log::debug!("Calculate dependencies");
        for (vert_id, required_pass_ids) in vert_id_to_required_pass_ids.iter() {
            if vert_id != &self.root_pass_vert_id && required_pass_ids.is_empty() {
                self.dependency_graph
                    .add_edge(&self.root_pass_vert_id, vert_id)
                    .unwrap();
            }
        }

        // Resolve dependencies
        for (dst_vert_id, required_pass_ids) in vert_id_to_required_pass_ids.iter() {
            for required_pass_id in required_pass_ids {
                let src_vert_id = pass_id_to_vert_id.get(required_pass_id).unwrap();
                self.dependency_graph
                    .add_edge(src_vert_id, dst_vert_id)
                    .unwrap();
            }
        }

        if log::log_enabled!(log::Level::Trace) {
            for (from, to) in self.dependency_graph.edges() {
                log::trace!(
                    "Pass dependency: {:?} -> {:?}",
                    self.dependency_graph
                        .fetch(from)
                        .unwrap()
                        .pass_identifiers(),
                    self.dependency_graph.fetch(to).unwrap().pass_identifiers()
                );
            }
        }

        // Check if dependencies graph is cyclic
        if self.dependency_graph.is_cyclic() {
            let err = PassError::CyclicDependency;
            log::error!("Unable to calculate dependency graph: {}", err);
            return Err(err);
        }

        // Run passes
        let execution_order: Vec<_> = self.dependency_graph.topo().cloned().collect();
        for (i, vert_id) in execution_order.iter().enumerate() {
            let pass = self.dependency_graph.fetch_mut(&vert_id).unwrap();
            log::trace!("Run pass {:?}", pass.pass_identifiers());
            if let Err(err) = pass.run_pass(jit) {
                log::error!("Unable to run pass: {}", err);
                return Err(err);
            }

            // Rerun all analysis passes if required
            if let Some(pass_id) = pass.invalidated_passes().iter().min() {
                let virt_id = &pass_id_to_vert_id.get(pass_id).unwrap();
                let base = execution_order.iter().position(|i| i == *virt_id).unwrap();
                assert!(base <= i);
                for j in base..i {
                    let vert_id = &execution_order[j];
                    let pass = self.dependency_graph.fetch_mut(&vert_id).unwrap();

                    // Skip lowering pass
                    if pass.pass_identifiers().contains(&PassIdentifier::Lowering) {
                        continue;
                    }

                    // Re-run pass
                    log::trace!(
                        "Re-run pass {:?} (due to invalidation)",
                        pass.pass_identifiers()
                    );

                    if let Err(err) = pass.run_pass(jit) {
                        log::error!("Unable to run pass: {}", err);
                        return Err(err);
                    }
                }
            }
        }

        return Ok(());
    }
}
