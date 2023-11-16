//! Analysis pass to span dominator tree.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::analysis::pass;
use crate::jit;
use crate::transformations::pass::TransformationPassIdentifier;

/// Abstraction of a Dominator Tree.
#[derive(Debug)]
pub struct DomTree {}

impl DomTree {
    /// Create an empty Dominator Tree.
    pub fn new() -> Self {
        Self {}
    }
}

/// Pass to perfrom Depth-First-Search on every function known to bitcode module.
#[derive(Debug)]
pub struct DomTreePass {}

impl DomTreePass {
    /// Create a new DomTree pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl pass::AnalysisPass for DomTreePass {
    fn analysis_pass_identifier(&self) -> pass::AnalysisPassIdentifier {
        return pass::AnalysisPassIdentifier::DOM;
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
        log::debug!("Running DomTree pass on function '{}'", func);

        // Get control flow graph
        let cfg = jit.cfgs.get(&func).unwrap();

        // Cet list of basic blocks without ENTRY.
        let mut basic_blocks = Vec::from_iter(func.as_ref().basic_blocks.iter().cloned());
        basic_blocks.push(cfg.get_exit());

        //  Dom(n_0) = {n_0}
        let mut doms = BTreeMap::new();
        let mut dom = BTreeSet::new();
        dom.insert(cfg.get_entry().clone());
        let prev = doms.insert(cfg.get_entry(), dom);
        assert!(prev.is_none());

        //  Dom(n) = {N} where n in {N}/{n0}
        for curr_basic_block in basic_blocks.iter() {
            let mut dom = BTreeSet::new();
            dom.insert(cfg.get_entry().clone());

            let prev = doms.insert(curr_basic_block.clone(), dom);
            assert!(prev.is_none());

            doms.get_mut(curr_basic_block)
                .unwrap()
                .extend(basic_blocks.iter().cloned());
        }

        // Iterate till a fixed point is reached
        let mut changed = true;
        while changed {
            changed = false;

            for basic_block in basic_blocks.iter() {
                // Calculate intersection over Dom(p) for all p in pred(n)
                let mut intersection = BTreeSet::new();
                for pred in cfg.get_predecessors(basic_block.clone()) {
                    if intersection.is_empty() {
                        intersection.extend(doms.get(pred).unwrap().iter().cloned());
                        continue;
                    }

                    intersection = BTreeSet::from_iter(
                        intersection.intersection(doms.get(pred).unwrap()).cloned(),
                    );
                }

                // Save old size to check for changes
                let old_size = doms.get(basic_block).unwrap().len();

                // Compution union over n and intersection
                intersection.insert(basic_block.clone());
                doms.insert(basic_block.clone(), intersection);

                let new_size = doms.get(basic_block).unwrap().len();

                changed |= old_size != new_size;
            }
        }

        todo!();
    }
}
