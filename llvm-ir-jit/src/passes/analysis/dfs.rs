//! Analysis pass to perform stable Depth-First-Search.
use alloc::collections;
use alloc::vec;

use llvm_ir_parser::bitcode::basic_block;

use crate::analysis::cfg;
use crate::analysis::pass;
use crate::jit;
use crate::transformations::pass::TransformationPassIdentifier;

/// Assigned In-Order number.
pub type InOrderNum = usize;

/// Abstraction of stable Depth-First-Search Result.
///
/// The [Control-Flow-Graph](crate::analysis::cfg::CFG) is processed in a top-down manner and
/// strictly sorted by the basic block ID. This results in a stable DFS.
#[derive(Debug)]
pub struct DFS {
    pub(crate) list: vec::Vec<basic_block::BasicBlockRef>,
    pub(crate) table: collections::BTreeMap<basic_block::BasicBlockRef, InOrderNum>,
}

/// Immutable in-order iterator over result of DFS.
pub type DFSIter<'a> = alloc::slice::Iter<'a, basic_block::BasicBlockRef>;

/// Mutable in-order iterator over result of DFS.
pub type DFSIterMut<'a> = alloc::slice::IterMut<'a, basic_block::BasicBlockRef>;

impl DFS {
    /// Create an empty DFS result.
    pub fn new() -> Self {
        Self {
            list: vec::Vec::new(),
            table: collections::BTreeMap::new(),
        }
    }

    /// Returns an in-order number.
    pub fn get_in_order_num(&self, basic_block: basic_block::BasicBlockRef) -> InOrderNum {
        *self.table.get(&basic_block).unwrap()
    }

    /// Returns an in-order iterator over result of DFS.
    pub fn iter(&self) -> DFSIter<'_> {
        self.list.iter()
    }

    /// Returns an in-order (mutable) iterator over result of DFS.
    pub fn iter_mut(&mut self) -> DFSIterMut<'_> {
        self.list.iter_mut()
    }
}

/// Pass to perfrom Depth-First-Search on every function known to bitcode module.
#[derive(Debug)]
pub struct DFSPass {}

impl DFSPass {
    /// Create a new DFS pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl pass::AnalysisPass for DFSPass {
    fn analysis_pass_identifier(&self) -> pass::AnalysisPassIdentifier {
        return pass::AnalysisPassIdentifier::DFS;
    }

    fn required_analysis_passes(&self) -> &[pass::AnalysisPassIdentifier] {
        return &[pass::AnalysisPassIdentifier::CFG];
    }

    fn required_transformation_passes(&self) -> &[TransformationPassIdentifier] {
        &[]
    }

    fn run_analysis(
        &mut self,
        jit: &mut jit::JITCompiler,
        func: llvm_ir_parser::bitcode::function::FunctionRef,
    ) -> Result<(), pass::AnalysisPassError> {
        log::debug!("Running DFS pass on function '{}'", func);

        /* Get control flow graph */
        let cfg = jit.cfgs.get(&func).unwrap();

        /* Prepare DFS */
        let mut list = vec::Vec::with_capacity(cfg.successors.len());
        let mut table = collections::BTreeMap::new();

        /* Allocate evaluation stack */
        let mut eval_stack = vec::Vec::with_capacity(cfg.successors.len());
        eval_stack.push(cfg.get_entry());

        /* Perfom DFS */
        let mut in_order_num = 0;
        while let Some(basic_block) = eval_stack.pop() {
            /* Update result of DFS */
            list.push(basic_block.clone());
            table.insert(basic_block.clone(), in_order_num);

            if log::log_enabled!(log::Level::Debug) {
                let basic_block_id = basic_block.as_ref().get_id();
                let basic_block_name = match basic_block_id {
                    cfg::ENTRY_BASIC_BLOCK_ID => alloc::format!("ENTRY"),
                    cfg::EXIT_BASIC_BLOCK_ID => alloc::format!("EXIT"),
                    _ => alloc::format!("BasicBlock {}", basic_block_id),
                };

                log::debug!(
                    "Assigned in-order number of DFS to {}: {}",
                    basic_block_name,
                    in_order_num
                );
            }

            /* Increment in-order number */
            in_order_num += 1;

            /* Add to evaluation stack if necessary */
            let successors: collections::BTreeSet<_> =
                cfg.get_successors(basic_block.clone()).collect();
            for successor in successors.iter().rev() {
                if !table.contains_key(*successor) {
                    eval_stack.push((*successor).clone());
                }
            }
        }

        /* Create final result */
        let dfs = DFS { list, table };

        jit.dfs.insert(func.clone(), dfs);

        Ok(())
    }
}
