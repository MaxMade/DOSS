//! Analysis pass to construct Control-Flow-Graph (CFG).

use alloc::collections;
use core::fmt;
use llvm_ir_parser::bitcode::basic_block;
use llvm_ir_parser::bitcode::function;
use llvm_ir_parser::bitcode::instructions::instruction::TerminatorInstruction;

use crate::analysis::pass;
use crate::jit;
use crate::transformations::pass::TransformationPassIdentifier;

pub(crate) const ENTRY_BASIC_BLOCK_ID: usize = usize::MAX - 1;
pub(crate) const EXIT_BASIC_BLOCK_ID: usize = usize::MAX - 2;

/// Abstraction of Control-Flow-Graph for one particular function.
#[derive(Debug)]
pub struct CFG {
    empty_set: collections::BTreeSet<basic_block::BasicBlockRef>,

    entry_basic_block: basic_block::BasicBlockRef,

    exit_basic_block: basic_block::BasicBlockRef,

    pub(crate) successors: collections::BTreeMap<
        basic_block::BasicBlockRef,
        collections::BTreeSet<basic_block::BasicBlockRef>,
    >,
    pub(crate) predecessors: collections::BTreeMap<
        basic_block::BasicBlockRef,
        collections::BTreeSet<basic_block::BasicBlockRef>,
    >,
}

impl CFG {
    /// Create a empty CFG.
    pub fn new() -> Self {
        Self {
            empty_set: collections::BTreeSet::new(),
            entry_basic_block: basic_block::BasicBlockRef::new(basic_block::BasicBlock::new(
                ENTRY_BASIC_BLOCK_ID,
            )),
            exit_basic_block: basic_block::BasicBlockRef::new(basic_block::BasicBlock::new(
                EXIT_BASIC_BLOCK_ID,
            )),
            successors: collections::BTreeMap::new(),
            predecessors: collections::BTreeMap::new(),
        }
    }

    /// Return special entry basic block.
    pub fn get_entry(&self) -> basic_block::BasicBlockRef {
        self.entry_basic_block.clone()
    }

    /// Check if `basic_block` is special entry basic block.
    pub fn is_entry(&self, basic_block: basic_block::BasicBlockRef) -> bool {
        basic_block.as_ref().get_id() == ENTRY_BASIC_BLOCK_ID
    }

    /// Return special exit basic block.
    pub fn get_exit(&self) -> basic_block::BasicBlockRef {
        self.exit_basic_block.clone()
    }

    /// Check if `basic_block` is special exit basic block.
    pub fn is_exit(&self, basic_block: basic_block::BasicBlockRef) -> bool {
        basic_block.as_ref().get_id() == EXIT_BASIC_BLOCK_ID
    }

    /// Dump Control-Flow-Graph in [dot](https://www.graphviz.org/doc/info/lang.html) format.
    pub fn dump_dot<Writer: fmt::Write>(&self, writer: &mut Writer) -> fmt::Result {
        let mut unprocessed_basic_blocks = collections::BTreeSet::new();
        unprocessed_basic_blocks.insert(self.entry_basic_block.clone());

        let mut processed_basic_blocks = collections::BTreeSet::new();

        let write_basic_block_name =
            |writer: &mut Writer, basic_block: basic_block::BasicBlockRef| -> fmt::Result {
                if self.is_entry(basic_block.clone()) {
                    write!(writer, "ENTRY")
                } else if self.is_exit(basic_block.clone()) {
                    write!(writer, "EXIT")
                } else {
                    write!(writer, "BasicBlock{}", basic_block.as_ref().get_id())
                }
            };

        writeln!(writer, "digraph G {{")?;
        writeln!(writer, "  ENTRY [shape=Mdiamond];")?;
        writeln!(writer, "  EXIT [shape=Msquare];")?;

        while let Some(basic_block) = unprocessed_basic_blocks.pop_first() {
            processed_basic_blocks.insert(basic_block.clone());

            for successor in self.get_successors(basic_block.clone()) {
                write!(writer, "  ")?;
                write_basic_block_name(writer, basic_block.clone())?;
                write!(writer, " -> ")?;
                write_basic_block_name(writer, successor.clone())?;
                writeln!(writer, ";")?;

                if !processed_basic_blocks.contains(successor) {
                    unprocessed_basic_blocks.insert(successor.clone());
                }
            }
        }

        writeln!(writer, "}}")?;
        Ok(())
    }

    /// Add an edge from `predecessor` to `successor` im CFG.
    fn add_edge(
        &mut self,
        predecessor: basic_block::BasicBlockRef,
        successor: basic_block::BasicBlockRef,
    ) {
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
        basic_block: basic_block::BasicBlockRef,
    ) -> collections::btree_set::Iter<'_, basic_block::BasicBlockRef> {
        if let Some(successors) = self.successors.get(&basic_block) {
            return successors.iter();
        }

        return self.empty_set.iter();
    }

    /// Get an iterator to `predecessors` for provided basic block.
    pub fn get_predecessors(
        &self,
        basic_block: basic_block::BasicBlockRef,
    ) -> collections::btree_set::Iter<'_, basic_block::BasicBlockRef> {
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

