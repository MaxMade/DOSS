//! Transformation pass to optimize (potential) static calls.

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt::Display;

use alloc::collections::btree_set::BTreeSet;
use alloc::collections::btree_set::Iter;

use crate::arch::arch;
use crate::assembly::basic_block::BasicBlock;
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
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::compiler::symbol::TemporarySymbol;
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

    fn apply(&self, results: &StaticCallResults, function: &Function) {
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
                panic!();

                let result = match results.iter().find(|result| {
                    log::error!("{} == {}", result.identifier.0, *info.paramter());
                    result.identifier.0 == *info.paramter() /* && result.identifier.1 == info.base_offset() + info.callback_offset() */
                }) {
                    Some(result) => result,
                    None => {
                        // Nothing to do here!
                        continue;
                    }
                };

                panic!("{}", result.symbol());
            }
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
            //   lea    <offset>(%<reg>),%rax
            //   lea    <symbol>(%ip),%r10
            //   cmpq   $0x0,(%rax)
            //   jne    2f
            let mut basic_block_0 = BasicBlock::new();

            basic_block_0.append_instruction(Instruction::Label(label_0));

            let lea = Instruction::Lea(Lea::new(
                Operand::Memory(Memory::base_displacement(8, reg, offset)),
                Operand::Register(Register::RAX),
            ));
            basic_block_0.append_instruction(lea);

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
