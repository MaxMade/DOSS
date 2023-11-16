//! Analysis passes for intermediate representation.

use alloc::boxed;
use alloc::collections;
use alloc::vec;

use llvm_ir_parser::bitcode::function;

use core::error::Error;
use core::fmt::Debug;
use core::fmt::Display;

use crate::jit;
use crate::transformations::pass::TransformationPassIdentifier;

/// Abstraction of an Analysis Pass.
///
/// The `AnalysisPass`es allow to collect and process information about the LLVM bitcode module. Its
/// insights will be later used for optimizations and code generation.
pub trait AnalysisPass: Debug {
    /// Get associated [`AnalysisPassIdentifier`].
    fn analysis_pass_identifier(&self) -> AnalysisPassIdentifier;

    /// Get iterator for required dependencies.
    ///
    /// `AnalysisPass`es are rarely stand-alone, but build on each other. `requires_analysis_pass`
    /// allows to state required passes which must have finished before. Each of those dependencies
    /// is represent as one item.
    fn required_analysis_passes(&self) -> &[AnalysisPassIdentifier];

    /// Get iterator for required dependencies.
    ///
    /// `TransformationPass`es are rarely stand-alone, but build on each other. `requires_transformation_pass`
    /// allows to state required passes which must have finished before. Each of those dependencies
    /// is represent as one item.
    fn required_transformation_passes(&self) -> &[TransformationPassIdentifier];

    /// Run analysis pass on function.
    fn run_analysis(
        &mut self,
        jit: &mut jit::JITCompiler,
        func: function::FunctionRef,
    ) -> Result<(), AnalysisPassError>;
}

impl PartialEq for dyn AnalysisPass {
    fn eq(&self, other: &Self) -> bool {
        self.analysis_pass_identifier() == other.analysis_pass_identifier()
    }
}

#[derive(Debug)]
struct RootAnalysisPass {}

impl AnalysisPass for RootAnalysisPass {
    fn analysis_pass_identifier(&self) -> AnalysisPassIdentifier {
        AnalysisPassIdentifier::__ROOT
    }

    fn required_analysis_passes(&self) -> &[AnalysisPassIdentifier] {
        &[]
    }

    fn required_transformation_passes(&self) -> &[TransformationPassIdentifier] {
        &[]
    }

    fn run_analysis(
        &mut self,
        _jit: &mut jit::JITCompiler,
        _func: function::FunctionRef,
    ) -> Result<(), AnalysisPassError> {
        /* Nothing to here */
        Ok(())
    }
}

/// Unique identifier for each analysis pass.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum AnalysisPassIdentifier {
    /// Root of all analysis (should *never* be used directly).
    __ROOT,
    /// Construct Control-Flow-Graph (See [CFGPass](crate::analysis::cfg::CFGPass)).
    CFG,
    /// Perform Depth-First-Search (See [DFSPass](crate::analysis::dfs::DFSPass)).
    DFS,
    /// Construct Dominator Tree (See [DomTreePass](crate::analysis::dfs::DomTreePass)).
    DOM,
}

/// Error associated with the [`AnalysisPass`] and [`AnalysisPassManager`].
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AnalysisPassError {
    /// Recognized cyclic dependencies.
    CyclicDependency,
    /// Duplicate analysis pass.
    DuplicatePass,
}

impl Error for AnalysisPassError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

impl Display for AnalysisPassError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AnalysisPassError::CyclicDependency => write!(f, "Cyclic dependency detected"),
            AnalysisPassError::DuplicatePass => write!(f, "Duplicate passes detected"),
        }
    }
}

/// [`AnalysisPass`] manager.
///
/// The [`AnalysisPass`] resolves the dependency graph and invoke the registered [`AnalysisPass`]es
/// in topological order.
#[derive(Debug)]
pub struct AnalysisPassManager {
    dependency_graph: graphlib::Graph<boxed::Box<dyn AnalysisPass>>,
    root_analysis_pass_vert_id: graphlib::VertexId,
}

