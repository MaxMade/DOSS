//! Transformation pass to optimize (potential) static calls.

use core::error::Error;
use core::ffi::c_void;
use core::fmt::Display;

use alloc::collections::btree_set::BTreeSet;

use crate::arch::arch;
use crate::assembly::basic_block::BasicBlock;
use crate::assembly::call::Call;
use crate::assembly::call::StaticCallSource;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
use crate::assembly::condition::Condition;
use crate::assembly::function::Function;
use crate::assembly::instruction::Instruction;
use crate::assembly::jmp::Jmp;
use crate::assembly::lea::Lea;
use crate::assembly::mov::Mov;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Register;
use crate::assembly::test::Test;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::jit::jit::JIT;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::transformations::code_generation::CodeGenerationPass;

/// Errors associated with static call instrumentation.
#[derive(Debug)]
#[repr(u64)]
pub enum StaticCallError {
    /// No result was procuded yet.
    NoResult = 0u64,

    /// Static call information are not yet available (e.g., during code generation).
    Unavailable,

    /// Conflicting results were found.
    ConflictingResults = u64::MAX,
}

impl Display for StaticCallError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StaticCallError::NoResult => write!(f, "No Result"),
            StaticCallError::ConflictingResults => write!(f, "Conflicting Results"),
            StaticCallError::Unavailable => write!(f, "Unavailable"),
        }
    }
}

impl Error for StaticCallError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

#[derive(Debug)]
struct StaticCall {}

impl StaticCall {
    fn new() -> Self {
        Self {}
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
    fn try_apply(&self, function: &mut Function) -> bool {
        let mut applicable = false;

        let mut targets = BTreeSet::new();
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
                    None => {
                        // Nothing to do here!
                        continue;
                    }
                };

                // Check optimisation candidate
                match StaticCall::try_interpret(info) {
                    Ok(_) => {
                        // Inline target
                        applicable = true;

                        // Inlined target must be checked
                        targets.insert(info.clone());
                    }
                    Err(StaticCallError::ConflictingResults) => {
                        // Remove instrumentation
                        applicable = true;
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

        for target in targets.iter() {
            // Process check
            let reg = *target.paramter();
            let offset = Immediate::smallest_imm(target.base_offset() as _);
            let symbol = target.symbol();

            // Sanity checks
            let slice = match JIT.read(symbol) {
                Some(slice) => slice,
                None => {
                    // Something went wrong...
                    continue;
                }
            };

            let expected: u64 = match slice.try_into() {
                Ok(value) => u64::from_ne_bytes(value),
                Err(_) => {
                    // Something went wrong...
                    continue;
                }
            };

            if expected == StaticCallError::NoResult as _ {
                // Something went wrong...
                continue;
            }

            if expected == StaticCallError::ConflictingResults as _ {
                // Something went wrong...
                continue;
            }

            let label_0 = CodeGenerationPass::allocate_label();
            let label_1 = CodeGenerationPass::allocate_label();

            // 0:
            //   cmp <offset>(%<reg>), $<expected>
            //   je 1f
            //   movabs __jit_deoptimize,%rax
            //   call   *%rax
            // 1:
            let mut basic_block_0 = BasicBlock::new();

            basic_block_0.append_instruction(Instruction::Label(label_0));

            basic_block_0.append_instruction(Instruction::Cmp(Cmp::new(
                Operand::Memory(Memory::base_displacement(arch::WORD_SIZE / 2, reg, offset)),
                Operand::Immediate(Immediate::Immediate32(expected as _)),
            )));

            basic_block_0.append_instruction(Instruction::Jmp(Jmp::new(
                Operand::Label(label_1),
                Some(Condition::E),
            )));

            let jit_deoptimize = JIT.symbol_by_identifier("__jit_deoptimize").unwrap();
            basic_block_0.append_instruction(Instruction::Mov(Mov::new(
                Operand::Symbol(jit_deoptimize),
                Operand::Register(Register::RAX),
            )));

            basic_block_0.append_instruction(Instruction::Call(Call::new(Operand::Register(
                Register::RAX,
            ))));

            function.insert_basic_block(0, basic_block_0);

            // 1:
            let mut basic_block_1 = BasicBlock::new();

            basic_block_1.append_instruction(Instruction::Label(label_1));

            function.insert_basic_block(1, basic_block_1);
        }

        applicable
    }

    fn instrument(&self, function: &mut Function) {
        let mut infos = BTreeSet::new();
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
                    None => {
                        // Nothing to do here!
                        continue;
                    }
                };

                infos.insert(info.clone());
            }
        }

