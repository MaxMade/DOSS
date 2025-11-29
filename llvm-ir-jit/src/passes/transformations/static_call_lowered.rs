//! Transformation pass to optimize (potential) static calls of lowered code.

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::vec::Vec;

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::operand::VirtualRegisterIndirect;
use crate::lowered::position::Position;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Patching;
use crate::passes::patching::Removal;
use crate::passes::patching::Update;

use core::ffi::c_void;

use crate::lowered::call::StaticCallSource;

use crate::passes::transformations::static_call_asm::StaticCallError;

struct StaticCall {
    updated_targets: BTreeSet<VirtualRegister>,
    patching: Patching,
}

impl StaticCall {
    const fn new() -> Self {
        Self {
            updated_targets: BTreeSet::new(),
            patching: Patching::new(),
        }
    }

    #[cfg(feature = "std")]
    pub fn try_interpret(info: &StaticCallSource) -> Result<*const c_void, StaticCallError> {
        use crate::jit::jit::JIT;

        let slice = match JIT.read(info.symbol()) {
            Some(slice) => slice,
            None => return Err(StaticCallError::Unavailable),
        };

        let value: u64 = match slice.try_into() {
            Ok(value) => u64::from_ne_bytes(value),
            Err(_) => return Err(StaticCallError::NoResult),
        };

        if value == StaticCallError::NoResult as _ {
            return Err(StaticCallError::NoResult);
        }

        if value == StaticCallError::ConflictingResults as _ {
            return Err(StaticCallError::ConflictingResults);
        }

        Ok(value as _)
    }

    #[cfg(feature = "std")]
    pub fn try_apply(&mut self, function: &mut Function) {
        for basic_block in function.basic_blocks_mut() {
            for instruction in basic_block.instructions_mut() {
                use crate::{jit::jit::JIT, lowered::operand::Operand};

                let call = match instruction {
                    Instruction::Call(call) => call,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };

                let info = match call.get_static_call_info() {
                    Some(info) => info,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };

                let result = match Self::try_interpret(info) {
                    Ok(result) => result,
                    Err(err) => {
                        log::trace!(
                            "Unable to apply static-call optimisation: {} ({})",
                            err,
                            call
                        );
                        continue;
                    }
                };

                let ptr = (result as usize + info.callback_offset()) as *const *const c_void;

                // Sanity check: ptr must belong to valid symbol
                let symbol = match JIT.symbol_by_addr(ptr as _) {
                    Some(symbol) => symbol,
                    None => continue,
                };
                log::trace!("Found surrounding symbol for inlining: {}", symbol);

                let ptr = unsafe { ptr.read_unaligned() };

                let symbol = match JIT.symbol_by_addr(ptr as _) {
                    Some(symbol) => symbol,
                    None => continue,
                };
                log::trace!("Inlining symbol: {} ({})", symbol, call);

                if let Operand::VirtualRegister(virt_reg) = call.get_target() {
                    self.updated_targets.insert(virt_reg.clone());
                }

                call.set_target(Operand::Symbol(symbol));
            }
        }
    }