impl AnalysisPassManager {
    /// Create an empty [`AnalysisPassManager`].
    pub fn new() -> Self {
        /* Create empty graph */
        let mut graph = graphlib::Graph::new();

        /* Add initial root node */
        let root_analysis_pass: boxed::Box<dyn AnalysisPass> = boxed::Box::new(RootAnalysisPass {});
        let root_analysis_pass_vert_id = graph.add_vertex(root_analysis_pass);

        Self {
            dependency_graph: graph,
            root_analysis_pass_vert_id,
        }
    }

    /// Register new pass.
    ///
    /// # Panics
    /// Try to register a new (unique) pass at [`AnalysisPassManager`]. If a pass with the same
    /// [`AnalysisPassIdentifier` already exists or a cyclic dependency is recognized, the function
    /// will panic.
    pub fn register_analysis_pass(&mut self, pass: boxed::Box<dyn AnalysisPass>) {
        /* Check if similar pass already exists */
        if self
            .dependency_graph
            .values()
            .find(|other| other.as_ref() == pass.as_ref())
            .is_some()
        {
            panic!(
                "Unable to register analysis pass: {}",
                AnalysisPassError::DuplicatePass
            );
        }

        /* Add pass to graph */
        let curr_pass_id = pass.analysis_pass_identifier();
        let curr_required_pass_ids: collections::BTreeSet<AnalysisPassIdentifier> = pass
            .required_analysis_passes()
            .iter()
            .map(|id| *id)
            .collect();
        let curr_vert_id = self.dependency_graph.add_vertex(pass);

        /* Add edge from root analysis pass to pass */
        if let Err(_) = self
            .dependency_graph
            .add_edge_check_cycle(&self.root_analysis_pass_vert_id, &curr_vert_id)
        {
            panic!(
                "Unable to register analysis pass: {}",
                AnalysisPassError::CyclicDependency
            );
        }

        /* Resolve dependencies */
        let other_vert_ids: vec::Vec<_> = self.dependency_graph.vertices().cloned().collect();
        for other_vert_id in other_vert_ids {
            let other_pass = self.dependency_graph.fetch(&other_vert_id).unwrap();
            let other_pass_id = other_pass.analysis_pass_identifier();

            /* Do not try to resolve issues with yourself */
            if curr_pass_id == other_pass_id {
                continue;
            }

            let other_required_pass_ids: collections::BTreeSet<AnalysisPassIdentifier> = other_pass
                .required_analysis_passes()
                .iter()
                .map(|id| *id)
                .collect();

            /* Check curr requires other */
            if curr_required_pass_ids.contains(&other_pass_id) {
                if let Err(_) = self
                    .dependency_graph
                    .add_edge_check_cycle(&other_vert_id, &curr_vert_id)
                {
                    panic!(
                        "Unable to register analysis pass: {}",
                        AnalysisPassError::CyclicDependency
                    );
                }
            }

            /* Check other requires curr */
            if other_required_pass_ids.contains(&curr_pass_id) {
                if let Err(_) = self
                    .dependency_graph
                    .add_edge_check_cycle(&curr_vert_id, &other_vert_id)
                {
                    panic!(
                        "Unable to register analysis pass: {}",
                        AnalysisPassError::CyclicDependency
                    );
                }
            }
        }

        /* TODO: Handle multiple passes with required passes */
    }

    /// Run all register passes in topological order.
    pub fn run_passes(
        &mut self,
        jit: &mut jit::JITCompiler,
        func: function::FunctionRef,
    ) -> Result<(), AnalysisPassError> {
        /* The dependency graph must not contain a cycle */
        assert!(!self.dependency_graph.is_cyclic());

        let passes_vert_ids: vec::Vec<graphlib::VertexId> =
            self.dependency_graph.topo().map(|id| *id).collect();
        for pass_vert_id in passes_vert_ids.iter() {
            let pass = self.dependency_graph.fetch_mut(&pass_vert_id).unwrap();
            pass.run_analysis(jit, func.clone())?;
        }

        return Ok(());
    }
}
