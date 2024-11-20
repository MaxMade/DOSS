//! Analysis pass to construct Control-Flow-Graph (CFG).
//!
//! Based on `8.4.3 Flow Graphs` of `Compilers: Principles, Techniques, and Tools`.

use alloc::collections;
use alloc::collections::BTreeMap;
use core::fmt;
use core::marker::PhantomData;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::jit::JITCompiler;
use crate::lowered::basic_block::BasicBlock;
use crate::lowered::basic_block::BasicBlockID;
use crate::lowered::instruction::Instruction;
use crate::lowered::operand::Operand;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Abstraction of Control-Flow-Graph for one particular function.
#[derive(Debug)]
pub struct CFG {
    empty_set: collections::BTreeSet<BasicBlockID>,
    /// Get successors for given `BasicBlockID`.
    pub successors: collections::BTreeMap<BasicBlockID, collections::BTreeSet<BasicBlockID>>,
    /// Get predecessors for given `BasicBlockID`.
    pub predecessors: collections::BTreeMap<BasicBlockID, collections::BTreeSet<BasicBlockID>>,
}

impl CFG {
    /// Create a empty CFG.
    pub fn new() -> Self {
        Self {
            empty_set: collections::BTreeSet::new(),
            successors: collections::BTreeMap::new(),
            predecessors: collections::BTreeMap::new(),
        }
    }

    /// Dump Control-Flow-Graph in [dot](https://www.graphviz.org/doc/info/lang.html) format.
    pub fn dump_dot<Writer: fmt::Write>(&self, writer: &mut Writer) -> fmt::Result {
        writeln!(writer, "digraph G {{")?;
        writeln!(writer, "  ENTRY [shape=Mdiamond];")?;
        writeln!(writer, "  EXIT [shape=Msquare];")?;

        for (pred, succs) in self.successors.iter() {
            for succ in succs {
                writeln!(writer, "{} -> {};", pred, succ)?;
            }
        }

        Ok(())
    }

    /// Add an edge from `predecessor` to `successor` im CFG.
    fn add_edge(&mut self, predecessor: BasicBlockID, successor: BasicBlockID) {
        match self.successors.get_mut(&predecessor) {
            Some(successors) => {
                successors.insert(successor.clone());
            }
            None => {
                let mut successors = collections::BTreeSet::new();
                successors.insert(successor.clone());
                self.successors.insert(predecessor.clone(), successors);
            }
        };

        match self.predecessors.get_mut(&successor) {
            Some(predecessors) => {
                predecessors.insert(predecessor);
            }
            None => {
                let mut predecessors = collections::BTreeSet::new();
                predecessors.insert(predecessor);
                self.predecessors.insert(successor, predecessors);
            }
        };
    }

    /// Get an iterator to `successors` for provided basic block.
    pub fn get_successors(
        &self,
        basic_block: BasicBlockID,
    ) -> collections::btree_set::Iter<'_, BasicBlockID> {
        if let Some(successors) = self.successors.get(&basic_block) {
            return successors.iter();
        }

        return self.empty_set.iter();
    }

    /// Get an iterator to `predecessors` for provided basic block.
    pub fn get_predecessors(
        &self,
        basic_block: BasicBlockID,
    ) -> collections::btree_set::Iter<'_, BasicBlockID> {
        if let Some(predecessors) = self.predecessors.get(&basic_block) {
            return predecessors.iter();
        }

        return self.empty_set.iter();
    }
}

/// Pass to construct control flow graph of every function known to bitcode module.
#[derive(Debug)]
pub struct CFGPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> CFGPass<Alloc, Asm> {
    /// Create a new CFG pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for CFGPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::CFG];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lowering]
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
                PassIdentifier::CFG
            ),
        };
        let function = jit.lowered_functions.get(function_index).unwrap();

        // Early Out: do not perform any analysis on external functions
        if function.is_external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::CFG,
            function.identifier()
        );

        // Create an empty CFG
        let mut cfg = CFG::new();

        // Create lookup map from Label to BasicBlockID
        let mut label_to_basic_block_id = BTreeMap::new();
        for basic_block in function.regular_basic_blocks() {
            let label = basic_block.label();

            log::trace!("{}: {}", basic_block.get_id(), label);
            label_to_basic_block_id.insert(label, basic_block.get_id());
        }

        let mut basic_blocks_iter = function.regular_basic_blocks().peekable();
        while let Some(bb) = basic_blocks_iter.next() {
            let from_bb_id = bb.get_id();

            match bb.terminator() {
                Some(Instruction::Jmp(jmp)) => {
                    if let Operand::Label(label) = jmp.get_target() {
                        let to_bb_id = *label_to_basic_block_id.get(&label).unwrap();
                        log::trace!("{} -> {}", from_bb_id, to_bb_id);
                        cfg.add_edge(from_bb_id, to_bb_id);
                    };

                    if let Some(_) = &jmp.get_predicate() {
                        let next_bb = basic_blocks_iter.peek().unwrap();
                        let to_bb_id = next_bb.get_id();
                        log::trace!("{} -> {}", from_bb_id, to_bb_id);
                        cfg.add_edge(from_bb_id, to_bb_id);
                    }
                }

                Some(Instruction::Ret(_)) => {
                    log::trace!("{} -> {}", from_bb_id, BasicBlock::EXIT.get_id());
                    cfg.add_edge(from_bb_id, BasicBlock::EXIT.get_id());
                }
                Some(Instruction::Unreachable(_)) => {
                    log::trace!("{} -> {}", from_bb_id, BasicBlock::EXIT.get_id());
                    cfg.add_edge(from_bb_id, BasicBlock::EXIT.get_id());
                }
                Some(instr) => panic!(
                    "Expected terminator as last instruction of a basic block (Got: {})",
                    instr
                ),
                None => panic!("Expected non-empty basic block"),
            }
        }

        if let Some(bb) = function.regular_basic_blocks().next() {
            log::trace!("{} -> {}", BasicBlock::ENTRY.get_id(), bb.get_id());
            cfg.add_edge(BasicBlock::ENTRY.get_id(), bb.get_id());
        }

        // Add mandatory edge from ENTRY to EXIT
        log::trace!(
            "{} -> {}",
            BasicBlock::ENTRY.get_id(),
            BasicBlock::EXIT.get_id()
        );
        cfg.add_edge(BasicBlock::ENTRY.get_id(), BasicBlock::EXIT.get_id());

        // Add CFG to JIT
        jit.cfgs.insert(function.get_idx(), cfg);

        return Ok(target);
    }
}
