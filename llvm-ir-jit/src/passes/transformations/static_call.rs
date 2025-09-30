//! Transformation pass to optimize (potential) static calls.

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::ffi::c_void;
use core::fmt::Display;

use alloc::collections::btree_set::BTreeSet;
use alloc::collections::btree_set::Iter;

use crate::arch::arch;
use crate::assembly::add::Add;
use crate::assembly::basic_block::BasicBlock;
use crate::assembly::call::Call;
use crate::assembly::call::StaticCallSource;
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
use crate::compiler::symbol::SymbolType;
use crate::compiler::symbol::TemporarySymbol;
use crate::jit::jit::JIT;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::transformations::code_generation::CodeGenerationPass;

/// Results of static call instrumentation.
#[derive(Debug)]
pub struct StaticCallResult {
    identifier: (Register, usize),
    symbol: TemporarySymbol,
}

impl PartialEq for StaticCallResult {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.0 == other.identifier.0 && self.identifier.1 == other.identifier.1
    }
}

impl Eq for StaticCallResult {}

impl PartialOrd for StaticCallResult {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.identifier.0.partial_cmp(&other.identifier.0) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }

        match self.identifier.1.partial_cmp(&other.identifier.1) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }

        Some(Ordering::Equal)
    }
}

impl Ord for StaticCallResult {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.identifier.0.cmp(&other.identifier.0) {
            Ordering::Greater => { /* Check next member */ }
            ord => return ord,
        }

        match self.identifier.1.cmp(&other.identifier.1) {
            Ordering::Greater => { /* Check next member */ }
            ord => return ord,
        }

        Ordering::Equal
    }
}

impl Borrow<(Register, usize)> for StaticCallResult {
    fn borrow(&self) -> &(Register, usize) {
        &self.identifier
    }
}

impl StaticCallResult {
    const NO_RESULT: u64 = 0;
    const CONFLICTING_RESULT: u64 = u64::MAX;

    fn new(function: &Function, reg: Register, base_offset: usize) -> Self {
        let mut identifier = alloc::format!(
            "__static_call_{}_{}_{}",
            function.symbol().identifier(),
            reg,
            base_offset
        );
        identifier.retain(|c| c != '%');

        Self {
            symbol: TemporarySymbol::create(SymbolType::GlobalVariable, identifier, 8, 8, false),
            identifier: (reg, base_offset),
        }
    }

    /// Get [`TemporarySymbol`].
    pub fn symbol(&self) -> &TemporarySymbol {
        &self.symbol
    }
}

/// Errors associated with static call instrumentation.
#[derive(Debug)]
pub enum StaticCallError {
    /// No result was procuded.
    NoResult,

    /// Conflicting results were found.
    ConflictingResults,
}

impl Display for StaticCallError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StaticCallError::NoResult => write!(f, "No Result"),
            StaticCallError::ConflictingResults => write!(f, "Conflicting Results"),
        }
    }
}

/// Results of static call instrumentation.
#[derive(Debug)]
pub struct StaticCallResults(BTreeSet<StaticCallResult>);

impl StaticCallResults {
    /// Create new, empty [`StaticCallResults`].
    pub const fn new() -> Self {
        Self(BTreeSet::new())
    }

    /// Prepare result for [`StaticCallSource`].
    pub fn prepare(&mut self, function: &Function, src: &StaticCallSource) {
        let identifier = (src.paramter().clone(), src.base_offset());
        if !self.0.contains(&identifier) {
            let result = StaticCallResult::new(function, src.paramter().clone(), src.base_offset());
            self.0.insert(result);
        }
    }

    /// Try to get result for [`StaticCallSource`].
    pub fn get(&self, src: &StaticCallSource) -> Option<&StaticCallResult> {
        let identifier = (src.paramter().clone(), src.base_offset());
        self.0.get(&identifier)
    }

    /// Get [`Iterator`] over all [`StaticCallResult`].
    pub fn iter(&self) -> Iter<'_, StaticCallResult> {
        self.0.iter()
    }
}

#[derive(Debug)]
struct StaticCall {
    results: StaticCallResults,
}

impl StaticCall {
    fn new() -> Self {
        Self {
            results: StaticCallResults::new(),
        }
    }

    #[cfg(feature = "std")]
    fn apply(&self, results: &StaticCallResults, function: &mut Function) {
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
                    Some(info) => info,
                    None => {
                        // Nothing to do here!
                        continue;
                    }
                };

                let result = match results.iter().find(|result| {
                    result.identifier.0 == *info.paramter()
                        && result.identifier.1 == info.base_offset()
                }) {
                    Some(result) => result,
                    None => {
                        // Nothing to do here!
                        continue;
                    }
                };

