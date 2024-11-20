//!  pass to perform stable Depth-First-Search.
//! Based on `9.6.2 Depth-First Ordering` of `Compilers: Principles, Techniques, and Tools`.
use core::marker::PhantomData;

use alloc::collections;
use alloc::vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::jit::JITCompiler;
use crate::lowered::basic_block::BasicBlock;
use crate::lowered::basic_block::BasicBlockID;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Assigned In-Order number.
pub type InOrderNum = usize;

/// Abstraction of stable Depth-First-Search Result.
///
/// The [Control-Flow-Graph](crate::passes::analysis::cfg::CFG) is processed in a top-down manner
/// and strictly sorted by the basic block ID. This results in a stable DFS.
#[derive(Debug)]
pub struct DFS {
    pub(crate) list: vec::Vec<BasicBlockID>,
    pub(crate) table: collections::BTreeMap<BasicBlockID, InOrderNum>,
}

/// Immutable in-order iterator over result of DFS.
pub type DFSIter<'a> = alloc::slice::Iter<'a, BasicBlockID>;

/// Mutable in-order iterator over result of DFS.
pub type DFSIterMut<'a> = alloc::slice::IterMut<'a, BasicBlockID>;

impl DFS {
    /// Create an empty DFS result.
    pub fn new() -> Self {
        Self {
            list: vec::Vec::new(),
            table: collections::BTreeMap::new(),
        }
    }

    /// Returns an in-order number.
    pub fn get_in_order_num(&self, basic_block: BasicBlockID) -> InOrderNum {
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
pub struct DFSPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> DFSPass<Alloc, Asm> {
    /// Create a new DFS pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for DFSPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::DFS];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        return &[
            PassIdentifier::CFG,
            PassIdentifier::DCE,
            PassIdentifier::Lowering,
        ];
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_index = match &target {
            PassTarget::Lowered(function_index) => function_index,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::DFS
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

        /* Get control flow graph */
        let cfg = jit.cfgs.get(&function.get_idx()).unwrap();

        /* Prepare DFS */
        let mut list = vec::Vec::with_capacity(cfg.successors.len());
        let mut table = collections::BTreeMap::new();

        /* Allocate evaluation stack */
        let mut eval_stack = vec::Vec::with_capacity(cfg.successors.len());
        eval_stack.push(BasicBlock::ENTRY.get_id());

        /* Perfom DFS */
        let mut in_order_num = 0;
        while let Some(basic_block) = eval_stack.pop() {
            /* Update result of DFS */
            list.push(basic_block.clone());
            table.insert(basic_block.clone(), in_order_num);

            log::trace!(
                "Assigned in-order number of DFS to {}: {}",
                basic_block,
                in_order_num
            );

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
        jit.dfs.insert(function.get_idx(), dfs);

        Ok(target)
    }
}