impl pass::AnalysisPass for CFGPass {
    fn analysis_pass_identifier(&self) -> pass::AnalysisPassIdentifier {
        return pass::AnalysisPassIdentifier::CFG;
    }

    fn required_analysis_passes(&self) -> &[pass::AnalysisPassIdentifier] {
        &[]
    }

    fn required_transformation_passes(&self) -> &[TransformationPassIdentifier] {
        &[]
    }

    fn run_analysis(
        &mut self,
        jit: &mut jit::JITCompiler,
        func: function::FunctionRef,
    ) -> Result<(), pass::AnalysisPassError> {
        log::debug!("Running CFG pass on function '{}'", func);

        /* Create an empty CFG */
        let mut cfg = CFG::new();

        /* Add edge: ENTRY -> First basic block */
        let first_basic_block = func.as_ref().basic_blocks.first().unwrap().clone();
        cfg.add_edge(cfg.get_entry(), first_basic_block.clone());
        log::debug!(
            "Add edge in CFG from Entry to BasicBlock {}",
            first_basic_block.as_ref().get_id()
        );

        /* Iterate over all basic blocks */
        for basic_block in func.as_ref().basic_blocks.iter() {
            /* Get the last instruction of the basic block (aka. terminator instruction) */
            let terminator = basic_block.as_ref().instructions.last().unwrap().clone();
            assert!(terminator.as_ref().is_terminator());

            /* Add necessary edges */
            match &*terminator.clone().as_ref() {
                llvm_ir_parser::bitcode::instructions::instruction::Instruction::Ret(_) => {
                    cfg.add_edge(basic_block.clone(), cfg.get_exit());
                    log::debug!(
                        "Add edge in CFG from BasicBlock {} to EXIT",
                        basic_block.as_ref().get_id()
                    );
                }
                llvm_ir_parser::bitcode::instructions::instruction::Instruction::Br(br) => {
                    if let Some(basic_block_id) = br.dst_label {
                        let successor = func
                            .as_ref()
                            .basic_blocks
                            .iter()
                            .find(|basic_block| basic_block.as_ref().get_id() == basic_block_id)
                            .unwrap()
                            .clone();
                        cfg.add_edge(basic_block.clone(), successor.clone());
                        log::debug!(
                            "Add edge in CFG from BasicBlock {} to BasicBlock {}",
                            basic_block.as_ref().get_id(),
                            successor.as_ref().get_id()
                        );
                    }

                    if let Some(basic_block_id) = br.if_true_dst_label {
                        let successor = func
                            .as_ref()
                            .basic_blocks
                            .iter()
                            .find(|basic_block| basic_block.as_ref().get_id() == basic_block_id)
                            .unwrap()
                            .clone();
                        cfg.add_edge(basic_block.clone(), successor.clone());
                        log::debug!(
                            "Add edge in CFG from BasicBlock {} to BasicBlock {}",
                            basic_block.as_ref().get_id(),
                            successor.as_ref().get_id()
                        );
                    }

                    if let Some(basic_block_id) = br.if_false_dst_label {
                        let successor = func
                            .as_ref()
                            .basic_blocks
                            .iter()
                            .find(|basic_block| basic_block.as_ref().get_id() == basic_block_id)
                            .unwrap()
                            .clone();
                        cfg.add_edge(basic_block.clone(), successor.clone());
                        log::debug!(
                            "Add edge in CFG from BasicBlock {} to BasicBlock {}",
                            basic_block.as_ref().get_id(),
                            successor.as_ref().get_id()
                        );
                    }
                }
                llvm_ir_parser::bitcode::instructions::instruction::Instruction::Switch(switch) => {
                    for basic_block_id in switch.labels.iter() {
                        let successor = func
                            .as_ref()
                            .basic_blocks
                            .iter()
                            .find(|basic_block| basic_block.as_ref().get_id() == *basic_block_id)
                            .unwrap()
                            .clone();
                        cfg.add_edge(basic_block.clone(), successor.clone());
                        log::debug!(
                            "Add edge in CFG from BasicBlock {} to BasicBlock {}",
                            basic_block.as_ref().get_id(),
                            successor.as_ref().get_id()
                        );
                    }

                    let successor = func
                        .as_ref()
                        .basic_blocks
                        .iter()
                        .find(|basic_block| basic_block.as_ref().get_id() == switch.default_label)
                        .unwrap()
                        .clone();
                    cfg.add_edge(basic_block.clone(), successor);
                }
                llvm_ir_parser::bitcode::instructions::instruction::Instruction::Unreachable(_) => {
                    cfg.add_edge(basic_block.clone(), cfg.get_exit());
                }
                _ => {
                    panic!(
                        "Expected terminator instruction at end of basic block (Got: {})!",
                        terminator
                    );
                }
            }
        }

        /* Add CFG to JIT */
        jit.cfgs.insert(func, cfg);

        return Ok(());
    }
}