                // Try to read value of symbol
                let value: u64 = match JIT.read(result.symbol()).try_into() {
                    Ok(value) => u64::from_ne_bytes(value),
                    Err(_) => continue,
                };

                match value {
                    StaticCallResult::NO_RESULT => {
                        log::debug!(
                            "Found no results for static-call instrumentation {}",
                            result.symbol()
                        );
                        continue;
                    }
                    StaticCallResult::CONFLICTING_RESULT => {
                        log::debug!(
                            "Found conflicting results found for static-call instrumentation {}",
                            result.symbol()
                        );
                        continue;
                    }
                    _ => {
                        // Procced with applying optimisation
                    }
                }

                let ptr = (value as usize + info.callback_offset()) as *const *const c_void;

                // Sanity check: ptr must belong to valid symbol
                let symbol = match JIT.symbol_by_addr(ptr as _) {
                    Some(symbol) => symbol,
                    None => panic!(),
                };
                log::trace!("Found surrounding symbol for inlining: {}", symbol);

                let ptr = unsafe { ptr.read_unaligned() };

                let symbol = match JIT.symbol_by_addr(ptr as _) {
                    Some(symbol) => symbol,
                    None => panic!(),
                };
                log::trace!("Inlining symbol: {}", symbol);

                call.set_target(Operand::Symbol(symbol));

