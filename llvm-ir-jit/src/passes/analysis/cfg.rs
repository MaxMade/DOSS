//! Analysis pass to construct Control-Flow-Graph (CFG).
//!
//! Based on `8.4.3 Flow Graphs` of `Compilers: Principles, Techniques, and Tools`.

use alloc::collections;
use alloc::collections::BTreeMap;
use core::fmt;

use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::basic_block::ENTRY_BASIC_BLOCK;
use crate::instructions::basic_block::EXIT_BASIC_BLOCK;
use crate::instructions::instruction::Instruction;
use crate::instructions::operand::Operand;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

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

        // while let Some(basic_block) = unprocessed_basic_blocks.pop_first() {

        //     for successor in self.get_successors(basic_block.clone()) {
        //         write!(writer, "  ")?;
        //         write_basic_block_name(writer, basic_block.clone())?;
        //         write!(writer, " -> ")?;
        //         write_basic_block_name(writer, successor.clone())?;
        //         writeln!(writer, ";")?;

        //         if !processed_basic_blocks.contains(successor) {
        //             unprocessed_basic_blocks.insert(successor.clone());
        //         }
        //     }
        // }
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
pub struct CFGPass {}

impl CFGPass {
    /// Create a new CFG pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for CFGPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::CFG];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lowering]
    }

    fn requires_invalidation(&self) -> bool {
        false
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        for func in &jit.lowered_functions {
            log::debug!("Running CFG pass on function '{}'", func.identifier);

            // Create an empty CFG
            let mut cfg = CFG::new();

            // Create lookup map from Label to BasicBlockID
            let mut label_to_basic_block_id = BTreeMap::new();
            for basic_block in &func.basic_blocks[1..func.basic_blocks.len() - 1] {
                let label = match basic_block.instructions.first() {
                    Some(Instruction::Label(label)) => label,
                    _ => panic!("First instruction of basic block must be a label!"),
                };

                log::trace!("{}: {}", basic_block.id, label);
                label_to_basic_block_id.insert(label, basic_block.id);
            }

            for (i, bb) in func.basic_blocks[1..func.basic_blocks.len() - 1]
                .iter()
                .enumerate()
            {
                let from_bb_id = bb.id;

                match bb.instructions.last() {
                    Some(Instruction::Jmp(jmp)) => {
                        if let Operand::Label(label) = jmp.get_target() {
                            let to_bb_id = *label_to_basic_block_id.get(&label).unwrap();
                            log::trace!("{} -> {}", from_bb_id, to_bb_id);
                            cfg.add_edge(from_bb_id, to_bb_id);
                        };

                        if let Some(_) = &jmp.get_condition() {
                            let next_bb = &func.basic_blocks[i + 2];
                            let to_bb_id = next_bb.id;
                            log::trace!("{} -> {}", from_bb_id, to_bb_id);
                            cfg.add_edge(from_bb_id, to_bb_id);
                        }
                    }

                    Some(Instruction::Ret(_)) => {
                        log::trace!("{} -> {}", from_bb_id, EXIT_BASIC_BLOCK.id);
                        cfg.add_edge(from_bb_id, EXIT_BASIC_BLOCK.id);
                    }
                    Some(instr) => panic!(
                        "Expected terminator as last instruction of a basic block (Got: {})",
                        instr
                    ),
                    None => panic!("Expected non-empty basic block"),
                }
            }

            if let Some(bb) = func.basic_blocks.get(1) {
                log::trace!("{} -> {}", ENTRY_BASIC_BLOCK.id, bb.id);
                cfg.add_edge(ENTRY_BASIC_BLOCK.id, bb.id);
            } else {
                log::trace!("{} -> {}", ENTRY_BASIC_BLOCK.id, EXIT_BASIC_BLOCK.id);
                cfg.add_edge(ENTRY_BASIC_BLOCK.id, EXIT_BASIC_BLOCK.id);
            }

            // Add CFG to JIT
            jit.cfgs.insert(func.identifier.clone(), cfg);
        }

        return Ok(());
    }
}