        for info in infos {
            let reg = *info.paramter();
            let offset = Immediate::smallest_imm(info.base_offset() as _);
            let symbol = info.symbol();

            let label_0 = CodeGenerationPass::allocate_label();
            let label_1 = CodeGenerationPass::allocate_label();
            let label_2 = CodeGenerationPass::allocate_label();
            let label_3 = CodeGenerationPass::allocate_label();
            let label_4 = CodeGenerationPass::allocate_label();

            /*
             * /* Case 0: NULL Check */
             * 0:
             *     test %<reg>, %<reg>
             *     mov $-1, %rax
             *     jz 4f
             *
             * /* Case 1: Conflict */
             * 1:
             *     lea symbol(%rip), %r10
             *     mov (%r10), %r10
             *     lea offset(%<reg>), %r11
             *     mov (%r11), %r11
             *     cmp %r10, %r11
             *     jz 4f
             *
             * /* Case 2: Zero Check */
             * 2:
             *     test %r10, %r10
             *     mov %r11, %rax
             *     jz 4f
             *
             * /* Case 3: No update */
             * 3:
             *
             * /* Write result */
             * 4:
             *     lea symbol(%rip), %r10
             *     mov %rax, %r10
             */

            // /* Case 0: NULL Check */
            // 0:
            //     test %<reg>, %<reg>
            //     mov $-1, %rax
            //     jz 4f
            let mut basic_block = BasicBlock::new();

            basic_block.append_instruction(Instruction::Label(label_0));

            let test = Instruction::Test(Test::new(Operand::Register(reg), Operand::Register(reg)));
            basic_block.append_instruction(test);

            let mov = Instruction::Mov(Mov::new(
                Operand::Immediate(Immediate::Immediate64(-1)),
                Operand::Register(Register::RAX),
            ));
            basic_block.append_instruction(mov);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_4), Some(Condition::Z)));
            basic_block.append_instruction(jmp);

            function.insert_basic_block(1, basic_block);

            // /* Case 1: Conflict */
            // 1:
            //     lea symbol(%rip), %r10
            //     mov (%r10), %r10
            //     lea offset(%<reg>), %r11
            //     mov (%r11), %r11
            //     cmp %r10, %r11
            //     jz 4f
            let mut basic_block = BasicBlock::new();

            basic_block.append_instruction(Instruction::Label(label_1));

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::tmp_symbol(arch::WORD_SIZE as _, symbol.clone())),
                Operand::Register(Register::R10),
            ));
            basic_block.append_instruction(lea);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
                Operand::Register(Register::R10),
            ));
            basic_block.append_instruction(mov);

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R11)),
                Operand::Register(Register::R11),
            ));
            basic_block.append_instruction(lea);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(arch::WORD_SIZE as _, reg, offset)),
                Operand::Register(Register::R11),
            ));
            basic_block.append_instruction(mov);

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Register(Register::R10),
                Operand::Register(Register::R11),
            ));
            basic_block.append_instruction(cmp);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(arch::WORD_SIZE, reg, offset)),
                Operand::Register(Register::RAX),
            ));
            basic_block.append_instruction(mov);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_4), Some(Condition::Z)));
            basic_block.append_instruction(jmp);

            function.insert_basic_block(2, basic_block);

            // /* Case 2: Zero Check */
            // 2:
            //     test %r10, %r10
            //     mov %r11, %rax
            //     jz 4f
            let mut basic_block = BasicBlock::new();

            basic_block.append_instruction(Instruction::Label(label_2));

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Register(Register::RAX),
                Operand::Register(Register::R11),
            ));
            basic_block.append_instruction(cmp);

            let mov = Instruction::Mov(Mov::new(
                Operand::Immediate(Immediate::Immediate64(-1)),
                Operand::Register(Register::R11),
            ));
            basic_block.append_instruction(mov);

            let cmov = Instruction::CMov(CMov::new(
                Operand::Register(Register::R11),
                Operand::Register(Register::RAX),
                Condition::NE,
            ));
            basic_block.append_instruction(cmov);

            function.insert_basic_block(3, basic_block);

            // /* Case 3: No update */
            // 3:
            let mut basic_block = BasicBlock::new();

            basic_block.append_instruction(Instruction::Label(label_3));

            function.insert_basic_block(4, basic_block);

            // /* Write result */
            // 4:
            //     lea symbol(%rip), %r10
            //     mov %rax, %r10
            let mut basic_block = BasicBlock::new();

            basic_block.append_instruction(Instruction::Label(label_4));

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::tmp_symbol(arch::WORD_SIZE as _, symbol.clone())),
                Operand::Register(Register::R10),
            ));
            basic_block.append_instruction(lea);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RAX),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
            ));
            basic_block.append_instruction(mov);

            function.insert_basic_block(5, basic_block);
        }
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
        return &[PassIdentifier::StaticCallAsm];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        return &[
            PassIdentifier::StaticCallLLVM,
            PassIdentifier::CodeGeneration,
        ];
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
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
            PassIdentifier::StaticCallAsm,
            symbol.identifier()
        );

        let state = StaticCall::new();
        let mut function = compiler_state.take_assembly_function();

        #[cfg(feature = "std")]
        // Try to apply optimisation
        if !state.try_apply(&mut function) {
            // Otherwise: instrument
            state.instrument(&mut function);
        }

        // Re-add function
        compiler_state.set_assembly_function(function);

        return Ok(target);
    }
}
