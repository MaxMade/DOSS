//! Early simplication pass operating on lowered intermediate representation.

use alloc::collections::btree_set::BTreeSet;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::lowered::add::Add;
use crate::lowered::call::Call;
use crate::lowered::cmp::Cmp;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::jmp::Jmp;
use crate::lowered::lea::Lea;
use crate::lowered::mov::Mov;
use crate::lowered::mov::MovAbs;
use crate::lowered::operand::Immediate;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::PhysicalRegisterIndirect;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::pop::Pop;
use crate::lowered::position::Position;
use crate::lowered::push::Push;
use crate::lowered::sub::Sub;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Replacement;
use crate::passes::patching::Update;

struct State {
    patching: Patching,
    stale_virt_regs: BTreeSet<VirtualRegister>,
}

impl State {
    pub fn new() -> Self {
        Self {
            patching: Patching::new(),
            stale_virt_regs: BTreeSet::new(),
        }
    }
}

/// Early simplication pass operating on lowered intermediate representation.
#[derive(Debug)]
pub struct PreSimplificationPass {}

impl PreSimplificationPass {
    /// Create a new instance of [`PreSimplificationPass`]
    pub fn new() -> Self {
        Self {}
    }

    fn prepare_call(
        state: &mut State,
        compiler_state: &mut CompilerState,
        function: &mut Function,
    ) {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();
            for instruction in basic_block.instructions_mut() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(symbol_id, basic_block_id, instruction_idx);

                if let Instruction::Call(call) = instruction {
                    let external_symbol = match compiler_state.is_external_abs_enabled() {
                        true => match call.get_target() {
                            Operand::Symbol(symbol)
                                if symbol.external()
                                    && !symbol.identifier().starts_with("llvm.") =>
                            {
                                Some(symbol)
                            }
                            _ => None,
                        },
                        false => None,
                    };

                    let num_stack_parameters = match call
                        .get_parameters()
                        .len()
                        .checked_sub(arch::NUM_PARAM_REGS)
                    {
                        Some(result) if result > 0 => Some(result),
                        _ => None,
                    };

                    if let Some(_) = &external_symbol {
                        // sub $16, %rsp
                        let instruction = Instruction::Sub(Sub::new(
                            Operand::Immediate(Immediate::Imm8(2 * arch::WORD_SIZE as u8)),
                            Operand::PhysicalRegister(arch::LIR_STACK_POINTER),
                        ));
                        let insertion = Insertion::new(position, instruction);
                        state.patching.add_update(Update::Insertion(insertion));

                        // mov %r10, (%rsp)
                        let instruction = Instruction::Sub(Sub::new(
                            Operand::PhysicalRegister(PhysicalRegister::R10),
                            Operand::PhysicalRegisterIndirect(PhysicalRegisterIndirect {
                                phys_reg: PhysicalRegister::RSP,
                                size: arch::WORD_SIZE as _,
                            }),
                        ));
                        let insertion = Insertion::new(position, instruction);
                        state.patching.add_update(Update::Insertion(insertion));
                    }

                    if let Some(num_stack_parameters) = num_stack_parameters {
                        // Align stack if necessary
                        if num_stack_parameters % 2 != 0 {
                            let instruction = Instruction::Sub(Sub::new(
                                Operand::Immediate(Immediate::Imm8(arch::WORD_SIZE as u8)),
                                Operand::PhysicalRegister(arch::LIR_STACK_POINTER),
                            ));
                            let insertion = Insertion::new(position, instruction);
                            state.patching.add_update(Update::Insertion(insertion));
                        }

                        // Push paramter onto stack in reverse order
                        for parameter in call.get_parameters().skip(arch::NUM_PARAM_REGS).rev() {
                            let instruction = Instruction::Push(Push::new(parameter.clone()));
                            let insertion = Insertion::new(position, instruction);
                            state.patching.add_update(Update::Insertion(insertion));
                        }
                    }

                    if let Some(external_symbol) = &external_symbol {
                        // movabs TARGET, %r10
                        let instruction = Instruction::MovAbs(MovAbs::new(
                            Operand::Symbol(external_symbol.clone()),
                            Operand::PhysicalRegister(PhysicalRegister::R10),
                        ));
                        let insertion = Insertion::new(position, instruction);
                        state.patching.add_update(Update::Insertion(insertion));

                        let instruction = Instruction::Call(Call::new(
                            call.get_parameters().cloned(),
                            Operand::PhysicalRegister(PhysicalRegister::R10),
                            call.get_dst().cloned(),
                        ));
                        let replacement = Replacement::new(position, instruction);
                        state.patching.add_update(Update::Replacement(replacement));
                    }

                    // Clean up of stack
                    if let Some(num_stack_parameters) = num_stack_parameters {
                        let instruction = Instruction::Add(Add::new(
                            Operand::Immediate(Immediate::Imm32(
                                (arch::WORD_SIZE * num_stack_parameters.next_multiple_of(2)) as u32,
                            )),
                            Operand::PhysicalRegister(arch::LIR_STACK_POINTER),
                        ));
                        let insertion = Insertion::new(position + 1usize, instruction);
                        state.patching.add_update(Update::Insertion(insertion));
                    }

                    if let Some(_) = &external_symbol {
                        // mov (%rsp), %r10
                        let instruction = Instruction::Mov(Mov::new(
                            Operand::PhysicalRegisterIndirect(PhysicalRegisterIndirect {
                                phys_reg: PhysicalRegister::RSP,
                                size: arch::WORD_SIZE as _,
                            }),
                            Operand::PhysicalRegister(PhysicalRegister::R10),
                        ));
                        let insertion = Insertion::new(position + 1, instruction);
                        state.patching.add_update(Update::Insertion(insertion));

                        // add $16, %rsp
                        let instruction = Instruction::Add(Add::new(
                            Operand::Immediate(Immediate::Imm8(2 * arch::WORD_SIZE as u8)),
                            Operand::PhysicalRegister(arch::LIR_STACK_POINTER),
                        ));
                        let insertion = Insertion::new(position + 1, instruction);
                        state.patching.add_update(Update::Insertion(insertion));
                    }

                    // Adjust number of arguments
                    if let Some(_) = num_stack_parameters {
                        let parameters: Vec<_> = call
                            .get_parameters()
                            .take(arch::NUM_PARAM_REGS)
                            .cloned()
                            .collect();
                        call.set_parameters(parameters.into_iter());
                    }
                }
            }
        }
    }

    fn simplify_jumps(
        state: &mut State,
        compiler_state: &mut CompilerState,
        function: &mut Function,
    ) {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        let def_uses = compiler_state.def_uses();
        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();
            let mut instruction_iter = basic_block.instructions().peekable();
            while let Some(instruction) = instruction_iter.next() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(symbol_id, basic_block_id, instruction_idx);

                // Found cmp intruction
                if let Instruction::Cmp(cmp) = instruction {
                    // Found a following jmp instruction
                    if let Some(Instruction::Jmp(jmp)) = instruction_iter.peek() {
                        let next_instruction_idx = jmp.get_idx();
                        let next_position =
                            Position::new(symbol_id, basic_block_id, next_instruction_idx);

                        // Found cmp instruction with destination operand
                        if let Some(Operand::VirtualRegister(dst)) = cmp.get_dst() {
                            let mut uses = def_uses.get_uses(dst);
                            // Found cmp instruction with destination operand and uses
                            if let Some(next_use) = uses.next() {
                                // Found exclusive cmp/jmp pair
                                if *next_use == next_position && uses.next() == None {
                                    // Replace cmp instruction
                                    let updated_cmp = Instruction::Cmp(Cmp::new(
                                        cmp.get_left_src().clone(),
                                        cmp.get_right_src().clone(),
                                        None,
                                        *cmp.get_predicate(),
                                    ));
                                    state.patching.add_update(Update::Replacement(
                                        Replacement::new(position, updated_cmp),
                                    ));

                                    // Replace jmp instruction
                                    let updated_jmp = Instruction::Jmp(Jmp::new_conditional(
                                        jmp.get_target().clone(),
                                        None,
                                        *cmp.get_predicate(),
                                    ));
                                    state.patching.add_update(Update::Replacement(
                                        Replacement::new(next_position, updated_jmp),
                                    ));

                                    state.stale_virt_regs.insert(dst.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn cleanup_stale_virt_regs(state: &State, function: &mut Function) {
        for stale_virt_reg in state.stale_virt_regs.iter() {
            function.free_virtual_register(&stale_virt_reg);
        }
    }

    fn prepare_lea(state: &mut State, compiler_state: &mut CompilerState, function: &mut Function) {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();
            for instruction in basic_block.instructions_mut() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(symbol_id, basic_block_id, instruction_idx);

                if let Instruction::Lea(lea) = instruction {
                    let external_symbol = match compiler_state.is_external_abs_enabled() {
                        true => match lea.get_src() {
                            Operand::Symbol(symbol)
                                if symbol.external()
                                    && !symbol.identifier().starts_with("llvm.") =>
                            {
                                Some(symbol)
                            }
                            _ => None,
                        },
                        false => None,
                    };

                    if let Some(external_symbol) = external_symbol {
                        // push %r10
                        let instruction = Instruction::Push(Push::new(Operand::PhysicalRegister(
                            PhysicalRegister::R10,
                        )));
                        let insertion = Insertion::new(position, instruction);
                        state.patching.add_update(Update::Insertion(insertion));

                        // movabs TARGET, %r10
                        let instruction = Instruction::MovAbs(MovAbs::new(
                            Operand::Symbol(external_symbol.clone()),
                            Operand::PhysicalRegister(PhysicalRegister::R10),
                        ));
                        let insertion = Insertion::new(position, instruction);
                        state.patching.add_update(Update::Insertion(insertion));

                        let instruction = Instruction::Lea(Lea::new(
                            Operand::PhysicalRegister(PhysicalRegister::R10),
                            lea.get_dst().clone(),
                            lea.get_index().cloned(),
                            lea.get_scale().cloned(),
                            lea.get_displacement().cloned(),
                        ));
                        let replacement = Replacement::new(position, instruction);
                        state.patching.add_update(Update::Replacement(replacement));

                        // pop %r10
                        let instruction = Instruction::Pop(Pop::new(Operand::PhysicalRegister(
                            PhysicalRegister::R10,
                        )));
                        let insertion = Insertion::new(position + 1, instruction);
                        state.patching.add_update(Update::Insertion(insertion));
                    }
                }
            }
        }
    }
}

impl Pass for PreSimplificationPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::PreSimplification]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::Lowering, PassIdentifier::DefUses]
    }

    fn invalidated_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::DefUses]
    }

    fn invalidate_state(&self, state: &mut CompilerState) {
        let _ = state.invalidate_def_uses();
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

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let mut state = State::new();
        let mut function = compiler_state.take_lowered_function();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::PreSimplification,
            function.identifier()
        );

        log::trace!("Prepare call statement");
        Self::prepare_call(&mut state, compiler_state, &mut function);

        log::trace!("Prepare lea statement");
        Self::prepare_lea(&mut state, compiler_state, &mut function);

        log::trace!("Simplify jumps");
        Self::simplify_jumps(&mut state, compiler_state, &mut function);

        log::trace!("Apply prior updates");
        state.patching.apply_updates(&mut function);

        log::trace!("Remove now unused virtual registers");
        Self::cleanup_stale_virt_regs(&mut state, &mut function);

        // Re-add function
        compiler_state.set_lowered_function(function);

        Ok(target)
    }
}
