//! Analysis pass to identify lifetime of virtual registers.
//!
//! Based on `Linear Scan Register Allocation on SSA Form` of Wimmer et al.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::operand::Operand;
use crate::instructions::operand::VirtualRegister;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// `i`th instruction of the function.
pub type Line = usize;

/// Abstraction of Lifetime information for virtual registers within a single function.
#[derive(Debug)]
pub struct Lifetime {
    /// Lookup map for live variables at the beginning of the corresponding basic block.
    pub(crate) pre_basic_block_live_vars: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>>,

    /// Lookup map for live variables at the end of the corresponding basic block.
    pub(crate) post_basic_block_live_vars: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>>,

    /// Lookup map for live variables for each `Line` (ith instruction of function).
    pub(crate) live_vars_per_line: BTreeMap<Line, BTreeSet<VirtualRegister>>,
}

impl Lifetime {
    /// Create a empty Lifetime.
    pub fn new() -> Self {
        Self {
            pre_basic_block_live_vars: BTreeMap::new(),
            post_basic_block_live_vars: BTreeMap::new(),
            live_vars_per_line: BTreeMap::new(),
        }
    }
}

/// Pass to gather lifetime information for each function known to bitcode module.
#[derive(Debug)]
pub struct LifetimePass {}

impl LifetimePass {
    /// Create a new Lifetime pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for LifetimePass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::Lifetime];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lowering, PassIdentifier::CFG]
    }

    fn requires_invalidation(&self) -> bool {
        false
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        for func in &jit.lowered_functions {
            log::debug!("Running Lifetime pass on function '{}'", func.identifier);

            let cfg = jit.cfgs.get(&func.identifier).unwrap();

            // Calculate current line
            let mut line = 0;
            for basic_block in func.basic_blocks.iter() {
                for _ in basic_block.instructions.iter() {
                    line += 1;
                }
            }

            // Prepare sets
            let mut pre_basic_block_live_vars: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>> =
                BTreeMap::new();
            for basic_block in func.basic_blocks.iter() {
                pre_basic_block_live_vars.insert(basic_block.id, BTreeSet::new());
            }

            let mut post_basic_block_live_vars: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>> =
                BTreeMap::new();
            for basic_block in func.basic_blocks.iter() {
                post_basic_block_live_vars.insert(basic_block.id, BTreeSet::new());
            }

            let mut live_vars_per_line: BTreeMap<Line, BTreeSet<VirtualRegister>> = BTreeMap::new();
            for i in 1..=line {
                let line: Line = i;
                live_vars_per_line.insert(line, BTreeSet::new());
            }

            // Calculate lifetimes
            for basic_block in func.basic_blocks.iter().rev() {
                // The initial set at the end of `basic_block` is the union of all registers live
                // at the beginning of its successors
                if let Some(successors) = cfg.successors.get(&basic_block.id) {
                    for successor in successors {
                        post_basic_block_live_vars
                            .get_mut(&basic_block.id)
                            .unwrap()
                            .extend(
                                pre_basic_block_live_vars
                                    .get(successor)
                                    .unwrap()
                                    .iter()
                                    .cloned(),
                            );
                    }
                }

                // TODO: Each `phi` functions of the successors contribute to the initial live
                // set. For each phi function, the input operand corresponding to `basic_block` is
                // added to the live set.
                if let Some(successors) = cfg.successors.get(&basic_block.id) {
                    for successor in successors {
                        log::warn!("TODO: Examine instructions of successor ({}) to handle phi instructions correclty!", successor);
                    }
                }

                log::trace!(
                    "Set of live variables at end of basic block {}: [{}]",
                    basic_block.id,
                    post_basic_block_live_vars
                        .get(&basic_block.id)
                        .unwrap()
                        .iter()
                        .map(|id| (*id).to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                );

                // Copy lifetime information for last line of basic block from calcualted set
                if let Some(live_vars) = live_vars_per_line.get_mut(&line) {
                    live_vars.extend(
                        post_basic_block_live_vars
                            .get(&basic_block.id)
                            .unwrap()
                            .iter()
                            .cloned(),
                    );
                }

                for instruction in basic_block.instructions.iter().rev() {
                    let mut defined_virt_regs = BTreeSet::new();

                    // An output operand (definition of a virtual register) ends the lifetime
                    // interval (marking its actual beginning).
                    //
                    // An input operand (use of a virtual register) starts a new lifetime interval
                    // (marking its actual end).
                    match instruction {
                        crate::instructions::instruction::Instruction::Add(add) => {
                            if let Operand::VirtualRegister(src) = &add.src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &add.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Call(call) => {
                            for parameter in call.parameters.iter() {
                                if let Operand::VirtualRegister(src) = parameter {
                                    live_vars_per_line
                                        .get_mut(&line)
                                        .unwrap()
                                        .insert(src.clone());
                                }
                            }

                            if let Operand::VirtualRegister(dst) = &call.target {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Cmp(cmp) => {
                            if let Operand::VirtualRegister(left_src) = &cmp.left_src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(left_src.clone());
                            }

                            if let Operand::VirtualRegister(right_src) = &cmp.right_src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(right_src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &cmp.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Jmp(jmp) => {
                            if let Some(Operand::VirtualRegister(condition)) = &jmp.condition {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(condition.clone());
                            }

                            if let Operand::VirtualRegister(target) = &jmp.target {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(target.clone());
                                defined_virt_regs.insert(target.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Label(_) => {
                            // Nothing to do here!
                        }
                        crate::instructions::instruction::Instruction::Lea(lea) => {
                            if let Operand::VirtualRegister(src) = &lea.src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &lea.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Mov(mov) => {
                            if let Operand::VirtualRegister(src) = &mov.src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &mov.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::MovSx(mov) => {
                            if let Operand::VirtualRegister(src) = &mov.src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &mov.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::MovZx(mov) => {
                            if let Operand::VirtualRegister(src) = &mov.src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &mov.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Ret(_) => {
                            // Nothing to here!
                        }
                        crate::instructions::instruction::Instruction::Sub(sub) => {
                            if let Operand::VirtualRegister(src) = &sub.src {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(src.clone());
                            }

                            if let Operand::VirtualRegister(dst) = &sub.dst {
                                live_vars_per_line
                                    .get_mut(&line)
                                    .unwrap()
                                    .insert(dst.clone());
                                defined_virt_regs.insert(dst.clone());
                            }
                        }
                        crate::instructions::instruction::Instruction::Phi(_) => {
                            // Nothing to do here!
                        }
                    }

                    log::trace!(
                        "Set of live variables at line {} of basic block {}: [{}]",
                        line,
                        basic_block.id,
                        live_vars_per_line[&line]
                            .iter()
                            .map(|id| (*id).to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );

                    // Copy lifetime information for next line from current one
                    let next_line_live_vars: Vec<_> = live_vars_per_line
                        .get(&line)
                        .unwrap()
                        .iter()
                        .filter(|var| !defined_virt_regs.contains(var))
                        .cloned()
                        .collect();
                    if let Some(live_vars) = live_vars_per_line.get_mut(&(line - 1)) {
                        live_vars.extend(next_line_live_vars.into_iter());
                    };
                    defined_virt_regs.clear();

                    // Handle next line
                    line -= 1;
                }

                // Copy lifetime information
                post_basic_block_live_vars
                    .get_mut(&basic_block.id)
                    .unwrap()
                    .extend(
                        live_vars_per_line
                            .get_mut(&Line::max(line, 1))
                            .unwrap()
                            .iter()
                            .cloned(),
                    );
            }

            let lifetime = Lifetime {
                pre_basic_block_live_vars,
                post_basic_block_live_vars,
                live_vars_per_line,
            };

            jit.lifetimes.insert(func.identifier.clone(), lifetime);
        }
        return Ok(());
    }
}