    #[cfg(feature = "std")]
    fn remove_stale_instructions(&mut self, function: &mut Function) {
        // Early out
        if self.updated_targets.is_empty() {
            return;
        }

        let mut defined_by_pos: BTreeMap<Position, BTreeSet<VirtualRegister>> = BTreeMap::new();
        let mut pos_by_defined: BTreeMap<VirtualRegister, Position> = BTreeMap::new();

        let mut used_by_pos: BTreeMap<Position, BTreeSet<VirtualRegister>> = BTreeMap::new();
        let mut pos_by_used: BTreeMap<VirtualRegister, BTreeSet<Position>> = BTreeMap::new();

        let mut used_by_phi: BTreeSet<VirtualRegister> = BTreeSet::new();
        let mut defined_by_phi: BTreeSet<VirtualRegister> = BTreeSet::new();

        let symbol_id = function.get_symbol().id();
        for basic_block in function.basic_blocks() {
            for phi in basic_block.phi() {
                phi.for_each_output_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            defined_by_phi.insert(virt_reg.clone());
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size: _,
                        }) => {
                            defined_by_phi.insert(virt_reg.clone());
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            defined_by_phi.insert(virt_reg_a.clone());
                            defined_by_phi.insert(virt_reg_b.clone());
                        }
                        _ => {
                            // Nothing to do here!
                        }
                    }
                });

                phi.for_each_input_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            used_by_phi.insert(virt_reg.clone());
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size: _,
                        }) => {
                            used_by_phi.insert(virt_reg.clone());
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            used_by_phi.insert(virt_reg_a.clone());
                            used_by_phi.insert(virt_reg_b.clone());
                        }
                        _ => {
                            // Nothing to do here!
                        }
                    }
                });
            }

            let basic_block_id = basic_block.get_id();
            for instruction in basic_block.instructions() {
                let instruction_idx = instruction.get_idx();

                let position = Position::new(symbol_id, basic_block_id, instruction_idx);

                instruction.for_each_output_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            pos_by_defined.insert(virt_reg.clone(), position);

                            match defined_by_pos.get_mut(&position) {
                                Some(virt_registers) => {
                                    virt_registers.insert(virt_reg.clone());
                                }
                                None => {
                                    let mut virt_regs = BTreeSet::new();
                                    virt_regs.insert(virt_reg.clone());
                                    defined_by_pos.insert(position, virt_regs);
                                }
                            };
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size: _,
                        }) => {
                            pos_by_defined.insert(virt_reg.clone(), position);

                            match defined_by_pos.get_mut(&position) {
                                Some(virt_registers) => {
                                    virt_registers.insert(virt_reg.clone());
                                }
                                None => {
                                    let mut virt_regs = BTreeSet::new();
                                    virt_regs.insert(virt_reg.clone());
                                    defined_by_pos.insert(position, virt_regs);
                                }
                            };
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            pos_by_defined.insert(virt_reg_a.clone(), position);
                            pos_by_defined.insert(virt_reg_b.clone(), position);

                            match defined_by_pos.get_mut(&position) {
                                Some(virt_registers) => {
                                    virt_registers.insert(virt_reg_a.clone());
                                    virt_registers.insert(virt_reg_b.clone());
                                }
                                None => {
                                    let mut virt_regs = BTreeSet::new();
                                    virt_regs.insert(virt_reg_a.clone());
                                    virt_regs.insert(virt_reg_b.clone());
                                    defined_by_pos.insert(position, virt_regs);
                                }
                            };
                        }
                        _ => {
                            // Nothing to do here!
                        }
                    }
                });

                instruction.for_each_input_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            match pos_by_used.get_mut(virt_reg) {
                                Some(pos) => {
                                    pos.insert(position);
                                }
                                None => {
                                    let mut pos = BTreeSet::new();
                                    pos.insert(position);
                                    pos_by_used.insert(virt_reg.clone(), pos);
                                }
                            }

                            match used_by_pos.get_mut(&position) {
                                Some(virt_regs) => {
                                    virt_regs.insert(virt_reg.clone());
                                }
                                None => {
                                    let mut virt_regs = BTreeSet::new();
                                    virt_regs.insert(virt_reg.clone());
                                    used_by_pos.insert(position, virt_regs);
                                }
                            };
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size: _,
                        }) => match pos_by_used.get_mut(virt_reg) {
                            Some(pos) => {
                                pos.insert(position);
                            }
                            None => {
                                let mut pos = BTreeSet::new();
                                pos.insert(position);
                                pos_by_used.insert(virt_reg.clone(), pos);

                                match used_by_pos.get_mut(&position) {
                                    Some(virt_regs) => {
                                        virt_regs.insert(virt_reg.clone());
                                    }
                                    None => {
                                        let mut virt_regs = BTreeSet::new();
                                        virt_regs.insert(virt_reg.clone());
                                        used_by_pos.insert(position, virt_regs);
                                    }
                                };
                            }
                        },
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            match pos_by_used.get_mut(virt_reg_a) {
                                Some(pos) => {
                                    pos.insert(position);
                                }
                                None => {
                                    let mut pos = BTreeSet::new();
                                    pos.insert(position);
                                    pos_by_used.insert(virt_reg_a.clone(), pos);
                                }
                            }

                            match used_by_pos.get_mut(&position) {
                                Some(virt_regs) => {
                                    virt_regs.insert(virt_reg_a.clone());
                                }
                                None => {
                                    let mut virt_regs = BTreeSet::new();
                                    virt_regs.insert(virt_reg_a.clone());
                                    used_by_pos.insert(position, virt_regs);
                                }
                            };

                            match pos_by_used.get_mut(virt_reg_b) {
                                Some(pos) => {
                                    pos.insert(position);
                                }
                                None => {
                                    let mut pos = BTreeSet::new();
                                    pos.insert(position);
                                    pos_by_used.insert(virt_reg_b.clone(), pos);
                                }
                            }

                            match used_by_pos.get_mut(&position) {
                                Some(virt_regs) => {
                                    virt_regs.insert(virt_reg_b.clone());
                                }
                                None => {
                                    let mut virt_regs = BTreeSet::new();
                                    virt_regs.insert(virt_reg_b.clone());
                                    used_by_pos.insert(position, virt_regs);
                                }
                            };
                        }
                        _ => {
                            // Nothing to do here!
                        }
                    }
                });
            }
        }

        let mut working_list = Vec::new();
        for virt_reg in self.updated_targets.iter() {
            working_list.push(virt_reg.clone());
        }

        let mut processed_set: BTreeSet<VirtualRegister> = BTreeSet::new();

        let mut remove_set: BTreeSet<Position> = BTreeSet::new();
        let mut stale_virt_regs: Vec<VirtualRegister> = Vec::new();

        while let Some(virt_reg) = working_list.pop() {
            let unique = processed_set.insert(virt_reg.clone());
            assert!(unique);

            // Virtual register must not be used by PHI function
            if used_by_phi.contains(&virt_reg) {
                continue;
            }

            // Virtual register must not be defined by PHI function
            if defined_by_phi.contains(&virt_reg) {
                continue;
            }

            // Virtual register should not be used elsewhere
            if pos_by_used
                .get(&virt_reg)
                .map(|positions| positions.len())
                .unwrap_or(0)
                > 1
            {
                continue;
            }

            // Find definition
            let position = match pos_by_defined.get(&virt_reg) {
                Some(position) => position,
                None => {
                    continue;
                }
            };

            // TODO: Only a single virtual register shall be defined, right?
            let defined = defined_by_pos.get(&position).unwrap();
            if defined.len() > 1 {
                continue;
            }

            // Mark position to be removed
            remove_set.insert(*position);
            stale_virt_regs.push(virt_reg);

            // Add used register for given position
            if let Some(virt_regs) = used_by_pos.get(&position) {
                for virt_reg in virt_regs {
                    if processed_set.contains(virt_reg) {
                        continue;
                    }

                    working_list.push(virt_reg.clone());
                }
            }
        }

        for virt_reg in stale_virt_regs {
            log::trace!("Remove unused virtual register: {}", virt_reg);
            function.free_virtual_register(&virt_reg);
        }

        for position in remove_set {
            log::trace!("Remove unused instruction: {}", position);
            let removal = Removal::new(position);
            self.patching.add_update(Update::Removal(removal));
        }
        self.patching.apply_updates(function);
    }
}

