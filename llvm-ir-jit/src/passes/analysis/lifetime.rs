//! Analysis pass to identify lifetime of virtual registers.
//!
//! Based on `Linear Scan Register Allocation on SSA Form` of Wimmer et al.

use core::fmt::Display;

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;
use crate::instructions::operand::VirtualRegister;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// `i`th (starting at `0`) instruction of the function.
pub type Line = usize;

/// Abstraction of lifetime range
#[derive(Debug, Clone, Copy)]
pub struct Range {
    /// Start of range (inclusive)
    pub from: Line,
    /// End of range (inclusive)
    pub to: Line,
}

impl Display for Range {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} - {}", self.from, self.to)
    }
}

impl PartialEq for Range {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from && self.to == other.to
    }
}

impl Eq for Range {}

impl PartialOrd for Range {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.from.partial_cmp(&other.from)
    }
}

impl Ord for Range {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.from.cmp(&other.from)
    }
}

impl Range {
    /// Create a new range
    pub fn new(from: Line, to: Line) -> Self {
        Self { from, to }
    }

    /// Get `from`.
    pub fn get_from(&self) -> Line {
        self.from.clone()
    }

    /// Set `from`.
    pub fn set_from(&mut self, from: Line) {
        self.from = from;
    }

    /// Get `to`.
    pub fn get_to(&self) -> Line {
        self.to.clone()
    }

    /// Set `to`.
    pub fn set_to(&mut self, to: Line) {
        self.to = to;
    }

    /// Check if `Range` covers `Line`.
    pub fn contains(&self, line: Line) -> bool {
        self.from <= line && line <= self.to
    }
}

/// Abstraction of Lifetime information for virtual registers within a single function.
#[derive(Debug)]
pub struct Lifetime {
    /// Lookup map for virtual registers to lifetime ranges.
    pub(crate) life_times: BTreeMap<VirtualRegister, Vec<Range>>,
}

impl Lifetime {
    /// Create a empty Lifetime.
    pub fn new() -> Self {
        Self {
            life_times: BTreeMap::new(),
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
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::Loops,
        ]
    }

