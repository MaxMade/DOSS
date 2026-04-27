//! Early simplication pass operating on lowered intermediate representation.

use alloc::vec::Vec;

use crate::arch::arch;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::lowered::add::Add;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Immediate;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::position::Position;
use crate::lowered::predicate::Predicate;
use crate::lowered::push::Push;
use crate::lowered::sub::Sub;
use crate::passes::analysis::def_use::DefinitionUses;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Replacement;
use crate::passes::patching::Update;

struct State {
    patching: Patching,
}

impl State {
    pub fn new() -> Self {
        Self {
            patching: Patching::new(),
        }
    }
}

/// Early simplification pass operating on lowered intermediate representation.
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
        let _ = compiler_state;

        let symbol_id = function.get_symbol().id();

        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions_mut() {
                let instruction_idx = instruction.get_idx();

                if let Instruction::Call(call) = instruction {
                    if call.get_parameters().len() <= arch::NUM_PARAM_REGS {
                        continue;
                    }

                    let mut parameters: Vec<Operand> = call.get_parameters().cloned().collect();

                    let non_reg_parameters = parameters.split_off(arch::NUM_PARAM_REGS);
                    let reg_parameters = parameters;
                    call.set_parameters(reg_parameters.into_iter());

                    if non_reg_parameters.is_empty() {
                        continue;
                    }
                    let position = Position::new(symbol_id, basic_block_id, instruction_idx);

                    let mut num_push = non_reg_parameters.len();
                    if num_push % 2 != 0 {
                        state.patching.add_update(Update::Insertion(Insertion::new(
                            position,
                            Instruction::Sub(Sub::new(
                                Operand::PhysicalRegister(PhysicalRegister::RSP),
                                Operand::Immediate(Immediate::Imm8(arch::WORD_SIZE as _)),
                                Operand::PhysicalRegister(PhysicalRegister::RSP),
                            )),
                        )));

                        num_push += 1;
                    }

                    for operand in non_reg_parameters.into_iter().rev() {
                        state.patching.add_update(Update::Insertion(Insertion::new(
                            position,
                            Instruction::Push(Push::new(operand)),
                        )));
                    }

                    state.patching.add_update(Update::Insertion(Insertion::new(
                        position + 1,
                        Instruction::Add(Add::new(
                            Operand::PhysicalRegister(PhysicalRegister::RSP),
                            Operand::Immediate(Immediate::Imm8((num_push * arch::WORD_SIZE) as _)),
                            Operand::PhysicalRegister(PhysicalRegister::RSP),
                        )),
                    )));
                }
            }
        }
    }

    fn simplify_jumps(
        state: &mut State,
        compiler_state: &mut CompilerState,
        function: &mut Function,
        def_use: &DefinitionUses,
    ) {
        let _ = compiler_state;

        let symbol_id = function.get_symbol().id();

        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();

            let mut instructions = basic_block.instructions().rev();
            if let Some(Instruction::Jmp(jmp)) = instructions.next() {
                if let Some(Instruction::Cmp(cmp)) = instructions.next() {
                    if let Some(Operand::VirtualRegister(condition)) = jmp.get_condition() {
                        if let Some(Operand::VirtualRegister(dst)) = cmp.get_dst() {
                            if condition == dst {
                                if def_use.get_uses(dst).len() == 1 {
                                    let position =
                                        Position::new(symbol_id, basic_block_id, jmp.get_idx());
                                    let mut updated = jmp.clone();
                                    updated.set_condition(None);
                                    match updated.get_predicate() {
                                        Some(Predicate::True) => {
                                            updated.set_predicate(Some(*cmp.get_predicate()))
                                        }
                                        Some(Predicate::False) => updated
                                            .set_predicate(Some(cmp.get_predicate().invert())),
                                        _ => continue,
                                    };
                                    state.patching.add_update(Update::Replacement(
                                        Replacement::new(position, Instruction::Jmp(updated)),
                                    ));

                                    let position =
                                        Position::new(symbol_id, basic_block_id, cmp.get_idx());
                                    let mut updated = cmp.clone();
                                    updated.set_dst(None);
                                    state.patching.add_update(Update::Replacement(
                                        Replacement::new(position, Instruction::Cmp(updated)),
                                    ));
                                }
                            }
                        }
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
        let def_uses = compiler_state.take_def_uses();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::PreSimplification,
            function.identifier()
        );

        log::trace!("Prepare call statement");
        Self::prepare_call(&mut state, compiler_state, &mut function);

        log::trace!("Simplify jumps");
        Self::simplify_jumps(&mut state, compiler_state, &mut function, &def_uses);

        log::trace!("Apply prior updates");
        state.patching.apply_updates(&mut function);

        // Re-add function
        compiler_state.set_def_uses(def_uses);
        compiler_state.set_lowered_function(function);

        Ok(target)
    }
}
