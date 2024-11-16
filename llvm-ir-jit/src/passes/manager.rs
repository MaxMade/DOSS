//! Pass manager.

use core::marker::PhantomData;

use alloc::boxed;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use graphlib::VertexId;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::jit::JITCompiler;
use crate::passes::analysis::cfg::CFGPass;
use crate::passes::analysis::def_use::DefinitionUsesPass;
use crate::passes::analysis::dfs::DFSPass;
use crate::passes::analysis::dom::DomTreePass;
use crate::passes::analysis::lifetime::LifetimePass;
use crate::passes::analysis::loops::LoopsPass;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::transformations::calling_convention::CallingConventionPass;
use crate::passes::transformations::code_generation::CodeGenerationPass;
use crate::passes::transformations::dce::DCEPass;
use crate::passes::transformations::intrinsics::IntrinsicPass;
use crate::passes::transformations::linear_scan::LinearScanPass;
use crate::passes::transformations::lowering::LoweringPass;
use crate::passes::transformations::post_simplifications::PostSimplificationPass;
use crate::passes::transformations::pre_simplifications::PreSimplificationPass;

use super::pass::PassIdentifier;
use super::pass::PassTarget;

/// Entry marker
#[derive(Debug)]
struct RootPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> RootPass<Alloc, Asm> {
    /// Create a new [`RootPass`].
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for RootPass<Alloc, Asm> {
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
        target: &PassTarget,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<(), PassError> {
        let _ = target;
        let _ = jit;

        Ok(())
    }
}

/// [`Pass`] manager.
///
/// The [`Pass`] resolves the dependency graph and invoke the registered [`Pass`]es
/// in topological order.
#[derive(Debug)]
pub struct PassManager<'a, Alloc: Allocator, Asm: Assembler<Alloc>> {
    dependency_graph: graphlib::Graph<boxed::Box<dyn Pass<Alloc, Asm> + 'a>>,
    root_pass_vert_id: graphlib::VertexId,
}

impl<'a, Alloc: Allocator + 'a, Asm: Assembler<Alloc> + 'a> PassManager<'a, Alloc, Asm> {
    /// Create an empty [`PassManager`].
    pub fn new() -> Self {
        // Create empty graph
        let mut graph = graphlib::Graph::new();

        // Add initial root node
        let root_pass: boxed::Box<dyn Pass<Alloc, Asm>> = boxed::Box::new(RootPass::new());
        let root_pass_vert_id = graph.add_vertex(root_pass);

        Self {
            dependency_graph: graph,
            root_pass_vert_id,
        }
    }

    /// Register new pass.
    pub fn register_pass<T: Pass<Alloc, Asm> + 'a>(&mut self, pass: T) {
        self.dependency_graph.add_vertex(boxed::Box::new(pass));
    }

    /// Get [`PassManager`] with all default passes.
    pub fn all() -> Self {
        let mut pass_manager = Self::new();

        let lowering_pass = LoweringPass::new();
        pass_manager.register_pass(lowering_pass);

        let def_uses_pass = DefinitionUsesPass::new();
        pass_manager.register_pass(def_uses_pass);

        let pre_simplification_pass = PreSimplificationPass::new();
        pass_manager.register_pass(pre_simplification_pass);

        let cfg_pass = CFGPass::new();
        pass_manager.register_pass(cfg_pass);

        let dce_pass = DCEPass::new();
        pass_manager.register_pass(dce_pass);

        let dfs_pass = DFSPass::new();
        pass_manager.register_pass(dfs_pass);

        let dom_pass = DomTreePass::new();
        pass_manager.register_pass(dom_pass);

        let loop_pass = LoopsPass::new();
        pass_manager.register_pass(loop_pass);

        let lifetime_pass = LifetimePass::new();
        pass_manager.register_pass(lifetime_pass);

        let linear_scan = LinearScanPass::new();
        pass_manager.register_pass(linear_scan);

        let calling_convention = CallingConventionPass::new();
        pass_manager.register_pass(calling_convention);

        let code_generation = CodeGenerationPass::new();
        pass_manager.register_pass(code_generation);

        let intrinsic_pass = IntrinsicPass::new();
        pass_manager.register_pass(intrinsic_pass);

        let post_simplification_pass = PostSimplificationPass::new();
        pass_manager.register_pass(post_simplification_pass);

        pass_manager
    }

    /// Try to compute dependency graph and run all register passes in topological order.
    pub fn run_passes(
        &mut self,
        target: &PassTarget,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<(), PassError> {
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
            if let Err(err) = pass.run_pass(target, jit) {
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

                    if let Err(err) = pass.run_pass(target, jit) {
                        log::error!("Unable to run pass: {}", err);
                        return Err(err);
                    }
                }
            }
        }

        return Ok(());
    }
}