/// Pass to construct control flow graph of every function known to bitcode module.
#[derive(Debug)]
pub struct StaticCallPass {}

impl StaticCallPass {
    /// Create a new StaticCall pass.
    pub const fn new() -> Self {
        Self {}
    }
}

impl Pass for StaticCallPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::StaticCallLowered];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::StaticCallLLVM, PassIdentifier::Lowering];
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::DefUses]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn optimisable(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &Option<CompilerState>,
    ) -> bool {
        // Early Out: do not perform any analysis on external functions
        let symbol = compiler.symbols.get_by_id(target);
        if symbol.external() {
            return false;
        }

        let mut optimisible = false;

        #[cfg(feature = "std")]
        if let Some(compiler_state) = compiler_state {
            // Check if option is active
            if !compiler_state.is_static_call_enabled() {
                return false;
            }

            if let Some(function) = compiler_state.get_lowered_function() {
                for basic_block in function.basic_blocks() {
                    for instruction in basic_block.instructions() {
                        let call = match instruction {
                            Instruction::Call(call) => call,
                            _ => {
                                // Nothing to do here!
                                continue;
                            }
                        };

                        let info = match call.get_static_call_info() {
                            Some(info) => info,
                            _ => {
                                // Nothing to do here!
                                continue;
                            }
                        };

                        // Found optimisation candidate
                        match StaticCall::try_interpret(info) {
                            Ok(_) => {
                                // Inline target
                                optimisible = true;
                            }
                            Err(StaticCallError::ConflictingResults) => {
                                // Remove instrumentation
                                optimisible = true;
                            }
                            Err(StaticCallError::NoResult) => {
                                // Nothing to do here!
                                continue;
                            }
                            Err(StaticCallError::Unavailable) => {
                                // Nothing to do here!
                                continue;
                            }
                        };
                    }
                }
            }
        }
        optimisible
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Check if option is active
        if !compiler_state.is_static_call_enabled() {
            return Ok(target);
        }

        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::StaticCallLowered,
            symbol.identifier()
        );

        #[cfg(feature = "std")]
        {
            let mut function = compiler_state.take_lowered_function();

            let mut state = StaticCall::new();
            state.try_apply(&mut function);

            state.remove_stale_instructions(&mut function);

            compiler_state.set_lowered_function(function);
        }

        return Ok(target);
    }
}
