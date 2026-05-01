//! Transformation pass to inline (live-)patches.

use alloc::{collections::btree_map::BTreeMap, vec::Vec};

use crate::{
    compiler::{
        compiler::{Compiler, CompilerState},
        symbol::SymbolID,
    },
    jit::jit::JIT,
    lowered::{
        basic_block::BasicBlockID,
        function::Function,
        instruction::LoweredInstruction,
        operand::{LocalVariable, Operand, VirtualRegister, VirtualRegisterIndirect},
    },
    passes::{
        analysis::cfg::CFG,
        pass::{Pass, PassError, PassIdentifier},
    },
};

struct State {
    local_var_mapping: BTreeMap<LocalVariable, LocalVariable>,
    virt_reg_mapping: BTreeMap<VirtualRegister, VirtualRegister>,
}

impl State {
    const fn new() -> Self {
        Self {
            local_var_mapping: BTreeMap::new(),
            virt_reg_mapping: BTreeMap::new(),
        }
    }
}

/// Transformation pass to inline (live-)patches.
#[derive(Debug)]
pub struct LivePatchingPass {}

impl LivePatchingPass {
    pub const fn new() -> Self {
        Self {}
    }

    fn map(state: &mut State, function: &mut Function, operand: &mut Operand) {
        let mapped = match operand {
            Operand::LocalVariable(local_var) => match state.local_var_mapping.get(local_var) {
                Some(mapping) => Operand::LocalVariable(mapping.clone()),
                None => {
                    let mapped =
                        function.allocate_local_variable(local_var.size, local_var.alignment);
                    state
                        .local_var_mapping
                        .insert(local_var.clone(), mapped.clone());
                    Operand::LocalVariable(mapped)
                }
            },
            Operand::Symbol(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::SymbolWithOffset(_, _) => {
                /* Nothing to do here */
                return;
            }
            Operand::Label(_) => panic!("Unexpected operand: {}", operand),
            Operand::Immediate(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::VirtualRegister(virt_reg) => match state.virt_reg_mapping.get(virt_reg) {
                Some(mapping) => Operand::VirtualRegister(mapping.clone()),
                None => {
                    let mapped = function.allocate_virtual_register(virt_reg.size);
                    state
                        .virt_reg_mapping
                        .insert(virt_reg.clone(), mapped.clone());
                    Operand::VirtualRegister(mapped)
                }
            },
            Operand::VirtualRegisterPair(_, _) => todo!(),
            Operand::VirtualRegisterIndirect(VirtualRegisterIndirect { virt_reg, size }) => {
                match state.virt_reg_mapping.get(virt_reg) {
                    Some(mapped) => Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                        virt_reg: mapped.clone(),
                        size: *size,
                    }),
                    None => {
                        let mapped = function.allocate_virtual_register(virt_reg.size);
                        state
                            .virt_reg_mapping
                            .insert(virt_reg.clone(), mapped.clone());
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg: mapped.clone(),
                            size: *size,
                        })
                    }
                }
            }
            Operand::PhysicalRegister(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::PhysicalRegisterPair(_, _) => {
                /* Nothing to do here */
                return;
            }
            Operand::PhysicalRegisterIndirect(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::PhysicalRegisterIndirectOffset(_, _) => {
                /* Nothing to do here */
                return;
            }
            Operand::Blob(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::Null(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::String(_) => {
                /* Nothing to do here */
                return;
            }
            Operand::InlineAssembly(_) => todo!(),
        };

        // Update operand
        *operand = mapped;
    }

    fn inline(state: &mut State, target: &mut Function, function: &Function, cfg: &CFG) {
        // Reset internal state
        state.local_var_mapping.clear();
        state.virt_reg_mapping.clear();

        // Generate inlined instructions
        let mut instructions = Vec::new();
        let mut basic_blocks = function.regular_basic_blocks();
        if basic_blocks.len() == 1 {
            let basic_block = basic_blocks.next().unwrap();
            if basic_block.phi().len() != 0 {
                todo!("Handle PHI function during live patching");
            }

            for instruction in basic_block.instructions().rev() {
                if instruction.is_terminator() {
                    continue;
                }

                let mut instruction = instruction.clone();
                instruction.for_each_input_operand_mut(|operand| Self::map(state, target, operand));
                instruction
                    .for_each_output_operand_mut(|operand| Self::map(state, target, operand));

                instructions.push(instruction);
            }
        } else {
            todo!("Handle non-trivial inlining");
        }

        if let Some(target_basic_block_id) = cfg.get_successors(BasicBlockID::ENTRY).next() {
            let target_basic_block = target.basic_block_by_id_mut(*target_basic_block_id);

            for instruction in instructions.into_iter() {
                target_basic_block.prepend_instruction(instruction);
            }
        }
    }
}

impl Pass for LivePatchingPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::LivePatching]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CFG]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::DefUses]
    }

    fn invalidate_state(&self, state: &mut CompilerState) {
        state.invalidate_def_uses();
    }

    fn cleanup_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early out: do not perform any live-patching during ahead-of-time compilation
        if !compiler_state.is_jit_enabled() {
            return Ok(target);
        }

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let mut state = State::new();
        let mut function = compiler_state.take_lowered_function();
        let cfg = compiler_state.cfg();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::LivePatching,
            function.identifier()
        );

        JIT.for_each_live_patch(symbol.id(), |patch| {
            Self::inline(&mut state, &mut function, &patch, cfg);
        });

        // Re-add function
        compiler_state.set_lowered_function(function);

        Ok(target)
    }
}
