//! Transformation pass to optimize (potential) static calls.

use core::error::Error;
use core::fmt::Display;

use alloc::collections::btree_set::BTreeSet;

use crate::arch::arch;
use crate::assembly::add::Add;
use crate::assembly::basic_block::BasicBlock;
use crate::assembly::call::Call;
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
use crate::assembly::pop::Pop;
use crate::assembly::sub::Sub;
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
    fn apply(&self, function: &mut Function) -> bool {
        let mut applied = false;
        let mut checks = BTreeSet::new();
        for basic_block in function.basic_blocks_mut() {
            for instruction in basic_block.instructions_mut() {
                let call = match instruction {
                    Instruction::Call(call) => call,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };

                let info = match call.get_static_call_info() {
                    Some(info) => info.clone(),
                    None => {
                        // Nothing to do here!
                        continue;
                    }
                };

                // Check if target was already inlined
                let target = match call.get_target() {
                    Operand::Symbol(symbol) => symbol,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };

                log::trace!("Found inlined target {}", target);

                // Inlined target must be checked
                checks.insert(info);
            }
        }

        for check in checks {
            applied = true;

            let reg = *check.paramter();
            let offset = Immediate::smallest_imm(check.base_offset() as _);
            let symbol = check.symbol();

            let label_0 = CodeGenerationPass::allocate_label();
            let label_1 = CodeGenerationPass::allocate_label();
            let label_2 = CodeGenerationPass::allocate_label();
            let label_3 = CodeGenerationPass::allocate_label();

            // 0:
            //   cmp %<reg>,$0
            //   je 3f
            let mut basic_block_0 = BasicBlock::new();

            basic_block_0.append_instruction(Instruction::Label(label_0));

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Register(reg),
                Operand::Immediate(Immediate::Immediate8(0)),
            ));
            basic_block_0.append_instruction(cmp);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_3), Some(Condition::E)));
            basic_block_0.append_instruction(jmp);

            function.insert_basic_block(1, basic_block_0);

            // 1:
            //   mov    <offset>(%<reg>),%rax
            //   cmp    <symbol>(%rip),%r10
            //   cmp    %rax,%r10
            //   je     3f
            let mut basic_block_1 = BasicBlock::new();

            basic_block_1.append_instruction(Instruction::Label(label_1));

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(8, reg, offset)),
                Operand::Register(Register::RAX),
            ));
            basic_block_1.append_instruction(mov);

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::tmp_symbol(arch::WORD_SIZE as _, symbol.clone())),
                Operand::Register(Register::R10),
            ));
            basic_block_1.append_instruction(lea);

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Register(Register::RAX),
                Operand::Register(Register::R10),
            ));
            basic_block_1.append_instruction(cmp);

            let je = Instruction::Jmp(Jmp::new(Operand::Label(label_3), Some(Condition::E)));
            basic_block_1.append_instruction(je);

            function.insert_basic_block(2, basic_block_1);

            // 2:
            //   // Save registers...
            //   movabs __jit_deoptimize,%rax
            //   call   *%rax
            //   // Restore registers
            //
            //   mov    %rbp,%rsp
            //   pop    %rbp
            //   jmp    <function>(%rip)
            let mut basic_block_2 = BasicBlock::new();

            basic_block_2.append_instruction(Instruction::Label(label_2));

            let sub = Instruction::Sub(Sub::new(
                Operand::Immediate(Immediate::Immediate8(0x30)),
                Operand::Register(Register::RSP),
            ));
            basic_block_2.append_instruction(sub);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RDI),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::RSP)),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RSI),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(1 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RDX),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(2 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RCX),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(3 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::R8),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(4 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::R9),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(5 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_2.append_instruction(mov);

            let jit_deoptimize = JIT.symbol_by_identifier("__jit_deoptimize").unwrap();
            let mov = Instruction::Mov(Mov::new(
                Operand::Symbol(jit_deoptimize),
                Operand::Register(Register::RAX),
            ));
            basic_block_2.append_instruction(mov);

            let call = Instruction::Call(Call::new(Operand::Register(Register::RAX)));
            basic_block_2.append_instruction(call);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::RSP)),
                Operand::Register(Register::RDI),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(1 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::RSI),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(2 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::RDX),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(3 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::RCX),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(4 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::R8),
            ));
            basic_block_2.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(5 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::R9),
            ));
            basic_block_2.append_instruction(mov);

            let add = Instruction::Add(Add::new(
                Operand::Immediate(Immediate::Immediate8(0x30)),
                Operand::Register(Register::RSP),
            ));
            basic_block_2.append_instruction(add);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RBP),
                Operand::Register(Register::RSP),
            ));
            basic_block_2.append_instruction(mov);

            let pop = Instruction::Pop(Pop::new(Operand::Register(Register::RBP)));
            basic_block_2.append_instruction(pop);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Symbol(function.symbol()), None));
            basic_block_2.append_instruction(jmp);

            function.insert_basic_block(3, basic_block_2);

            // 3:
            let mut basic_block_3 = BasicBlock::new();

            basic_block_3.append_instruction(Instruction::Label(label_3));

            function.insert_basic_block(4, basic_block_3);
        }

        applied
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
            let label_5 = CodeGenerationPass::allocate_label();

            // 0:
            // cmp %reg,$0
            // je 5f
            let mut basic_block_0 = BasicBlock::new();

            basic_block_0.append_instruction(Instruction::Label(label_0));

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Register(reg),
                Operand::Immediate(Immediate::Immediate8(0)),
            ));
            basic_block_0.append_instruction(cmp);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_5), Some(Condition::E)));
            basic_block_0.append_instruction(jmp);

            function.insert_basic_block(1, basic_block_0);

            // 1:
            //   mov    <offset>(%<reg>),%rax
            //   lea    <symbol>(%rip),%r10
            //   cmpq   $0x0,(%rax)
            //   jne    3f
            let mut basic_block_1 = BasicBlock::new();

            basic_block_1.append_instruction(Instruction::Label(label_1));

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(8, reg, offset)),
                Operand::Register(Register::RAX),
            ));
            basic_block_1.append_instruction(mov);

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::tmp_symbol(arch::WORD_SIZE as _, symbol.clone())),
                Operand::Register(Register::R10),
            ));
            basic_block_1.append_instruction(lea);

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
                Operand::Immediate(Immediate::Immediate64(0)),
            ));
            basic_block_1.append_instruction(cmp);

            let jne = Instruction::Jmp(Jmp::new(Operand::Label(label_3), Some(Condition::NE)));
            basic_block_1.append_instruction(jne);

            function.insert_basic_block(2, basic_block_1);

            // 2:
            //   mov    %rax,(%r10)
            //   jmp    5f
            let mut basic_block_2 = BasicBlock::new();

            basic_block_2.append_instruction(Instruction::Label(label_2));

            let lea = Instruction::Mov(Mov::new(
                Operand::Register(Register::RAX),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
            ));
            basic_block_2.append_instruction(lea);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_5), None));
            basic_block_2.append_instruction(jmp);

            function.insert_basic_block(3, basic_block_2);

            // 3:
            //   cmp    %rax,(%r10)
            //   je     5f
            let mut basic_block_3 = BasicBlock::new();

            basic_block_3.append_instruction(Instruction::Label(label_3));

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
                Operand::Register(Register::RAX),
            ));
            basic_block_3.append_instruction(cmp);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_5), Some(Condition::E)));
            basic_block_3.append_instruction(jmp);

            function.insert_basic_block(4, basic_block_3);

            // 4:
            //   movq   $-1,(%r10)
            let mut basic_block_4 = BasicBlock::new();

            basic_block_4.append_instruction(Instruction::Label(label_4));

            let mov = Instruction::Mov(Mov::new(
                Operand::Immediate(Immediate::Immediate64(-1)),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
            ));
            basic_block_4.append_instruction(mov);

            function.insert_basic_block(5, basic_block_4);

            // 5:
            let mut basic_block_5 = BasicBlock::new();

            basic_block_5.append_instruction(Instruction::Label(label_5));

            function.insert_basic_block(6, basic_block_5);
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
        if state.apply(&mut function) {
            // Re-add function
            compiler_state.set_assembly_function(function);

            return Ok(target);
        }

        log::trace!("Prepare results");
        state.instrument(&mut function);

        // Re-add function
        compiler_state.set_assembly_function(function);

        return Ok(target);
    }
}