                // Inlined target must be checked
                checks.insert(result);
            }
        }

        for check in checks {
            let reg = check.identifier.0;
            let offset = Immediate::smallest_imm(check.identifier.1 as _);
            let symbol = check.symbol();

            let label_0 = CodeGenerationPass::allocate_label();
            let label_1 = CodeGenerationPass::allocate_label();
            let label_2 = CodeGenerationPass::allocate_label();

            // 0:
            //   mov    <offset>(%<reg>),%rax
            //   cmp    <symbol>(%rip),%r10
            //   cmp    %rax,%r10
            //   je     2f
            let mut basic_block_0 = BasicBlock::new();

            basic_block_0.append_instruction(Instruction::Label(label_0));

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(8, reg, offset)),
                Operand::Register(Register::RAX),
            ));
            basic_block_0.append_instruction(mov);

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::tmp_symbol(arch::WORD_SIZE as _, symbol.clone())),
                Operand::Register(Register::R10),
            ));
            basic_block_0.append_instruction(lea);

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Register(Register::RAX),
                Operand::Register(Register::R10),
            ));
            basic_block_0.append_instruction(cmp);

            let je = Instruction::Jmp(Jmp::new(Operand::Label(label_2), Some(Condition::E)));
            basic_block_0.append_instruction(je);

            function.insert_basic_block(1, basic_block_0);

            // 1:
            //   // Save registers...
            //   movabs __jit_deoptimize,%rax
            //   call   *%rax
            //   // Restore registers
            //
            //   mov    %rbp,%rsp
            //   pop    %rbp
            //   jmp    <function>(%rip)
            let mut basic_block_1 = BasicBlock::new();

            basic_block_1.append_instruction(Instruction::Label(label_1));

            let sub = Instruction::Sub(Sub::new(
                Operand::Immediate(Immediate::Immediate8(0x30)),
                Operand::Register(Register::RSP),
            ));
            basic_block_1.append_instruction(sub);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RDI),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::RSP)),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RSI),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(1 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RDX),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(2 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RCX),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(3 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::R8),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(4 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::R9),
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(5 * arch::WORD_SIZE as i8),
                )),
            ));
            basic_block_1.append_instruction(mov);

            let jit_deoptimize = JIT.symbol("__jit_deoptimize").unwrap();
            let mov = Instruction::Mov(Mov::new(
                Operand::Symbol(jit_deoptimize),
                Operand::Register(Register::RAX),
            ));
            basic_block_1.append_instruction(mov);

            let call = Instruction::Call(Call::new(Operand::Register(Register::RAX)));
            basic_block_1.append_instruction(call);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::RSP)),
                Operand::Register(Register::RDI),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(1 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::RSI),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(2 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::RDX),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(3 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::RCX),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(4 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::R8),
            ));
            basic_block_1.append_instruction(mov);

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(
                    arch::WORD_SIZE as _,
                    Register::RSP,
                    Immediate::Immediate8(5 * arch::WORD_SIZE as i8),
                )),
                Operand::Register(Register::R9),
            ));
            basic_block_1.append_instruction(mov);

            let add = Instruction::Add(Add::new(
                Operand::Immediate(Immediate::Immediate8(0x30)),
                Operand::Register(Register::RSP),
            ));
            basic_block_1.append_instruction(add);

            let mov = Instruction::Mov(Mov::new(
                Operand::Register(Register::RBP),
                Operand::Register(Register::RSP),
            ));
            basic_block_1.append_instruction(mov);

            let pop = Instruction::Pop(Pop::new(Operand::Register(Register::RBP)));
            basic_block_1.append_instruction(pop);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Symbol(function.symbol()), None));
            basic_block_1.append_instruction(jmp);

            // 2:
            let mut basic_block_2 = BasicBlock::new();

            basic_block_2.append_instruction(Instruction::Label(label_2));

            function.insert_basic_block(3, basic_block_2);
        }
    }

    fn prepare_results(&mut self, function: &Function) {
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

                self.results.prepare(function, info);
            }
        }
    }

    fn instrument(&self, function: &mut Function) {
        for result in self.results.0.iter() {
            let (reg, offset) = &result.identifier;
            let reg = reg.clone();
            let offset = Immediate::smallest_imm(*offset as _);
            let symbol = &result.symbol;

            let label_0 = CodeGenerationPass::allocate_label();
            let label_1 = CodeGenerationPass::allocate_label();
            let label_2 = CodeGenerationPass::allocate_label();
            let label_3 = CodeGenerationPass::allocate_label();
            let label_4 = CodeGenerationPass::allocate_label();

            // 0:
            //   mov    <offset>(%<reg>),%rax
            //   lea    <symbol>(%rip),%r10
            //   cmpq   $0x0,(%rax)
            //   jne    2f
            let mut basic_block_0 = BasicBlock::new();

            basic_block_0.append_instruction(Instruction::Label(label_0));

            let mov = Instruction::Mov(Mov::new(
                Operand::Memory(Memory::base_displacement(8, reg, offset)),
                Operand::Register(Register::RAX),
            ));
            basic_block_0.append_instruction(mov);

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::tmp_symbol(arch::WORD_SIZE as _, symbol.clone())),
                Operand::Register(Register::R10),
            ));
            basic_block_0.append_instruction(lea);

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
                Operand::Immediate(Immediate::Immediate64(0)),
            ));
            basic_block_0.append_instruction(cmp);

            let jne = Instruction::Jmp(Jmp::new(Operand::Label(label_2), Some(Condition::NE)));
            basic_block_0.append_instruction(jne);

            function.insert_basic_block(1, basic_block_0);

            // 1:
            //   mov    %rax,(%r10)
            //   jmp    4f
            let mut basic_block_1 = BasicBlock::new();

            basic_block_1.append_instruction(Instruction::Label(label_1));

            let lea = Instruction::Mov(Mov::new(
                Operand::Register(Register::RAX),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
            ));
            basic_block_1.append_instruction(lea);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_4), None));
            basic_block_1.append_instruction(jmp);

            function.insert_basic_block(2, basic_block_1);

            // 2:
            //   cmp    %rax,(%r10)
            //   je     4f
            let mut basic_block_2 = BasicBlock::new();

            basic_block_2.append_instruction(Instruction::Label(label_2));

            let cmp = Instruction::Cmp(Cmp::new(
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
                Operand::Register(Register::RAX),
            ));
            basic_block_2.append_instruction(cmp);

            let jmp = Instruction::Jmp(Jmp::new(Operand::Label(label_4), Some(Condition::E)));
            basic_block_2.append_instruction(jmp);

            function.insert_basic_block(3, basic_block_2);

            // 3:
            //   movq   $-1,(%r10)
            let mut basic_block_3 = BasicBlock::new();

            basic_block_3.append_instruction(Instruction::Label(label_3));

            let mov = Instruction::Mov(Mov::new(
                Operand::Immediate(Immediate::Immediate64(-1)),
                Operand::Memory(Memory::base(arch::WORD_SIZE as _, Register::R10)),
            ));
            basic_block_3.append_instruction(mov);

            function.insert_basic_block(4, basic_block_3);

            // 4:
            let mut basic_block_4 = BasicBlock::new();

            basic_block_4.append_instruction(Instruction::Label(label_4));

            function.insert_basic_block(5, basic_block_4);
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
        return &[PassIdentifier::StaticCallPost];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        return &[
            PassIdentifier::StaticCallPre,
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
            PassIdentifier::StaticCallPost,
            symbol.identifier()
        );

        let mut state = StaticCall::new();
        let mut function = compiler_state.take_assembly_function();

        #[cfg(feature = "std")]
        if let Some(results) = compiler_state.static_call_results() {
            state.apply(results, &mut function);

            // Re-add function
            compiler_state.set_assembly_function(function);

            return Ok(target);
        }

        log::trace!("Prepare results");
        state.prepare_results(&function);

        log::trace!("Prepare results");
        state.instrument(&mut function);

        // Propagate results
        let mut results = StaticCallResults::new();
        core::mem::swap(&mut results, &mut state.results);
        compiler_state.set_static_call_results(results);

        // Re-add function
        compiler_state.set_assembly_function(function);

        return Ok(target);
    }
}