    fn requires_invalidation(&self) -> bool {
        false
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        for func in &jit.lowered_functions {
            log::debug!("Running Lifetime pass on function '{}'", func.identifier);

            let cfg = jit.cfgs.get(&func.identifier).unwrap();
            let loops = jit.loops.get(&func.identifier).unwrap();

            // Prepare sets
            let mut intervals: BTreeMap<VirtualRegister, Vec<Range>> = BTreeMap::new();
            for virt_register in func.virtual_registers() {
                intervals.insert(virt_register.clone(), Vec::new());
            }

            let mut live_in: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>> = BTreeMap::new();
            for basic_block in func.basic_blocks() {
                live_in.insert(basic_block.id, BTreeSet::new());
            }

            // Calculate lifetimes

            // Iterate over all basic block in reverse order
            for basic_block in func.basic_blocks().rev() {
                // Step 1:
                //
                // The initial set of virtual registers that are live at the end of block b is the
                // union of all registers live at the beginning of the successors of b.
                let mut live = BTreeSet::new();
                if let Some(successors) = cfg.successors.get(&basic_block.id) {
                    for successor in successors.iter() {
                        let live_in = live_in.get(successor).unwrap();
                        live.extend(live_in.iter().cloned());
                    }
                }

                // Step 2:
                //
                // The Phi functions of the successors contribute to the initial live set. For each
                // phi function, the input operand corresponding to `basic block` is added to the
                // live set.
                let label = match basic_block.instructions.get(0) {
                    Some(Instruction::Label(label)) => *label,
                    Some(_) => panic!("First instruction of a basic block must be a label!"),
                    None => continue,
                };

                for successor in cfg.successors.get(&basic_block.id).unwrap().iter() {
                    let successor = func.basic_block_by_id(*successor);
                    for instruction in successor.instructions.iter() {
                        if let Instruction::Phi(phi) = instruction {
                            for (src_label, src_operand) in phi.get_srcs() {
                                if src_label == &label {
                                    if let Operand::VirtualRegister(src_virt_reg) = src_operand {
                                        live_in
                                            .get_mut(&basic_block.id)
                                            .unwrap()
                                            .insert(src_virt_reg.clone());
                                    }
                                }
                            }
                        }
                    }
                }

                // Step 3:
                // For each live register, an initial live range covering the entire block is
                // added. This live range might be shortened later if the definition of the
                // register is encountered.
                for virt_reg in live.iter() {
                    intervals.get_mut(virt_reg).unwrap().push(Range {
                        from: basic_block.instructions.first().unwrap().get_idx(),
                        to: basic_block.instructions.last().unwrap().get_idx(),
                    });
                }

                // Step 4:
                //
                // All operations of `basic_block` are processed in reverse order.
                for instruction in basic_block.instructions.iter().rev() {
                    // Step 4.1:
                    //
                    // All operations of `basic_block` are processed in reverse order. A definition
                    // of a virtual register (as an output operand), shortens the curent range of
                    // the register’s lifetime interval.
                    match instruction {
                        Instruction::Add(add) => {
                            if let Some(Operand::VirtualRegister(dst)) = add.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::Call(call) => {
                            if let Some(Operand::VirtualRegister(dst)) = call.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::Cmp(cmp) => {
                            if let Some(Operand::VirtualRegister(dst)) = cmp.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::Jmp(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Label(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Lea(lea) => {
                            if let Some(Operand::VirtualRegister(dst)) = lea.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::Mov(mov) => {
                            if let Some(Operand::VirtualRegister(dst)) = mov.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::MovSx(mov) => {
                            if let Some(Operand::VirtualRegister(dst)) = mov.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::MovZx(mov) => {
                            if let Some(Operand::VirtualRegister(dst)) = mov.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                        Instruction::Phi(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Ret(_) => {
                            // Nothing to here!
                        }
                        Instruction::Sub(sub) => {
                            if let Some(Operand::VirtualRegister(dst)) = sub.get_dst() {
                                if let Some(interval) = intervals.get_mut(&dst).unwrap().last_mut()
                                {
                                    interval.from = instruction.get_idx();
                                } else {
                                    intervals.get_mut(&dst).unwrap().push(Range {
                                        from: instruction.get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                }

                                live.remove(&dst);
                            }
                        }
                    }

                    // Step 4.2
                    //
                    // All use of a virtual register (as an input operand), adds a new range to the
                    // lifetime interval.
                    match instruction {
                        Instruction::Add(add) => {
                            if let Some(Operand::VirtualRegister(src)) = add.get_src() {
                                intervals.get_mut(&src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(src);
                            }
                        }
                        Instruction::Call(call) => {
                            for parameter in call.get_parameters() {
                                if let Operand::VirtualRegister(src) = parameter {
                                    intervals.get_mut(&src).unwrap().push(Range {
                                        from: basic_block.instructions.first().unwrap().get_idx(),
                                        to: instruction.get_idx(),
                                    });
                                    live.insert(src.clone());
                                }
                            }
                        }
                        Instruction::Cmp(cmp) => {
                            if let Some(Operand::VirtualRegister(left_src)) = cmp.get_left_src() {
                                intervals.get_mut(&left_src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(left_src);
                            }

                            if let Some(Operand::VirtualRegister(right_src)) = cmp.get_right_src() {
                                intervals.get_mut(&right_src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(right_src);
                            }
                        }
                        Instruction::Jmp(jmp) => {
                            if let Some(Operand::VirtualRegister(condition)) = jmp.get_condition() {
                                intervals.get_mut(&condition).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(condition);
                            }

                            if let Operand::VirtualRegister(target) = jmp.get_target() {
                                intervals.get_mut(&target).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(target);
                            }
                        }
                        Instruction::Label(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Lea(lea) => {
                            if let Some(Operand::VirtualRegister(src)) = lea.get_src() {
                                intervals.get_mut(&src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(src);
                            }
                        }
                        Instruction::Mov(mov) => {
                            if let Some(Operand::VirtualRegister(src)) = mov.get_src() {
                                intervals.get_mut(&src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(src);
                            }
                        }
                        Instruction::MovSx(mov) => {
                            if let Some(Operand::VirtualRegister(src)) = mov.get_src() {
                                intervals.get_mut(&src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(src);
                            }
                        }
                        Instruction::MovZx(mov) => {
                            if let Some(Operand::VirtualRegister(src)) = mov.get_src() {
                                intervals.get_mut(&src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(src);
                            }
                        }
                        Instruction::Phi(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Ret(_) => {
                            // Nothing to here!
                        }
                        Instruction::Sub(sub) => {
                            if let Some(Operand::VirtualRegister(src)) = sub.get_src() {
                                intervals.get_mut(&src).unwrap().push(Range {
                                    from: basic_block.instructions.first().unwrap().get_idx(),
                                    to: instruction.get_idx(),
                                });
                                live.insert(src);
                            }
                        }
                    }
                }

                // Step 5:
                //
                // The output operand of every Phi function is only removed from the set of live
                // registers.
                for instruction in basic_block.instructions.iter() {
                    if let Instruction::Phi(instruction) = instruction {
                        if let Some(Operand::VirtualRegister(dst)) = instruction.get_dst() {
                            live.remove(&dst);
                        }
                    }
                }

                // Step 6:
                //
                // When a loop’s end block is processed, the loop header has not been processed.
                // Therefore, registers that are alive for the entire loop are missing at this
                // time. These registers are known at the time the loop header is processed: All
                // registers live at the beginning of the loop header must be live for the entire
                // loop, because they are defined before the loop and used inside or after it.
                // Using the property that all blocks of a loop are contiguous in the linear block
                // order, it is sufficient to add one live range, spanning the entire loop, for
                // each register that is live at the beginning of the loop header.
                for natural_loop in loops.natural_loops.iter() {
                    // Skip all irrelevant loops
                    if natural_loop.back_edge().to != basic_block.id {
                        continue;
                    }

                    for virt_reg in live.iter() {
                        let from = basic_block.instructions.first().unwrap().get_idx();
                        let to = func
                            .basic_block_by_id(natural_loop.back_edge().from())
                            .instructions
                            .last()
                            .unwrap()
                            .get_idx();
                        intervals
                            .get_mut(virt_reg)
                            .unwrap()
                            .push(Range { from, to });
                    }
                }
            }

            if log::log_enabled!(log::Level::Debug) {
                for (virt_reg, ranges) in intervals.iter() {
                    for range in ranges {
                        log::trace!("{}: {}", virt_reg, range);
                    }
                }
            }

            let lifetime = Lifetime {
                life_times: intervals,
            };

            jit.lifetimes.insert(func.identifier.clone(), lifetime);
        }
        return Ok(());
    }
}
