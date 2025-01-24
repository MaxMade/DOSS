//! Pass to calcualte Depth-First Numbering
//! Based on `9.6.2 Depth-First Ordering` of `Compilers: Principles, Techniques, and Tools`.
use core::marker::PhantomData;

use alloc::collections;
use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::lowered::basic_block::BasicBlockID;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Assigned In-Order number.
pub type InOrderNum = usize;

/// Abstraction of stable Depth-First-Numbering Result.
///
/// The [Control-Flow-Graph](crate::passes::analysis::cfg::CFG) is processed in a top-down manner
/// and strictly sorted by the basic block ID. This results in a stable DFN.
#[derive(Debug)]
pub struct DFN {
    pub(crate) list: vec::Vec<BasicBlockID>,
    pub(crate) table: collections::BTreeMap<BasicBlockID, InOrderNum>,
}

/// Immutable in-order iterator over result of DFN.
pub type DFNIter<'a> = alloc::slice::Iter<'a, BasicBlockID>;

/// Mutable in-order iterator over result of DFN.
pub type DFNIterMut<'a> = alloc::slice::IterMut<'a, BasicBlockID>;

impl DFN {
    /// Create an empty DFN result.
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

    /// Returns an in-order iterator over result of DFN.
    pub fn iter(&self) -> DFNIter<'_> {
        self.list.iter()
    }

    /// Returns an in-order (mutable) iterator over result of DFN.
    pub fn iter_mut(&mut self) -> DFNIterMut<'_> {
        self.list.iter_mut()
    }
}

/// Pass to perfrom Depth-First-Numbering on every function known to bitcode module.
#[derive(Debug)]
pub struct DFNPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> DFNPass<Alloc, Asm> {
    /// Create a new DFN pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for DFNPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::DFN];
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
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_index = match &target {
            PassTarget::Lowered(function_index) => function_index,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::DFN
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

        /* Calculate depth-first numbering */
        let mut visited = BTreeSet::new();
        let mut result = Vec::new();
        let mut working_set = Vec::new();
        working_set.push(BasicBlockID::ENTRY);
        while let Some(basic_block) = working_set.pop() {
            if visited.contains(&basic_block) {
                result.push(basic_block);
                continue;
            }

            visited.insert(basic_block);

            working_set.push(basic_block);
            for successsor in cfg.get_successors(basic_block) {
                if !visited.contains(successsor) {
                    working_set.push(*successsor);
                }
            }
        }
        result.reverse();
        let list = result;
        let table: BTreeMap<_, _> = list.iter().enumerate().map(|(i, bb)| (*bb, i)).collect();

        /* Create final result */
        let dfn = DFN { list, table };
        jit.dfn.insert(function.get_idx(), dfn);

        Ok(target)
    }
}
