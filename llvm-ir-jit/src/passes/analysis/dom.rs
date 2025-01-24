//! Analysis pass to span dominator tree.
//!
//! Based on `9.6.1 Dominators` of `Compilers: Principles, Techniques, and Tools`.

use core::marker::PhantomData;

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;

/// Abstraction of a Dominator Tree.
#[derive(Debug)]
pub struct DomTree {
    /// Lookup map: `BasicBlock` to its Dominator(s).
    pub doms: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>>,
    /// Lookup map: `BasicBlock` to its Immediate Dominator.
    pub idoms: BTreeMap<BasicBlockID, BasicBlockID>,

    /// Lookup map: `BasicBlock` to its dominated `BasicBlock`s.
    pub reverse_doms: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>>,
    /// Lookup map: `BasicBlock` to its dominated `BasicBlock`s.
    pub reverse_idoms: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>>,
}

impl DomTree {
    /// Create an empty Dominator Tree.
    pub fn new() -> Self {
        Self {
            doms: BTreeMap::new(),
            idoms: BTreeMap::new(),
            reverse_doms: BTreeMap::new(),
            reverse_idoms: BTreeMap::new(),
        }
    }
}
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::lowered::basic_block::BasicBlockID;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Pass to perfrom Dominator analysis on every function known to bitcode module.
#[derive(Debug)]
pub struct DomTreePass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> DomTreePass<Alloc, Asm> {
    /// Create a new DomTree pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for DomTreePass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::DOM];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        return &[
            PassIdentifier::Lowering,
            PassIdentifier::DCE,
            PassIdentifier::CFG,
            PassIdentifier::DFN,
        ];
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_index = match &target {
            PassTarget::Lowered(function_index) => function_index,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::DOM
            ),
        };
        let function = jit.lowered_functions.get(function_index).unwrap();

        // Early Out: do not perform any analysis on external functions
        if function.is_external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::DOM,
            function.identifier()
        );
        let mut doms = BTreeMap::new();
        let mut idoms = BTreeMap::new();

        // Get control flow graph
        let cfg = jit.cfgs.get(&function.get_idx()).unwrap();

        // Get DFS numbering
        let dfs = jit.dfn.get(&function.get_idx()).unwrap();

        // Create list of dominators
        for basic_block in function.basic_blocks() {
            //  Dom(n) = {n}
            let mut dom = BTreeSet::new();
            dom.insert(basic_block.get_id());
            doms.insert(basic_block.get_id(), dom);
        }

        //  Dom(n) = {N} where n in {N}/{n0}
        for basic_block in function.basic_blocks().skip(1) {
            doms.get_mut(&basic_block.get_id()).unwrap().extend(
                function
                    .basic_blocks()
                    .map(|basic_block| basic_block.get_id()),
            );
        }

        // Iterate till a fixed point is reached
        let mut changed = true;
        while changed {
            changed = false;

            for basic_block in function.basic_blocks().skip(1) {
                // Calculate intersection over Dom(p) for all p in pred(n)
                let mut intersection = BTreeSet::new();
                for pred in cfg.get_predecessors(basic_block.get_id()) {
                    if intersection.is_empty() {
                        intersection.extend(doms.get(pred).unwrap().iter());
                        continue;
                    }

                    intersection = BTreeSet::from_iter(
                        intersection.intersection(doms.get(pred).unwrap()).cloned(),
                    );
                }

                // Save old size to check for changes
                let old_size = doms.get(&basic_block.get_id()).unwrap().len();

                // Compution union over n and intersection
                intersection.insert(basic_block.get_id());
                doms.insert(basic_block.get_id(), intersection);

                let new_size = doms.get(&basic_block.get_id()).unwrap().len();
                changed |= old_size != new_size;
            }
        }

        // Dump result
        if log::log_enabled!(log::Level::Trace) {
            for (bb, doms) in doms.iter() {
                for dom in doms {
                    log::trace!("{} doms {}", dom, bb);
                }
            }
        }

        // Calculate immediate dominator
        for bb in function.basic_blocks().skip(1).map(|bb| bb.get_id()) {
            let (idom, _) = doms
                .get(&bb)
                .unwrap()
                .iter()
                .filter(|id| *id != &bb)
                .map(|id| (*id, dfs.get_in_order_num(*id)))
                .max_by(|(_, dfs_a), (_, dfs_b)| dfs_a.cmp(dfs_b))
                .unwrap();
            idoms.insert(bb, idom);
            log::trace!("{} idoms {}", idom, bb);
        }

        // Calculate reverse dominator(s)
        let mut reverse_doms: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>> = BTreeMap::new();
        for (bb, doms) in &doms {
            for dom in doms {
                match reverse_doms.get_mut(dom) {
                    Some(rdoms) => {
                        rdoms.insert(*bb);
                    }
                    None => {
                        let mut rdoms = BTreeSet::new();
                        rdoms.insert(*bb);
                        reverse_doms.insert(*dom, rdoms);
                    }
                }
            }
        }

        // Calculate reverse immediate dominator(s)
        let mut reverse_idoms: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>> = BTreeMap::new();
        for (bb, idom) in &idoms {
            match reverse_idoms.get_mut(idom) {
                Some(rdoms) => {
                    rdoms.insert(*bb);
                }
                None => {
                    let mut rdoms = BTreeSet::new();
                    rdoms.insert(*bb);
                    reverse_idoms.insert(*idom, rdoms);
                }
            }
        }

        jit.doms.insert(
            function.get_idx(),
            DomTree {
                doms,
                idoms,
                reverse_doms,
                reverse_idoms,
            },
        );

        Ok(target)
    }
}
