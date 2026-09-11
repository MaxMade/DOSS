//! Transformations of (lowered) intermediate representation to individual assembly instructions.

use core::sync::atomic;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::SizedOperand as _;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;

use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::VirtualRegister as LirVirtualRegister;
use crate::lowered::shift::Direction as LirShiftDirection;
use crate::lowered::shift::Mode as LirShiftMode;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use crate::lowered::atomics::Ordering as LirOrdering;
use crate::lowered::label::Label as LirLabel;
use crate::lowered::operand::GlobalVariable as LirGlobalVariable;
use crate::lowered::operand::Immediate as LirImmediate;
use crate::lowered::operand::LocalVariable as LirLocalSymbol;
use crate::lowered::operand::Operand as LirOperand;
use crate::lowered::operand::PhysicalRegister as LirPhysRegister;
use crate::lowered::operand::PhysicalRegisterIndirect as LirPhysRegisterIndirect;
use crate::lowered::predicate::Predicate as LirPredicate;

use crate::assembly::add::Add as AsmAdd;
use crate::assembly::and::And as AsmAnd;
use crate::assembly::basic_block::BasicBlock as AsmBasicBlock;
use crate::assembly::bsf::BSF as AsmBSF;
use crate::assembly::bsr::BSR as AsmBSR;
use crate::assembly::call::Call as AsmCall;
use crate::assembly::cmov::CMov as AsmCMov;
use crate::assembly::cmp::Cmp as AsmCmp;
use crate::assembly::cmpxchg::CmpXChg as AsmCmpXchg;
use crate::assembly::condition::Condition as AsmCondition;
use crate::assembly::convert::CDQ as AsmCDQ;
use crate::assembly::convert::CQO as AsmCQO;
use crate::assembly::convert::CWD as AsmCWD;
use crate::assembly::div::Div as AsmDiv;
use crate::assembly::div::IDiv as AsmIDiv;
use crate::assembly::function::Function as AsmFunction;
use crate::assembly::global_variable::GlobalVariable as AsmGlobalVariable;
use crate::assembly::imul::IMul as AsmIMul;
use crate::assembly::instruction::Instruction as AsmInstruction;
use crate::assembly::instruction::Prefix as AsmPrefix;
use crate::assembly::int::Int3 as AsmInt3;
use crate::assembly::jmp::Jmp as AsmJmp;
use crate::assembly::lea::Lea as AsmLea;
use crate::assembly::mfence::MFence as AsmMFence;
use crate::assembly::mov::Mov as AsmMov;
use crate::assembly::mov::MovSB as AsmMovSB;
use crate::assembly::mov::MovSQ as AsmMovSQ;
use crate::assembly::mov::MovSX as AsmMovSX;
use crate::assembly::mov::MovZX as AsmMovZX;
use crate::assembly::mov::StoSB as AsmStoSB;
use crate::assembly::mov::StoSQ as AsmStoSQ;
use crate::assembly::neg::Neg as AsmNeg;
use crate::assembly::operand::Immediate as AsmImmediate;
use crate::assembly::operand::Label as AsmLabel;
use crate::assembly::operand::Memory as AsmMemory;
use crate::assembly::operand::Operand as AsmOperand;
use crate::assembly::operand::Register as AsmRegister;
use crate::assembly::operand::Scale as AsmScale;
use crate::assembly::operand::Segment as AsmSegment;
use crate::assembly::or::Or as AsmOr;
use crate::assembly::pop::Pop as AsmPop;
use crate::assembly::push::Push as AsmPush;
use crate::assembly::ret::Ret as AsmRet;
use crate::assembly::setcc::SetCC as AsmSetCC;
use crate::assembly::shift::SAL as AsmSAL;
use crate::assembly::shift::SAR as AsmSAR;
use crate::assembly::shift::SHL as AsmSHL;
use crate::assembly::shift::SHR as AsmSHR;
use crate::assembly::sub::Sub as AsmSub;
use crate::assembly::xadd::XAdd as AsmXAdd;
use crate::assembly::xchg::XChg as AsmXChg;
use crate::assembly::xor::Xor as AsmXor;

struct State {
    /// Calculated stack Frame for traget [`LirFunction`].
    stack_frame: BTreeMap<LirLocalSymbol, u32>, // must be cleared
    /// [`AsmLabel`]s for traget [`LirFunction`].
    labels: BTreeMap<LirLabel, AsmLabel>, // must be cleared
    /// [`AsmLabel`]s for traget [`LirFunction`].
    parameters: BTreeMap<LirVirtualRegister, AsmRegister>, // must be cleared
}

impl State {
    fn new() -> Self {
        Self {
            stack_frame: BTreeMap::new(),
            labels: BTreeMap::new(),
            parameters: BTreeMap::new(),
        }
    }
}

/// Mapping between lowered [`Label`s](crate::lowered::label::Label) to assembly [`Label`s](crate::assembly::operand::Label).
#[derive(Debug)]
pub struct LabelMapping {
    lir_to_asm: BTreeMap<LirLabel, AsmLabel>,
    asm_to_lir: BTreeMap<AsmLabel, LirLabel>,
}
impl LabelMapping {
    /// Get mapping from lowered [`Label`](crate::lowered::label::Label) to assembly [`Label`](crate::assembly::operand::Label).
    pub fn lir_to_asm(&self, label: &LirLabel) -> Option<&AsmLabel> {
        self.lir_to_asm.get(label)
    }

    /// Get mapping from lowered [`Label`](crate::lowered::label::Label) to assembly [`Label`](crate::assembly::operand::Label).
    pub fn asm_to_lir(&self, label: &AsmLabel) -> Option<&LirLabel> {
        self.asm_to_lir.get(label)
    }
}

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct CodeGenerationPass {}

impl CodeGenerationPass {
    /// Create a new `CodeGenerationPass` pass.
    pub fn new() -> Self {
        Self {}
    }

    /// Assemble global variable.
    pub fn assemble_global_variable(
        compiler: &Compiler,
        lir_global_variable: LirGlobalVariable,
    ) -> AsmGlobalVariable {
        let symbol = lir_global_variable.symbol().clone();
        let initializer =
            Self::assemble_static_lir_operand(compiler, lir_global_variable.initializer());

        AsmGlobalVariable::new(symbol, initializer)
    }

    fn assemble_lir_operand(
        state: &mut State,
        compiler_state: &CompilerState,
        operand: &LirOperand,
    ) -> AsmOperand {
        match operand {
            LirOperand::Symbol(symbol) => AsmOperand::Symbol(symbol.clone()),
            LirOperand::SymbolWithOffset(symbol, offset) => {
                AsmOperand::Memory(AsmMemory::symbol_displacement(
                    arch::WORD_SIZE,
                    symbol.clone(),
                    AsmImmediate::Immediate32(i32::try_from(*offset).unwrap()),
                ))
            }
            LirOperand::LocalVariable(lir_local_symbol) => AsmOperand::Memory(
                Self::assemble_lir_local_symbol(state, compiler_state, &lir_local_symbol),
            ),
            LirOperand::Label(lir_label) => {
                AsmOperand::Label(Self::assemble_lir_label(state, compiler_state, lir_label))
            }
            LirOperand::Immediate(lir_immediate) => {
                AsmOperand::Immediate(Self::assemble_static_lir_immediate(lir_immediate))
            }
            LirOperand::Blob(lir_operands) => {
                Self::assemble_lir_blob(state, compiler_state, &lir_operands[..])
            }
            LirOperand::Null(size) => AsmOperand::Null(*size),
            LirOperand::String(string) => AsmOperand::String(string.clone()),
            LirOperand::PhysicalRegister(lir_phys_reg) => {
                AsmOperand::Register(Self::assemble_static_lir_phys_reg(lir_phys_reg))
            }
            LirOperand::PhysicalRegisterIndirect(lir_phys_reg_indirect) => AsmOperand::Memory(
                Self::assemble_static_lir_phys_reg_indirect(lir_phys_reg_indirect),
            ),
            LirOperand::PhysicalRegisterIndirectOffset(lir_phys_reg_indirect, offset) => {
                AsmOperand::Memory(Self::assemble_static_lir_phys_reg_indirect_offset(
                    lir_phys_reg_indirect,
                    *offset,
                ))
            }
            LirOperand::PhysicalRegisterPair(_, _) => todo!(),
            LirOperand::VirtualRegister(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::VirtualRegisterIndirect(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::VirtualRegisterPair(_, _) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::InlineAssembly(_) => todo!(),
        }
    }

    fn assemble_lir_local_symbol(
        state: &State,
        compiler_state: &CompilerState,
        lir_local_symbol: &LirLocalSymbol,
    ) -> AsmMemory {
        let _ = compiler_state;

        let offset = *state.stack_frame.get(&lir_local_symbol).unwrap();
        AsmMemory::base_displacement(
            lir_local_symbol.size as usize,
            AsmRegister::RBP,
            AsmImmediate::Immediate64(-i64::try_from(offset).unwrap()),
        )
    }

    fn assemble_lir_label(
        state: &State,
        compiler_state: &CompilerState,
        lir_label: &LirLabel,
    ) -> AsmLabel {
        let _ = compiler_state;

        match state.labels.get(&lir_label) {
            Some(asm_label) => *asm_label,
            None => panic!("Unable to find associated label for \"{}\"", lir_label),
        }
    }

    fn assemble_static_lir_immediate(lir_immediate: &LirImmediate) -> AsmImmediate {
        match lir_immediate {
            crate::lowered::operand::Immediate::Imm8(value) => {
                AsmImmediate::Immediate8(*value as _)
            }
            crate::lowered::operand::Immediate::Imm16(value) => {
                AsmImmediate::Immediate16(*value as _)
            }
            crate::lowered::operand::Immediate::Imm32(value) => {
                AsmImmediate::Immediate32(*value as _)
            }
            crate::lowered::operand::Immediate::Imm64(value) => {
                AsmImmediate::Immediate64(*value as _)
            }
        }
    }

    fn assemble_static_lir_phys_reg(lir_phys_reg: &LirPhysRegister) -> AsmRegister {
        match lir_phys_reg {
            crate::lowered::operand::PhysicalRegister::RAX => AsmRegister::RAX,
            crate::lowered::operand::PhysicalRegister::RBX => AsmRegister::RBX,
            crate::lowered::operand::PhysicalRegister::RCX => AsmRegister::RCX,
            crate::lowered::operand::PhysicalRegister::RDX => AsmRegister::RDX,
            crate::lowered::operand::PhysicalRegister::RDI => AsmRegister::RDI,
            crate::lowered::operand::PhysicalRegister::RSI => AsmRegister::RSI,
            crate::lowered::operand::PhysicalRegister::RBP => AsmRegister::RBP,
            crate::lowered::operand::PhysicalRegister::RSP => AsmRegister::RSP,
            crate::lowered::operand::PhysicalRegister::R8 => AsmRegister::R8,
            crate::lowered::operand::PhysicalRegister::R9 => AsmRegister::R9,
            crate::lowered::operand::PhysicalRegister::R10 => AsmRegister::R10,
            crate::lowered::operand::PhysicalRegister::R11 => AsmRegister::R11,
            crate::lowered::operand::PhysicalRegister::R12 => AsmRegister::R12,
            crate::lowered::operand::PhysicalRegister::R13 => AsmRegister::R13,
            crate::lowered::operand::PhysicalRegister::R14 => AsmRegister::R14,
            crate::lowered::operand::PhysicalRegister::R15 => AsmRegister::R15,
            crate::lowered::operand::PhysicalRegister::EAX => AsmRegister::EAX,
            crate::lowered::operand::PhysicalRegister::EBX => AsmRegister::EBX,
            crate::lowered::operand::PhysicalRegister::ECX => AsmRegister::ECX,
            crate::lowered::operand::PhysicalRegister::EDX => AsmRegister::EDX,
            crate::lowered::operand::PhysicalRegister::EDI => AsmRegister::EDI,
            crate::lowered::operand::PhysicalRegister::ESI => AsmRegister::ESI,
            crate::lowered::operand::PhysicalRegister::EBP => AsmRegister::EBP,
            crate::lowered::operand::PhysicalRegister::ESP => AsmRegister::ESP,
            crate::lowered::operand::PhysicalRegister::AX => AsmRegister::AX,
            crate::lowered::operand::PhysicalRegister::BX => AsmRegister::BX,
            crate::lowered::operand::PhysicalRegister::CX => AsmRegister::CX,
            crate::lowered::operand::PhysicalRegister::DX => AsmRegister::DX,
            crate::lowered::operand::PhysicalRegister::DI => AsmRegister::DI,
            crate::lowered::operand::PhysicalRegister::SI => AsmRegister::SI,
            crate::lowered::operand::PhysicalRegister::BP => AsmRegister::BP,
            crate::lowered::operand::PhysicalRegister::SP => AsmRegister::SP,
            crate::lowered::operand::PhysicalRegister::AL => AsmRegister::AL,
            crate::lowered::operand::PhysicalRegister::BL => AsmRegister::BL,
            crate::lowered::operand::PhysicalRegister::CL => AsmRegister::CL,
            crate::lowered::operand::PhysicalRegister::DL => AsmRegister::DL,
            crate::lowered::operand::PhysicalRegister::AH => AsmRegister::AH,
            crate::lowered::operand::PhysicalRegister::BH => AsmRegister::BH,
            crate::lowered::operand::PhysicalRegister::CH => AsmRegister::CH,
            crate::lowered::operand::PhysicalRegister::DH => AsmRegister::DH,
            crate::lowered::operand::PhysicalRegister::R8D => AsmRegister::R8D,
            crate::lowered::operand::PhysicalRegister::R9D => AsmRegister::R9D,
            crate::lowered::operand::PhysicalRegister::R10D => AsmRegister::R10D,
            crate::lowered::operand::PhysicalRegister::R11D => AsmRegister::R11D,
            crate::lowered::operand::PhysicalRegister::R12D => AsmRegister::R12D,
            crate::lowered::operand::PhysicalRegister::R13D => AsmRegister::R13D,
            crate::lowered::operand::PhysicalRegister::R14D => AsmRegister::R14D,
            crate::lowered::operand::PhysicalRegister::R15D => AsmRegister::R15D,
            crate::lowered::operand::PhysicalRegister::R8W => AsmRegister::R8W,
            crate::lowered::operand::PhysicalRegister::R9W => AsmRegister::R9W,
            crate::lowered::operand::PhysicalRegister::R10W => AsmRegister::R10W,
            crate::lowered::operand::PhysicalRegister::R11W => AsmRegister::R11W,
            crate::lowered::operand::PhysicalRegister::R12W => AsmRegister::R12W,
            crate::lowered::operand::PhysicalRegister::R13W => AsmRegister::R13W,
            crate::lowered::operand::PhysicalRegister::R14W => AsmRegister::R14W,
            crate::lowered::operand::PhysicalRegister::R15W => AsmRegister::R15W,
            crate::lowered::operand::PhysicalRegister::SIL => AsmRegister::SIL,
            crate::lowered::operand::PhysicalRegister::DIL => AsmRegister::DIL,
            crate::lowered::operand::PhysicalRegister::BPL => AsmRegister::BPL,
            crate::lowered::operand::PhysicalRegister::SPL => AsmRegister::SPL,
            crate::lowered::operand::PhysicalRegister::R8B => AsmRegister::R8B,
            crate::lowered::operand::PhysicalRegister::R9B => AsmRegister::R9B,
            crate::lowered::operand::PhysicalRegister::R10B => AsmRegister::R10B,
            crate::lowered::operand::PhysicalRegister::R11B => AsmRegister::R11B,
            crate::lowered::operand::PhysicalRegister::R12B => AsmRegister::R12B,
            crate::lowered::operand::PhysicalRegister::R13B => AsmRegister::R13B,
            crate::lowered::operand::PhysicalRegister::R14B => AsmRegister::R14B,
            crate::lowered::operand::PhysicalRegister::R15B => AsmRegister::R15B,
            _ => {
                panic!(
                    "Address the {} directly is currently not supported!",
                    lir_phys_reg
                );
            }
        }
    }

    fn assemble_static_lir_phys_reg_indirect(
        lir_phys_reg_indirect: &LirPhysRegisterIndirect,
    ) -> AsmMemory {
        let asm_phys_reg = Self::assemble_static_lir_phys_reg(&lir_phys_reg_indirect.phys_reg);
        let asm_memory = AsmMemory::base(lir_phys_reg_indirect.size as usize, asm_phys_reg);
        asm_memory
    }

    fn assemble_static_lir_predicate(lir_predicate: LirPredicate) -> AsmCondition {
        match lir_predicate {
            LirPredicate::Eq => AsmCondition::E,
            LirPredicate::Ne => AsmCondition::NE,
            LirPredicate::SGt => AsmCondition::G,
            LirPredicate::SGe => AsmCondition::GE,
            LirPredicate::SLt => AsmCondition::L,
            LirPredicate::SLe => AsmCondition::LE,
            LirPredicate::UGt => AsmCondition::A,
            LirPredicate::UGe => AsmCondition::AE,
            LirPredicate::ULt => AsmCondition::B,
            LirPredicate::ULe => AsmCondition::BE,
            LirPredicate::True => panic!("LirPredicate::True is not supported for resolving"),
            LirPredicate::False => panic!("LirPredicate::False is not supported for resolving"),
        }
    }

    fn assemble_lir_blob(
        state: &mut State,
        compiler_state: &CompilerState,
        lir_blob: &[LirOperand],
    ) -> AsmOperand {
        AsmOperand::Blob(
            lir_blob
                .iter()
                .map(|lir_operand| Self::assemble_lir_operand(state, compiler_state, lir_operand))
                .collect(),
        )
    }

    fn assemble_static_lir_blob(compiler: &Compiler, lir_blob: &[LirOperand]) -> AsmOperand {
        AsmOperand::Blob(
            lir_blob
                .iter()
                .map(|lir_operand| Self::assemble_static_lir_operand(compiler, lir_operand))
                .collect(),
        )
    }

    fn assemble_intrinsic_returnaddress(symbol: &Symbol) -> AsmFunction {
        // Create returnaddress function
        //
        // returnaddress:
        //  push %rbp
        //  mov %rsp, %rbp
        //
        //  xor %rax, %rax
        //  cmp $0, %rdi
        //  cmove 8(%rbp), %rax
        //
        //  mov %rbp, %rsp
        //  pop %rbp
        //  ret

        let identifier = symbol.identifier();
        log::trace!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let mut asm_function = AsmFunction::new(symbol.clone());

        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let imm_0 = AsmOperand::Immediate(AsmImmediate::Immediate64(0));
        let ret = AsmOperand::Memory(AsmMemory::base_displacement(
            8,
            AsmRegister::RBP,
            AsmImmediate::Immediate8(8),
        ));

        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Xor(AsmXor::new(rax.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Cmp(AsmCmp::new(rdi.clone(), imm_0.clone())));
        asm_basic_block.append_instruction(AsmInstruction::CMov(AsmCMov::new(
            ret.clone(),
            rax.clone(),
            AsmCondition::E,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        asm_function
    }

    fn assemble_intrinsic_memcpy(symbol: &Symbol) -> AsmFunction {
        // Create memcpy function
        //
        // memcpy:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  movq %rdi, %rax
        //
        //  movq %rdx, %rcx
        //  shr %rcx, $3
        //  rep movsq
        //
        //  movq %rdx, %rcx
        //  and %rcx, $7
        //  rep movsb
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = symbol.identifier();
        log::trace!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let mut asm_function = AsmFunction::new(symbol.clone());

        let imm_3 = AsmOperand::Immediate(AsmImmediate::Immediate8(3));
        let imm_7 = AsmOperand::Immediate(AsmImmediate::Immediate64(7));
        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rcx = AsmOperand::Register(AsmRegister::RCX);
        let rdx = AsmOperand::Register(AsmRegister::RDX);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdi.clone(), rax.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHR(AsmSHR::new(imm_3, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::MovSQ(AsmMovSQ::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::And(AsmAnd::new(imm_7, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::MovSB(AsmMovSB::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        asm_function
    }

    fn assemble_intrinsic_memset(symbol: &Symbol) -> AsmFunction {
        // Create memset function
        //
        // memset:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  andq %rsi, $7
        //  movq %rdi, %r8
        //
        //  movq %rsi, %rax
        //  shlq %rax, $8
        //  orq %rsi, %rax
        //  movq %rax, %rsi
        //  shlq %rax, $16
        //  orq %rsi, %rax
        //  movq %rax, %rsi
        //  shlq %rax, $32
        //  orq %rsi, %rax
        //  movq %rdx, %rcx
        //  shr %rcx, $3
        //  rep stosq
        //
        //  movq %rdx, %rcx
        //  andq %rcx, $7
        //  rep stosb
        //
        //  movq %r8, %rax
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = symbol.identifier();
        log::trace!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let mut asm_function = AsmFunction::new(symbol.clone());

        let imm_3 = AsmOperand::Immediate(AsmImmediate::Immediate8(3));
        let imm_7 = AsmOperand::Immediate(AsmImmediate::Immediate64(7));
        let imm_8 = AsmOperand::Immediate(AsmImmediate::Immediate64(8));
        let imm_16 = AsmOperand::Immediate(AsmImmediate::Immediate64(16));
        let imm_32 = AsmOperand::Immediate(AsmImmediate::Immediate64(32));
        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rsi = AsmOperand::Register(AsmRegister::RSI);
        let rcx = AsmOperand::Register(AsmRegister::RCX);
        let rdx = AsmOperand::Register(AsmRegister::RDX);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let r8 = AsmOperand::Register(AsmRegister::R8);
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::And(AsmAnd::new(imm_7.clone(), rsi.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdi.clone(), r8.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsi.clone(), rax.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHL(AsmSHL::new(imm_8, rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Or(AsmOr::new(rsi.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rax.clone(), rsi.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHL(AsmSHL::new(imm_16, rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Or(AsmOr::new(rsi.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rax.clone(), rsi.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHL(AsmSHL::new(imm_32, rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Or(AsmOr::new(rsi.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHR(AsmSHR::new(imm_3, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::StoSQ(AsmStoSQ::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::And(AsmAnd::new(imm_7, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::StoSB(AsmStoSB::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(r8.clone(), rax.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        asm_function
    }

    fn assemble_intrinsic_cttz<const WIDTH: usize>(symbol: &Symbol) -> AsmFunction {
        // cttz:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  bsrq %rdi, %rax
        //  mov $64, %rdi
        //  cmovz %rdi, %rax
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = symbol.identifier();
        log::trace!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let mut asm_function = AsmFunction::new(symbol.clone());

        let imm = AsmOperand::Immediate(AsmImmediate::Immediate8(i8::try_from(WIDTH).unwrap()));
        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::BSF(AsmBSF::new(rdi.clone(), rax.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Mov(AsmMov::new(imm, rdi.clone())));

        asm_basic_block.append_instruction(AsmInstruction::CMov(AsmCMov::new(
            rdi,
            rax,
            AsmCondition::Z,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        asm_function
    }

    fn assemble_intrinsic_ctlz<const WIDTH: usize>(symbol: &Symbol) -> AsmFunction {
        if WIDTH < 16 || !WIDTH.is_power_of_two() {
            panic!("Unable to generate llvm.cttz.i{}", WIDTH);
        }

        // cttz:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  bsrq %rdi, %rax
        //  mov $64, %rdi
        //  cmovz %rdi, %rax
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = symbol.identifier();
        log::trace!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let mut asm_function = AsmFunction::new(symbol.clone());

        let imm = AsmOperand::Immediate(AsmImmediate::Immediate8(i8::try_from(WIDTH).unwrap()));
        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI.resize(WIDTH / 8));
        let rax = AsmOperand::Register(AsmRegister::RAX.resize(WIDTH / 8));
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::BSR(AsmBSR::new(rdi.clone(), rax.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Mov(AsmMov::new(imm, rdi.clone())));

        asm_basic_block.append_instruction(AsmInstruction::CMov(AsmCMov::new(
            rdi,
            rax,
            AsmCondition::Z,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        asm_function
    }

    fn assemble_intrinsic_trap(symbol: &Symbol) -> AsmFunction {
        // trap:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  int3
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = symbol.identifier();
        log::trace!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let mut asm_function = AsmFunction::new(symbol.clone());

        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block.append_instruction(AsmInstruction::Int3(AsmInt3::new()));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        asm_function
    }

    /// Allocate a fresh [`AsmLabel`].
    pub fn allocate_label() -> AsmLabel {
        static LABEL_COUNT: atomic::AtomicUsize = atomic::AtomicUsize::new(0);
        AsmLabel::new(LABEL_COUNT.fetch_add(1, atomic::Ordering::Relaxed))
    }

    fn assemble_static_lir_operand(compiler: &Compiler, lir_operand: &LirOperand) -> AsmOperand {
        match lir_operand {
            LirOperand::LocalVariable(_) => todo!(),
            LirOperand::Symbol(symbol) => AsmOperand::Symbol(symbol.clone()),
            LirOperand::SymbolWithOffset(symbol, offset) => {
                AsmOperand::Memory(AsmMemory::symbol_displacement(
                    arch::WORD_SIZE,
                    symbol.clone(),
                    AsmImmediate::smallest_imm(i64::try_from(*offset).unwrap()),
                ))
            }
            LirOperand::Label(_) => todo!(),
            LirOperand::Immediate(immediate) => {
                AsmOperand::Immediate(Self::assemble_static_lir_immediate(immediate))
            }
            LirOperand::VirtualRegister(_) => todo!(),
            LirOperand::VirtualRegisterPair(_, _) => todo!(),
            LirOperand::PhysicalRegister(_) => todo!(),
            LirOperand::PhysicalRegisterPair(_, _) => todo!(),
            LirOperand::VirtualRegisterIndirect(_) => todo!(),
            LirOperand::PhysicalRegisterIndirect(_) => todo!(),
            LirOperand::PhysicalRegisterIndirectOffset(lir_phys_reg_indirect, offset) => {
                AsmOperand::Memory(Self::assemble_static_lir_phys_reg_indirect_offset(
                    lir_phys_reg_indirect,
                    *offset,
                ))
            }
            LirOperand::Blob(blob) => Self::assemble_static_lir_blob(compiler, &blob[..]),
            LirOperand::Null(size) => AsmOperand::Null(*size),
            LirOperand::String(string) => AsmOperand::String(string.clone()),
            LirOperand::InlineAssembly(_) => todo!(),
        }
    }

    fn assemble_static_lir_phys_reg_indirect_offset(
        lir_phys_reg_indirect: &LirPhysRegisterIndirect,
        offset: isize,
    ) -> AsmMemory {
        let asm_phys_reg = Self::assemble_static_lir_phys_reg(&lir_phys_reg_indirect.phys_reg);
        let asm_offset = AsmImmediate::smallest_imm(offset as _);
        let asm_memory = AsmMemory::base_displacement(
            lir_phys_reg_indirect.size as usize,
            asm_phys_reg,
            asm_offset,
        );
        asm_memory
    }
}

impl Pass for CodeGenerationPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::CodeGeneration]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
            PassIdentifier::CallingConvention,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, state: &mut CompilerState) {
        state.invalidate_assembly_function();
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::CodeGeneration,
            symbol.identifier()
        );

        //
        // Handle intrinsics
        //
        let identifier = symbol.identifier();
        if identifier == "llvm.memcpy.p0.p0.i64" {
            let asm_function = Self::assemble_intrinsic_memcpy(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.memset.p0.i64" {
            let asm_function = Self::assemble_intrinsic_memset(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.cttz.i16" {
            let asm_function = Self::assemble_intrinsic_cttz::<16>(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.cttz.i32" {
            let asm_function = Self::assemble_intrinsic_cttz::<32>(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.cttz.i64" {
            let asm_function = Self::assemble_intrinsic_cttz::<64>(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.ctlz.i16" {
            let asm_function = Self::assemble_intrinsic_ctlz::<16>(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.ctlz.i32" {
            let asm_function = Self::assemble_intrinsic_ctlz::<32>(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.ctlz.i64" {
            let asm_function = Self::assemble_intrinsic_ctlz::<64>(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.returnaddress" {
            let asm_function = Self::assemble_intrinsic_returnaddress(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        } else if identifier == "llvm.trap" {
            let asm_function = Self::assemble_intrinsic_trap(&symbol);
            compiler_state.set_assembly_function(asm_function);
            return Ok(target);
        }

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let mut state = State::new();
        let mut lir_function = compiler_state.take_lowered_function();

        //
        // Create empty function (if necessary)
        //
        let mut asm_function = AsmFunction::new(symbol);
        asm_function.set_debug_loc(lir_function.get_debug_loc().cloned());

        //
        // Create lookup map for parameter registers
        //
        for (asm_reg, lir_reg) in arch::ASSEMBLY_PARAM_REGS
            .iter()
            .zip(lir_function.virt_parameter_iter())
        {
            let asm_reg = asm_reg.resize(lir_reg.size());

            state.parameters.insert(lir_reg.clone(), asm_reg);
        }

        //
        // Prepare "analysis" state
        //
        let mut label_mappings = LabelMapping {
            lir_to_asm: BTreeMap::new(),
            asm_to_lir: BTreeMap::new(),
        };

        //
        // Allocate a fresh label per basic block
        //
        for lir_basic_block in lir_function.basic_blocks() {
            let asm_label = Self::allocate_label();

            // Update map from LIR to Asm labels
            let lir_label = lir_basic_block.label();
            state.labels.insert(lir_label.clone(), asm_label);
        }

        //
        // Check for variadic functions and prepare necessary structs
        //
        let is_variadic = lir_function.variadic();
        let lir_va_reg_save_area = match is_variadic {
            true => Some(lir_function.allocate_local_variable(48, 8)),
            false => None,
        };

        //
        // Sort local variables by alignment
        //
        let mut local_symbols: Vec<_> = lir_function.local_variables().cloned().collect();
        local_symbols.sort_by(|x, y| y.alignment.cmp(&x.alignment));
        if let Some(local_symbol) = local_symbols.first() {
            if local_symbol.alignment as usize > arch::STACK_ALIGNMENT {
                todo!("Unnatural alignment of local variables is currently unsupported");
            }
        }

        //
        // Calculate stack layout based on required alignment/size
        //
        let mut stack_frame_size = 0;
        for local_symbol in local_symbols.iter().cloned() {
            let alignment = local_symbol.alignment;
            let size = local_symbol.size;

            // Allocate memory
            stack_frame_size += size;

            // Meet required alignment
            stack_frame_size = (stack_frame_size + alignment - 1) & !(alignment - 1);

            log::trace!(
                "Local Symbol \"{}\" (size: {}, alignment: {}) at -{}(%rbp)",
                local_symbol,
                size,
                alignment,
                stack_frame_size
            );

            let prior = state.stack_frame.insert(local_symbol, stack_frame_size);
            if let Some(local_symbol) = prior {
                panic!("Found duplicate local symbol: {}", local_symbol);
            }
        }
        stack_frame_size = (stack_frame_size + arch::STACK_ALIGNMENT as u32 - 1)
            & !(arch::STACK_ALIGNMENT as u32 - 1);

        //
        // Generate function prologue:
        //
        let mut asm_basic_block = AsmBasicBlock::new();

        // push %rbp
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(
            AsmOperand::Register(AsmRegister::RBP),
        )));
        // mov %rsp, %rbp
        asm_basic_block.append_instruction(AsmInstruction::Mov(AsmMov::new(
            AsmOperand::Register(AsmRegister::RSP),
            AsmOperand::Register(AsmRegister::RBP),
        )));
        // sub %rsp, $x
        asm_basic_block.append_instruction(AsmInstruction::Sub(AsmSub::new(
            AsmOperand::Immediate(AsmImmediate::Immediate32(
                i32::try_from(stack_frame_size).unwrap(),
            )),
            AsmOperand::Register(AsmRegister::RSP),
        )));
        // XXX: Inline first part of llvm.va_start
        if is_variadic {
            let lir_va_reg_save_area = lir_va_reg_save_area.as_ref().unwrap();

            // Store parameter, that are passed in registers, in register save area
            let asm_reg_save =
                Self::assemble_lir_local_symbol(&mut state, compiler_state, &lir_va_reg_save_area);
            let asm_registers = &[
                AsmOperand::Register(AsmRegister::RDI),
                AsmOperand::Register(AsmRegister::RSI),
                AsmOperand::Register(AsmRegister::RDX),
                AsmOperand::Register(AsmRegister::RCX),
                AsmOperand::Register(AsmRegister::R8),
                AsmOperand::Register(AsmRegister::R9),
            ];

            for (i, asm_src) in asm_registers.into_iter().enumerate() {
                let asm_dst = match asm_reg_save {
                    AsmMemory {
                        base: Some(base),
                        symbol: None,
                        index: None,
                        scale: _,
                        displacement: Some(displacement),
                        ..
                    } => {
                        let displacement = match displacement {
                            AsmImmediate::Immediate8(immediate) => {
                                AsmImmediate::Immediate8(immediate + 8 * i as i8)
                            }
                            AsmImmediate::Immediate16(immediate) => {
                                AsmImmediate::Immediate16(immediate + 8 * i as i16)
                            }
                            AsmImmediate::Immediate32(immediate) => {
                                AsmImmediate::Immediate32(immediate + 8 * i as i32)
                            }
                            AsmImmediate::Immediate64(immediate) => {
                                AsmImmediate::Immediate64(immediate + 8 * i as i64)
                            }
                        };
                        AsmOperand::Memory(AsmMemory::base_displacement(
                            asm_src.size(),
                            base,
                            displacement,
                        ))
                    }
                    _ => panic!(),
                };

                let asm_mov = AsmInstruction::Mov(AsmMov::new(asm_src.clone(), asm_dst));
                asm_basic_block.append_instruction(asm_mov);
            }
        }
        asm_function.append_basic_block(asm_basic_block);

        //
        // Update instructions
        //
        for lir_basic_block in lir_function.regular_basic_blocks_mut() {
            let mut asm_basic_block = AsmBasicBlock::new();

            // Insert assembly label
            let asm_label = *state.labels.get(lir_basic_block.label()).unwrap();
            asm_basic_block.append_instruction(AsmInstruction::Label(asm_label));

            // Update mapping
            let lir_label = *lir_basic_block.label();
            let prev = label_mappings.lir_to_asm.insert(lir_label, asm_label);
            assert!(prev.is_none());
            let prev = label_mappings.asm_to_lir.insert(asm_label, lir_label);
            assert!(prev.is_none());

            // Generate assembly sequence for each instruction
            for lir_instruction in lir_basic_block.instructions_mut() {
                log::trace!("Processing: {}", lir_instruction);
                match lir_instruction {
                    crate::lowered::instruction::Instruction::Add(lir_add) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_add.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_add.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_add.get_dst(),
                        );

                        if left_src != dst {
                            let mut asm_mov =
                                AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);
                        }

                        let mut asm_add = AsmInstruction::Add(AsmAdd::new(right_src, dst));
                        asm_add.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_add);
                    }
                    crate::lowered::instruction::Instruction::And(lir_and) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_and.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_and.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_and.get_dst(),
                        );

                        if left_src != dst {
                            let mut asm_mov =
                                AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);
                        }

                        let mut asm_and = AsmInstruction::And(AsmAnd::new(right_src, dst));
                        asm_and.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_and);
                    }
                    crate::lowered::instruction::Instruction::Call(lir_call) => {
                        if let LirOperand::Symbol(symbol) = lir_call.get_target() {
                            if symbol.ty() == SymbolType::Function {
                                let identifier = symbol.identifier();
                                if identifier == "llvm.va_start" {
                                    let lir_va_reg_save_area =
                                        lir_va_reg_save_area.as_ref().unwrap();

                                    // XXX: Inline second part of llvm.va_start
                                    let (
                                        asm_dst_gp_offset,
                                        asm_dst_fp_offset,
                                        asm_dst_overflow_arg_area,
                                        asm_dst_reg_save_area,
                                    ) = match lir_call.get_parameters().next().unwrap() {
                                        LirOperand::PhysicalRegister(lir_base) => {
                                            let asm_base =
                                                Self::assemble_static_lir_phys_reg(lir_base);
                                            let asm_dst_gp_offset =
                                                AsmOperand::Memory(AsmMemory::base_displacement(
                                                    4,
                                                    asm_base,
                                                    AsmImmediate::Immediate8(0),
                                                ));
                                            let asm_dst_fp_offset =
                                                AsmOperand::Memory(AsmMemory::base_displacement(
                                                    4,
                                                    asm_base,
                                                    AsmImmediate::Immediate8(4),
                                                ));
                                            let asm_dst_overflow_arg_area =
                                                AsmOperand::Memory(AsmMemory::base_displacement(
                                                    8,
                                                    asm_base,
                                                    AsmImmediate::Immediate8(8),
                                                ));
                                            let asm_dst_reg_save_area =
                                                AsmOperand::Memory(AsmMemory::base_displacement(
                                                    8,
                                                    asm_base,
                                                    AsmImmediate::Immediate8(16),
                                                ));
                                            (
                                                asm_dst_gp_offset,
                                                asm_dst_fp_offset,
                                                asm_dst_overflow_arg_area,
                                                asm_dst_reg_save_area,
                                            )
                                        }
                                        _ => panic!(),
                                    };

                                    let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Immediate(AsmImmediate::Immediate32(8)),
                                        asm_dst_gp_offset,
                                    ));
                                    asm_basic_block.append_instruction(asm_mov);

                                    let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Immediate(AsmImmediate::Immediate32(0)),
                                        asm_dst_fp_offset,
                                    ));
                                    asm_basic_block.append_instruction(asm_mov);

                                    let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Register(AsmRegister::RBP),
                                        asm_dst_overflow_arg_area.clone(),
                                    ));
                                    asm_basic_block.append_instruction(asm_mov);

                                    let asm_sub = AsmInstruction::Add(AsmAdd::new(
                                        AsmOperand::Immediate(AsmImmediate::Immediate32(16)),
                                        asm_dst_overflow_arg_area,
                                    ));
                                    asm_basic_block.append_instruction(asm_sub);

                                    let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Register(AsmRegister::RBP),
                                        asm_dst_reg_save_area.clone(),
                                    ));
                                    asm_basic_block.append_instruction(asm_mov);

                                    let asm_sub = AsmInstruction::Sub(AsmSub::new(
                                        AsmOperand::Immediate(AsmImmediate::Immediate32(
                                            *state.stack_frame.get(&lir_va_reg_save_area).unwrap()
                                                as i32,
                                        )),
                                        asm_dst_reg_save_area,
                                    ));
                                    asm_basic_block.append_instruction(asm_sub);
                                    continue;
                                } else if identifier == "llvm.va_end" {
                                    // Nothing to do here!
                                    continue;
                                }
                            }
                        }

                        match lir_call.get_target() {
                            LirOperand::InlineAssembly(assembly) => {
                                let mut operands = lir_call
                                    .get_dst()
                                    .into_iter()
                                    .chain(lir_call.get_parameters().into_iter());
                                match assembly.as_str() {
                                    "movq %gs:0x00, $0" => {
                                        let asm_src = AsmOperand::Memory(AsmMemory {
                                            size: arch::WORD_SIZE,
                                            segment: Some(AsmSegment::GS),
                                            base: None,
                                            symbol: None,
                                            tmp_symbol: None,
                                            index: None,
                                            scale: None,
                                            displacement: Some(AsmImmediate::Immediate8(0)),
                                        });

                                        let asm_dst = Self::assemble_lir_operand(
                                            &mut state,
                                            compiler_state,
                                            operands.next().unwrap(),
                                        );

                                        let asm_mov =
                                            AsmInstruction::Mov(AsmMov::new(asm_src, asm_dst));

                                        asm_basic_block.append_instruction(asm_mov);
                                    }
                                    "movq %gs:${1:a}, $0" => {
                                        let asm_dst = Self::assemble_lir_operand(
                                            &mut state,
                                            compiler_state,
                                            operands.next().unwrap(),
                                        );

                                        let asm_base = match Self::assemble_lir_operand(
                                            &mut state,
                                            compiler_state,
                                            operands.next().unwrap(),
                                        ) {
                                            AsmOperand::Register(asm_base) => asm_base,
                                            _ => todo!(),
                                        };

                                        let asm_src = AsmOperand::Memory(AsmMemory {
                                            size: arch::WORD_SIZE,
                                            segment: Some(AsmSegment::GS),
                                            base: Some(asm_base),
                                            symbol: None,
                                            tmp_symbol: None,
                                            index: None,
                                            scale: None,
                                            displacement: None,
                                        });

                                        let asm_mov =
                                            AsmInstruction::Mov(AsmMov::new(asm_src, asm_dst));

                                        asm_basic_block.append_instruction(asm_mov);
                                    }
                                    _ => todo!("Unsupported inline assembly string: {}", assembly),
                                };
                            }
                            target => {
                                let target =
                                    Self::assemble_lir_operand(&mut state, compiler_state, &target);

                                let mut asm_call = AsmInstruction::Call(AsmCall::new(target));
                                asm_call.set_debug_loc(lir_call.get_debug_loc().cloned());

                                asm_basic_block.append_instruction(asm_call);
                            }
                        };
                    }
                    crate::lowered::instruction::Instruction::Cmp(lir_cmp) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmp.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmp.get_right_src(),
                        );
                        let condition =
                            Self::assemble_static_lir_predicate(*lir_cmp.get_predicate());

                        let mut asm_cmp = AsmInstruction::Cmp(AsmCmp::new(left_src, right_src));
                        asm_cmp.set_debug_loc(lir_cmp.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_cmp);

                        if let Some(dst) = lir_cmp.get_dst() {
                            let mut dst =
                                Self::assemble_lir_operand(&mut state, compiler_state, dst);
                            if let AsmOperand::Register(dst) = &mut dst {
                                *dst = dst.resize(1);
                            };
                            let asm_setcc = AsmInstruction::SetCC(AsmSetCC::new(condition, dst));
                            asm_basic_block.append_instruction(asm_setcc);
                        }
                    }
                    crate::lowered::instruction::Instruction::Jmp(lir_jmp) => {
                        let target = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            &lir_jmp.get_target(),
                        );
                        match lir_jmp.get_predicate() {
                            Some(LirPredicate::True) => {
                                let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                let condition = Self::assemble_lir_operand(
                                    &mut state,
                                    compiler_state,
                                    lir_jmp.get_condition().as_ref().unwrap(),
                                );
                                let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                asm_basic_block.append_instruction(asm_cmp);

                                let mut asm_jmp =
                                    AsmInstruction::Jmp(AsmJmp::new(target, Some(AsmCondition::E)));
                                asm_jmp.set_debug_loc(lir_jmp.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_jmp);
                            }
                            Some(LirPredicate::False) => {
                                let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                let condition = Self::assemble_lir_operand(
                                    &mut state,
                                    compiler_state,
                                    lir_jmp.get_condition().as_ref().unwrap(),
                                );
                                let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                asm_basic_block.append_instruction(asm_cmp);

                                let mut asm_jmp = AsmInstruction::Jmp(AsmJmp::new(
                                    target,
                                    Some(AsmCondition::NE),
                                ));
                                asm_jmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_jmp);
                            }
                            Some(lir_predicate) => {
                                let condition = Self::assemble_static_lir_predicate(*lir_predicate);
                                let mut asm_jmp =
                                    AsmInstruction::Jmp(AsmJmp::new(target, Some(condition)));
                                asm_jmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_jmp);
                            }
                            None => {
                                let mut asm_jmp = AsmInstruction::Jmp(AsmJmp::new(target, None));
                                asm_jmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_jmp);
                            }
                        }
                    }
                    crate::lowered::instruction::Instruction::Lea(lir_lea) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_lea.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_lea.get_dst(),
                        );
                        let index = lir_lea.get_index().map(|index| {
                            Self::assemble_lir_operand(&mut state, compiler_state, &index)
                        });
                        let scale = lir_lea
                            .get_scale()
                            .map(|scale| Self::assemble_static_lir_immediate(&scale));
                        let displacement = lir_lea
                            .get_displacement()
                            .map(|displacement| Self::assemble_static_lir_immediate(&displacement));

                        let (displacement, overflow_displacement) = match displacement {
                            Some(displacement) => {
                                let value: i64 = displacement.try_into().unwrap();
                                let (min, max) =
                                    match arch::SUPPORTED_DISPLACEMENT_SIZE_INSTRUCTIONS {
                                        1 => (i8::MIN as i64, i8::MAX as i64),
                                        2 => (i16::MIN as i64, i16::MAX as i64),
                                        3 => (i32::MIN as i64, i32::MAX as i64),
                                        4 => (i64::MIN as i64, i64::MAX as i64),
                                        _ => panic!(),
                                    };

                                if value < min {
                                    (
                                        Some(AsmImmediate::Immediate64(min)),
                                        Some(AsmImmediate::Immediate64(value - min)),
                                    )
                                } else if value > max {
                                    (
                                        Some(AsmImmediate::Immediate64(max)),
                                        Some(AsmImmediate::Immediate64(value - max)),
                                    )
                                } else {
                                    (Some(displacement), None)
                                }
                            }
                            None => (None, None),
                        };

                        let mut asm_lea = match (&src, &index, scale, displacement) {
                            (AsmOperand::Memory(src), None, None, None) => AsmInstruction::Lea(AsmLea::new(AsmOperand::Memory(src.clone()), dst.clone())),
                            (AsmOperand::Memory(AsmMemory { size, segment: None, base: Some(mem_base), index: None, scale: _, displacement: mem_displacement, symbol: None, tmp_symbol: None }), Some(AsmOperand::Immediate(lea_index)), Some(lea_scale), lea_displacement) => {
                                let mem_displacement: i64 = match mem_displacement {
                                    Some(mem_displacement) => (*mem_displacement).try_into().unwrap(),
                                    None => 0,
                                };
                                let lea_index: i64 = (*lea_index).try_into().unwrap();
                                let lea_scale: i64 = lea_scale.try_into().unwrap();
                                let lea_displacement: i64 = match lea_displacement {
                                    Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                    None => 0,
                                };
                                let displacement = mem_displacement + lea_displacement + lea_index * lea_scale;
                                let displacement = AsmImmediate::smallest_imm(displacement);
                                let src = AsmOperand::Memory(AsmMemory::base_displacement(*size, *mem_base, displacement));
                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            (AsmOperand::Memory(AsmMemory { size, segment: None, base: Some(mem_base), index: None, scale: _, displacement: mem_displacement, symbol: None, tmp_symbol: None}), None, _, lea_displacement) => {
                                let mem_displacement: i64 = match mem_displacement {
                                    Some(mem_displacement) => (*mem_displacement).try_into().unwrap(),
                                    None => 0,
                                };
                                let lea_displacement: i64 = match lea_displacement {
                                    Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                    None => 0,
                                };
                                let displacement = mem_displacement + lea_displacement;
                                let displacement = AsmImmediate::smallest_imm(displacement);
                                let src = AsmOperand::Memory(AsmMemory::base_displacement(*size, *mem_base, displacement));

                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            (AsmOperand::Register(reg), None, _, lea_displacement) => {
                                let lea_displacement: i64 = match lea_displacement {
                                    Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                    None => 0,
                                };
                                let displacement = lea_displacement;
                                let displacement = AsmImmediate::smallest_imm(displacement);
                                let src = AsmOperand::Memory(AsmMemory::base_displacement(8, *reg, displacement));
                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            (AsmOperand::Memory(AsmMemory { size, segment: None, base: Some(mem_base), index: None, scale: _, displacement: mem_displacement, symbol: None, tmp_symbol: None}), Some(AsmOperand::Register(lea_index)), Some(lea_scale), lea_displacement) => {
                                let mem_displacement: i64 = match mem_displacement {
                                    Some(mem_displacement) => (*mem_displacement).try_into().unwrap(),
                                    None => 0,
                                };
                                let lea_scale: i64 = lea_scale.try_into().unwrap();
                                let lea_scale = AsmScale::try_from(lea_scale).expect("Unable to convert");
                                let lea_displacement: i64 = match lea_displacement {
                                    Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                    None => 0,
                                };
                                let displacement = mem_displacement + lea_displacement;
                                let displacement = AsmImmediate::smallest_imm(displacement);
                                let src = AsmOperand::Memory(AsmMemory::base_index_scale_displacement(*size, *mem_base, *lea_index, lea_scale, displacement));
                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            (AsmOperand::Register(reg), Some(AsmOperand::Register(lea_index)), Some(lea_scale), lea_displacement) => {
                                let lea_scale: i64 = lea_scale.try_into().unwrap();
                                let lea_scale = AsmScale::try_from(lea_scale).expect("Unable to convert");
                                let lea_displacement: i64 = match lea_displacement {
                                    Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                    None => 0,
                                };
                                let lea_index = match lea_index.size() == 8 {
                                    true => *lea_index,
                                    false => {
                                        let new_reg = lea_index.resize(arch::WORD_SIZE);
                                        let asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(AsmOperand::Register(*lea_index), AsmOperand::Register(new_reg)));
                                        asm_basic_block.append_instruction(asm_movsx);
                                        new_reg
                                    }
                                };
                                let displacement = lea_displacement;
                                let displacement = AsmImmediate::smallest_imm(displacement);
                                let src = AsmOperand::Memory(AsmMemory::base_index_scale_displacement(8, *reg, lea_index, lea_scale, displacement));
                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            (AsmOperand::Register(reg), Some(AsmOperand::Immediate(lea_index)), Some(lea_scale), lea_displacement) => {
                                let lea_index: i64 = lea_index.clone().try_into().unwrap();
                                let lea_scale: i64 = lea_scale.try_into().unwrap();
                                let lea_displacement: i64 = match lea_displacement {
                                    Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                    None => 0,
                                };
                                let displacement = lea_displacement + lea_index * lea_scale;
                                let displacement = AsmImmediate::smallest_imm(displacement);
                                let src = AsmOperand::Memory(AsmMemory::base_displacement(8, *reg, displacement));
                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            (AsmOperand::Symbol(symbol) , None, None, None) => {
                                let symbol = compiler.symbols.get_by_id(symbol.id());
                                let src = AsmOperand::Memory(AsmMemory::symbol(symbol.size(), symbol.clone()));
                                AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                            }
                            _ => todo!("Did not expect following as valid combination for LEA instruction: src: {:?}, dst: {:?}, index: {:?}, scale: {:?}, displacement: {:?}", src, dst, index, scale, displacement),
                        };
                        asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_lea);

                        if let Some(displacement) = overflow_displacement {
                            let asm_add = AsmInstruction::Add(AsmAdd::new(
                                AsmOperand::Immediate(displacement),
                                dst,
                            ));
                            asm_basic_block.append_instruction(asm_add);
                        }
                    }
                    crate::lowered::instruction::Instruction::Mov(lir_mov) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mov.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mov.get_dst(),
                        );

                        if src == dst {
                            continue;
                        }

                        match (src, dst) {
                            (AsmOperand::Immediate(src), AsmOperand::Register(dst)) => {
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Immediate(src),
                                    AsmOperand::Register(dst),
                                ));
                                asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            (AsmOperand::Immediate(src), AsmOperand::Memory(mut dst)) => {
                                dst.resize(src.size());
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Immediate(src),
                                    AsmOperand::Memory(dst),
                                ));
                                asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            (AsmOperand::Register(src), AsmOperand::Register(dst)) => {
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Register(src),
                                    AsmOperand::Register(dst),
                                ));
                                asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            (AsmOperand::Register(src), AsmOperand::Memory(mut dst)) => {
                                dst.resize(src.size());
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Register(src),
                                    AsmOperand::Memory(dst),
                                ));
                                asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            (AsmOperand::Memory(mut src), AsmOperand::Register(dst)) => {
                                src.resize(dst.size());
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Memory(src),
                                    AsmOperand::Register(dst),
                                ));
                                asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            // XXX: Handle following code
                            //   %1 = alloca i64, align 8
                            //   %2 = alloca ptr, align 8
                            //   Store ptr %1, ptr %s, align 8
                            (
                                AsmOperand::Memory(AsmMemory {
                                    size: _,
                                    base: Some(base),
                                    segment: None,
                                    symbol: None,
                                    tmp_symbol: None,
                                    index: None,
                                    scale: _,
                                    displacement: Some(displacement),
                                }),
                                AsmOperand::Memory(dst),
                            ) => {
                                log::warn!("Assume storing address of local variable to other local variable!");
                                let mut tmp = dst.clone();
                                tmp.resize(base.size());
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Register(base),
                                    AsmOperand::Memory(tmp),
                                ));
                                asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);

                                let asm_add = AsmInstruction::Add(AsmAdd::new(
                                    AsmOperand::Immediate(displacement.resize(arch::WORD_SIZE)),
                                    AsmOperand::Memory(dst),
                                ));
                                asm_basic_block.append_instruction(asm_add);
                            }
                            (AsmOperand::Symbol(src), AsmOperand::Register(dst)) => {
                                let mut asm_lea = AsmInstruction::Lea(AsmLea::new(
                                    AsmOperand::Symbol(src),
                                    AsmOperand::Register(dst),
                                ));
                                asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_lea);
                            }
                            (AsmOperand::Symbol(src), AsmOperand::Memory(dst)) => {
                                let mut asm_lea = AsmInstruction::Lea(AsmLea::new(
                                    AsmOperand::Symbol(src),
                                    AsmOperand::Memory(dst),
                                ));
                                asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_lea);
                            }
                            (src, dst) => panic!(
                                "Unexpected source/destination combination for MOV: {}/{}",
                                src, dst
                            ),
                        }
                    }
                    crate::lowered::instruction::Instruction::MovSx(lir_movsx) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_movsx.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_movsx.get_dst(),
                        );

                        let mut asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(src, dst));
                        asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_movsx);
                    }
                    crate::lowered::instruction::Instruction::MovZx(lir_movzx) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_movzx.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_movzx.get_dst(),
                        );

                        let mut asm_movsx = AsmInstruction::MovZX(AsmMovZX::new(src, dst));
                        asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_movsx);
                    }
                    crate::lowered::instruction::Instruction::Mul(lir_mul) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mul.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mul.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mul.get_dst(),
                        );

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        let mut asm_imul = AsmInstruction::IMul(AsmIMul::new(right_src, dst));
                        asm_imul.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_imul);
                    }
                    crate::lowered::instruction::Instruction::CMov(lir_cmov) => {
                        let src = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmov.get_src(),
                        ) {
                            AsmOperand::Register(asm_reg) if asm_reg.size() == 1 => {
                                AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                            }
                            operand => operand,
                        };
                        let dst = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmov.get_dst(),
                        ) {
                            AsmOperand::Register(asm_reg) if asm_reg.size() == 1 => {
                                AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                            }
                            operand => operand,
                        };

                        if src == dst {
                            continue;
                        }

                        let condition = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            &lir_cmov.get_condition(),
                        );
                        let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                        let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                        asm_basic_block.append_instruction(asm_cmp);

                        let condition = match lir_cmov.get_predicate() {
                            LirPredicate::True => AsmCondition::E,
                            LirPredicate::False => AsmCondition::NE,
                            _ => panic!(
                                "Did not expectd {:?} as condition of (LIR) CMOV instruction",
                                lir_cmov.get_predicate()
                            ),
                        };
                        let mut asm_mov = AsmInstruction::CMov(AsmCMov::new(src, dst, condition));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);
                    }
                    crate::lowered::instruction::Instruction::Push(lir_push) => {
                        let lir_src = lir_push.get_src();
                        let asm_src =
                            match Self::assemble_lir_operand(&mut state, compiler_state, lir_src) {
                                AsmOperand::Register(asm_reg) => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                AsmOperand::Immediate(asm_immediate) => {
                                    AsmOperand::Immediate(asm_immediate.resize(arch::WORD_SIZE))
                                }
                                operand => panic!("{}", operand),
                            };

                        let mut asm_push = AsmInstruction::Push(AsmPush::new(asm_src));
                        asm_push.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_push);
                    }
                    crate::lowered::instruction::Instruction::Pop(lir_pop) => {
                        let lir_dst = lir_pop.get_dst();
                        let asm_dst =
                            match Self::assemble_lir_operand(&mut state, compiler_state, lir_dst) {
                                AsmOperand::Register(asm_reg) => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                _ => panic!(),
                            };
                        let mut asm_pop = AsmInstruction::Pop(AsmPop::new(asm_dst));
                        asm_pop.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_pop);
                    }
                    crate::lowered::instruction::Instruction::Unreachable(lir_unreachable) => {
                        // Generate trapping instruction
                        let mut asm_int3 = AsmInstruction::Int3(AsmInt3::new());
                        asm_int3.set_debug_loc(lir_unreachable.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_int3);
                    }
                    crate::lowered::instruction::Instruction::Ret(_) => {
                        // mov %rbp, %rsp
                        let asm_mov = AsmInstruction::Mov(AsmMov::new(
                            AsmOperand::Register(AsmRegister::RBP),
                            AsmOperand::Register(AsmRegister::RSP),
                        ));
                        asm_basic_block.append_instruction(asm_mov);

                        // pop %rbp
                        let asm_pop = AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(
                            AsmRegister::RBP,
                        )));
                        asm_basic_block.append_instruction(asm_pop);

                        // ret
                        let mut asm_ret = AsmInstruction::Ret(AsmRet::new());
                        asm_ret.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_ret);
                    }
                    crate::lowered::instruction::Instruction::Sub(lir_sub) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_sub.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_sub.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_sub.get_dst(),
                        );

                        if left_src != dst {
                            let mut asm_mov =
                                AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);
                        }

                        let mut asm_sub = AsmInstruction::Sub(AsmSub::new(right_src, dst));
                        asm_sub.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_sub);
                    }
                    crate::lowered::instruction::Instruction::Shift(lir_shift) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_shift.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_shift.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_shift.get_dst(),
                        );
                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                        asm_mov.set_debug_loc(lir_shift.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // Check register constrains
                        let right_src = match right_src {
                            AsmOperand::Immediate(_) => right_src,
                            AsmOperand::Register(register)
                                if AsmRegister::in_group(register, AsmRegister::RCX) =>
                            {
                                AsmOperand::Register(AsmRegister::CL)
                            }
                            _ => {
                                panic!("Register source operand of SAL/SAR/SHL/SHR must be CL");
                            }
                        };

                        let mut asm_instruction =
                            match (lir_shift.get_mode(), lir_shift.get_direction()) {
                                (LirShiftMode::Arithmtic, LirShiftDirection::Left) => {
                                    AsmInstruction::SAL(AsmSAL::new(right_src, dst))
                                }
                                (LirShiftMode::Arithmtic, LirShiftDirection::Right) => {
                                    AsmInstruction::SAR(AsmSAR::new(right_src, dst))
                                }
                                (LirShiftMode::Logical, LirShiftDirection::Left) => {
                                    AsmInstruction::SHL(AsmSHL::new(right_src, dst))
                                }
                                (LirShiftMode::Logical, LirShiftDirection::Right) => {
                                    AsmInstruction::SHR(AsmSHR::new(right_src, dst))
                                }
                            };
                        asm_instruction.set_debug_loc(lir_shift.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_instruction);
                    }
                    crate::lowered::instruction::Instruction::Or(lir_or) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_or.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_or.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_or.get_dst(),
                        );

                        if left_src != dst {
                            let mut asm_mov =
                                AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);
                        }

                        let mut asm_or = AsmInstruction::Or(AsmOr::new(right_src, dst));
                        asm_or.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_or);
                    }
                    crate::lowered::instruction::Instruction::Xor(lir_xor) => {
                        let left_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_xor.get_left_src(),
                        );
                        let right_src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_xor.get_right_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_xor.get_dst(),
                        );

                        if left_src != dst {
                            let mut asm_mov =
                                AsmInstruction::Mov(AsmMov::new(left_src, dst.clone()));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);
                        }

                        let mut asm_xor = AsmInstruction::Xor(AsmXor::new(right_src, dst));
                        asm_xor.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_xor);
                    }
                    crate::lowered::instruction::Instruction::UDiv(lir_udiv) => {
                        let push = AsmInstruction::Push(AsmPush::new(AsmOperand::Register(
                            AsmRegister::RAX,
                        )));
                        asm_basic_block.append_instruction(push);

                        let dividend = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_udiv.get_dividend(),
                        );
                        let rdx =
                            AsmOperand::Register(AsmRegister::RDX.resize(dividend.size() as _));
                        let xor = AsmInstruction::Xor(AsmXor::new(rdx.clone(), rdx.clone()));
                        asm_basic_block.append_instruction(xor);

                        let udiv = AsmInstruction::Div(AsmDiv::new(dividend));
                        asm_basic_block.append_instruction(udiv);

                        if lir_udiv.get_quotient().is_some() {
                            let rax =
                                AsmOperand::Register(AsmRegister::RAX.resize(rdx.size() as _));
                            let mov = AsmInstruction::Mov(AsmMov::new(rax.clone(), rdx.clone()));
                            asm_basic_block.append_instruction(mov);
                        }

                        let pop = AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(
                            AsmRegister::RAX,
                        )));
                        asm_basic_block.append_instruction(pop);
                    }
                    crate::lowered::instruction::Instruction::SDiv(lir_sdiv) => {
                        let push = AsmInstruction::Push(AsmPush::new(AsmOperand::Register(
                            AsmRegister::RAX,
                        )));
                        asm_basic_block.append_instruction(push);

                        let dividend = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_sdiv.get_dividend(),
                        );
                        let size = dividend.size();

                        match size {
                            2 => asm_basic_block
                                .append_instruction(AsmInstruction::CWD(AsmCWD::new())),
                            4 => asm_basic_block
                                .append_instruction(AsmInstruction::CDQ(AsmCDQ::new())),
                            8 => asm_basic_block
                                .append_instruction(AsmInstruction::CQO(AsmCQO::new())),
                            _ => todo!(),
                        };

                        let sdiv = AsmInstruction::IDiv(AsmIDiv::new(dividend));
                        asm_basic_block.append_instruction(sdiv);

                        if lir_sdiv.get_quotient().is_some() {
                            let rdx = AsmOperand::Register(AsmRegister::RDX.resize(size as _));
                            let rax = AsmOperand::Register(AsmRegister::RAX.resize(size as _));
                            let mov = AsmInstruction::Mov(AsmMov::new(rax.clone(), rdx.clone()));
                            asm_basic_block.append_instruction(mov);
                        }

                        let pop = AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(
                            AsmRegister::RAX,
                        )));
                        asm_basic_block.append_instruction(pop);
                    }
                    crate::lowered::instruction::Instruction::AtomicExchange(lir_exchange) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange.get_src(),
                        );

                        let next = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange.get_target(),
                        );

                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange.get_dst(),
                        );

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(next, dst.clone()));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        let mut asm_xchg = AsmInstruction::XChg(AsmXChg::new_with_prefix(
                            src,
                            dst,
                            AsmPrefix::Lock,
                        ));
                        asm_xchg.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_xchg);
                    }
                    crate::lowered::instruction::Instruction::AtomicExchangeAdd(
                        lir_exchange_add,
                    ) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_add.get_src(),
                        );

                        let next = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_add.get_target(),
                        );

                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_add.get_dst(),
                        );

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(next, dst.clone()));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        let mut asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                            src,
                            dst,
                            AsmPrefix::Lock,
                        ));
                        asm_xadd.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_xadd);
                    }
                    crate::lowered::instruction::Instruction::AtomicExchangeSub(
                        lir_exchange_sub,
                    ) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_sub.get_src(),
                        );

                        let next = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_sub.get_target(),
                        );

                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_sub.get_dst(),
                        );

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(next, dst.clone()));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        let asm_neg = AsmInstruction::Neg(AsmNeg::new(dst.clone()));
                        asm_basic_block.append_instruction(asm_neg);

                        let mut asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                            src.clone(),
                            dst.clone(),
                            AsmPrefix::Lock,
                        ));
                        asm_xadd.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_xadd);
                    }
                    crate::lowered::instruction::Instruction::AtomicLoad(lir_load) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_load.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_load.get_dst(),
                        );

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // XXX: No fence instruction is required here! x86_64 only allows
                        // Store-Load reodering, which are already addressed by
                        // `store`/`mfence` combination.
                    }
                    crate::lowered::instruction::Instruction::AtomicStore(lir_store) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_store.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_store.get_dst(),
                        );

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                        asm_mov.set_debug_loc(lir_store.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        if *lir_store.get_ordering() == LirOrdering::SeqentialConsistency {
                            // XXX: For more details, see:
                            // https://makemeengr.com/why-does-a-stdatomic-store-with-sequential-consistency-use-xchg/
                            let asm_mfence = AsmInstruction::MFence(AsmMFence::new());
                            asm_basic_block.append_instruction(asm_mfence);
                        }
                    }
                    crate::lowered::instruction::Instruction::AtomicCompareExchange(
                        lir_cmpxchg,
                    ) => {
                        // CMPXCHG r/m64, r64

                        // Mapping:
                        // r/m64: %src (<pointer>)
                        // rax: %expected (<cmp>)
                        // r64: %desired (<new>)

                        // x86_64:
                        // if r/m64 == rax {
                        // 	r/m64 = r64;
                        // 	EFLAGS.ZF = 1;
                        // } else {
                        // 	rax = r/m64
                        // 	EFLAGS.ZF = 0;
                        // }

                        // LLVM:
                        // tmp = *pointer;
                        // if tmp == cmp {
                        // 	*pointer = new;
                        // 	return {cmp, true};
                        // } else {
                        // 	return {tmp, false };
                        // }

                        // Generated sequence:
                        // xor %success, %success
                        // mov %expected, %dst
                        // cmpxchg (%src), %desired
                        // seteq %success
                        // with %dst = %rax

                        let dst = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmpxchg.get_dst(),
                        ) {
                            dst @ AsmOperand::Register(_) => dst,
                            src => panic!(
                                "Unexpected destination operand ({}) for {}",
                                src, lir_cmpxchg
                            ),
                        };

                        let src = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmpxchg.get_src(),
                        ) {
                            AsmOperand::Register(register) => {
                                AsmOperand::Memory(AsmMemory::base(dst.size(), register))
                            }
                            src => {
                                panic!("Unexpected source operand ({}) for {}", src, lir_cmpxchg)
                            }
                        };

                        let success = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmpxchg.get_success(),
                        ) {
                            success @ AsmOperand::Register(_) => success,
                            src => {
                                panic!("Unexpected success operand ({}) for {}", src, lir_cmpxchg)
                            }
                        };

                        let expected = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmpxchg.get_expected(),
                        ) {
                            expected @ AsmOperand::Register(_) => expected,
                            src => {
                                panic!("Unexpected expected operand ({}) for {}", src, lir_cmpxchg)
                            }
                        };

                        let desired = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_cmpxchg.get_desired(),
                        ) {
                            desired @ AsmOperand::Register(_) => desired,
                            src => {
                                panic!("Unexpected desired operand ({}) for {}", src, lir_cmpxchg)
                            }
                        };

                        // xor %success, %success
                        let mut asm_xor =
                            AsmInstruction::Xor(AsmXor::new(success.clone(), success.clone()));
                        asm_xor.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_xor);

                        // mov %expected, %dst
                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(expected, dst));
                        asm_mov.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // cmpxchg (%src), %desired
                        let mut asm_cmpxchg = AsmInstruction::CmpXChg(AsmCmpXchg::new_with_prefix(
                            src,
                            desired,
                            AsmPrefix::Lock,
                        ));
                        asm_cmpxchg.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_cmpxchg);

                        // seteq $1, %success
                        let mut asm_seteq =
                            AsmInstruction::SetCC(AsmSetCC::new(AsmCondition::Z, success));
                        asm_seteq.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_seteq);
                    }
                    crate::lowered::instruction::Instruction::AtomicFence(lir_fence) => {
                        // See https://marabos.nl/atomics/hardware.html
                        match lir_fence.get_ordering() {
                            LirOrdering::SeqentialConsistency => {
                                let mut asm_instruction = AsmInstruction::MFence(AsmMFence::new());
                                asm_instruction.set_debug_loc(lir_fence.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            _ => { /* Nothing to do here! */ }
                        }
                    }
                    crate::lowered::instruction::Instruction::AtomicExchangeAnd(
                        lir_exchange_and,
                    ) => {
                        let mut tmp: [Option<AsmRegister>; 4] = [
                            Some(AsmRegister::R8),
                            Some(AsmRegister::R9),
                            Some(AsmRegister::R10),
                            Some(AsmRegister::R11),
                        ];

                        let src = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_and.get_src(),
                        ) {
                            AsmOperand::Memory(AsmMemory {
                                size,
                                segment: None,
                                base: Some(base),
                                symbol: None,
                                tmp_symbol: None,
                                index: None,
                                scale: None,
                                displacement: None,
                            }) => {
                                if let Some(idx) = tmp.iter().position(|reg| matches!(reg, Some(reg) if AsmRegister::in_group(*reg, base))) {
                                    tmp[idx] = None;
                                }

                                AsmOperand::Memory(AsmMemory::base(size, base))
                            }
                            _ => todo!(),
                        };

                        let target = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_and.get_target(),
                        ) {
                            AsmOperand::Register(target) => {
                                if let Some(idx) = tmp.iter().position(|reg| matches!(reg, Some(reg) if AsmRegister::in_group(*reg, target))) {
                                    tmp[idx] = None;
                                }

                                AsmOperand::Register(target)
                            }
                            _ => todo!(),
                        };

                        let dst = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_and.get_dst(),
                        ) {
                            AsmOperand::Register(dst) => {
                                if let Some(idx) = tmp.iter().position(|reg| matches!(reg, Some(reg) if AsmRegister::in_group(*reg, dst))) {
                                    tmp[idx] = None;
                                }

                                AsmOperand::Register(dst)
                            }
                            _ => todo!(),
                        };

                        let tmp_word = tmp.iter().find(|reg| reg.is_some()).unwrap().unwrap();
                        let tmp = tmp_word.resize(dst.size());

                        // push tmp
                        let mut asm_push =
                            AsmInstruction::Push(AsmPush::new(AsmOperand::Register(tmp_word)));
                        asm_push.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_push);

                        // mov src, dst
                        let mut asm_mov =
                            AsmInstruction::Mov(AsmMov::new(src.clone(), dst.clone()));
                        asm_mov.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // label
                        asm_function.append_basic_block(asm_basic_block);
                        asm_basic_block = AsmBasicBlock::new();
                        let asm_label = Self::allocate_label();
                        asm_basic_block.append_instruction(AsmInstruction::Label(asm_label));

                        // mov target, tmp
                        let mut asm_mov =
                            AsmInstruction::Mov(AsmMov::new(target, AsmOperand::Register(tmp)));
                        asm_mov.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // and dst, tmp
                        let mut asm_and =
                            AsmInstruction::And(AsmAnd::new(dst, AsmOperand::Register(tmp)));
                        asm_and.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_and);

                        // lock cmpxchg tmp
                        let mut asm_cmpxchg = AsmInstruction::CmpXChg(AsmCmpXchg::new_with_prefix(
                            src,
                            AsmOperand::Register(tmp),
                            AsmPrefix::Lock,
                        ));
                        asm_cmpxchg.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_cmpxchg);

                        // jne label
                        let mut asm_jnz = AsmInstruction::Jmp(AsmJmp::new(
                            AsmOperand::Label(asm_label),
                            Some(AsmCondition::NZ),
                        ));
                        asm_jnz.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_jnz);

                        // label
                        asm_function.append_basic_block(asm_basic_block);
                        asm_basic_block = AsmBasicBlock::new();
                        let asm_label = Self::allocate_label();
                        asm_basic_block.append_instruction(AsmInstruction::Label(asm_label));

                        // pop tmp
                        let mut asm_push =
                            AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(tmp_word)));
                        asm_push.set_debug_loc(lir_exchange_and.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_push);
                    }
                    crate::lowered::instruction::Instruction::AtomicExchangeOr(lir_exchange_or) => {
                        let mut tmp: [Option<AsmRegister>; 4] = [
                            Some(AsmRegister::R8),
                            Some(AsmRegister::R9),
                            Some(AsmRegister::R10),
                            Some(AsmRegister::R11),
                        ];

                        let src = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_or.get_src(),
                        ) {
                            AsmOperand::Memory(AsmMemory {
                                size,
                                segment: None,
                                base: Some(base),
                                symbol: None,
                                tmp_symbol: None,
                                index: None,
                                scale: None,
                                displacement: None,
                            }) => {
                                if let Some(idx) = tmp.iter().position(|reg| matches!(reg, Some(reg) if AsmRegister::in_group(*reg, base))) {
                                    tmp[idx] = None;
                                }

                                AsmOperand::Memory(AsmMemory::base(size, base))
                            }
                            _ => todo!(),
                        };

                        let target = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_or.get_target(),
                        ) {
                            AsmOperand::Register(target) => {
                                if let Some(idx) = tmp.iter().position(|reg| matches!(reg, Some(reg) if AsmRegister::in_group(*reg, target))) {
                                    tmp[idx] = None;
                                }

                                AsmOperand::Register(target)
                            }
                            _ => todo!(),
                        };

                        let dst = match Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_exchange_or.get_dst(),
                        ) {
                            AsmOperand::Register(dst) => {
                                if let Some(idx) = tmp.iter().position(|reg| matches!(reg, Some(reg) if AsmRegister::in_group(*reg, dst))) {
                                    tmp[idx] = None;
                                }

                                AsmOperand::Register(dst)
                            }
                            _ => todo!(),
                        };

                        let tmp_word = tmp.iter().find(|reg| reg.is_some()).unwrap().unwrap();
                        let tmp = tmp_word.resize(dst.size());

                        // push tmp
                        let mut asm_push =
                            AsmInstruction::Push(AsmPush::new(AsmOperand::Register(tmp_word)));
                        asm_push.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_push);

                        // mov src, dst
                        let mut asm_mov =
                            AsmInstruction::Mov(AsmMov::new(src.clone(), dst.clone()));
                        asm_mov.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // label
                        asm_function.append_basic_block(asm_basic_block);
                        asm_basic_block = AsmBasicBlock::new();
                        let asm_label = Self::allocate_label();
                        asm_basic_block.append_instruction(AsmInstruction::Label(asm_label));

                        // mov target, tmp
                        let mut asm_mov =
                            AsmInstruction::Mov(AsmMov::new(target, AsmOperand::Register(tmp)));
                        asm_mov.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);

                        // or dst, tmp
                        let mut asm_and =
                            AsmInstruction::Or(AsmOr::new(dst, AsmOperand::Register(tmp)));
                        asm_and.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_and);

                        // lock cmpxchg tmp
                        let mut asm_cmpxchg = AsmInstruction::CmpXChg(AsmCmpXchg::new_with_prefix(
                            src,
                            AsmOperand::Register(tmp),
                            AsmPrefix::Lock,
                        ));
                        asm_cmpxchg.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_cmpxchg);

                        // jne label
                        let mut asm_jnz = AsmInstruction::Jmp(AsmJmp::new(
                            AsmOperand::Label(asm_label),
                            Some(AsmCondition::NZ),
                        ));
                        asm_jnz.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_jnz);

                        // label
                        asm_function.append_basic_block(asm_basic_block);
                        asm_basic_block = AsmBasicBlock::new();
                        let asm_label = Self::allocate_label();
                        asm_basic_block.append_instruction(AsmInstruction::Label(asm_label));

                        // pop tmp
                        let mut asm_push =
                            AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(tmp_word)));
                        asm_push.set_debug_loc(lir_exchange_or.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_push);
                    }
                    crate::lowered::instruction::Instruction::MovAbs(lir_mov_abs) => {
                        let src = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mov_abs.get_src(),
                        );
                        let dst = Self::assemble_lir_operand(
                            &mut state,
                            compiler_state,
                            lir_mov_abs.get_dst(),
                        );

                        if src == dst {
                            continue;
                        }

                        let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                        asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                        asm_basic_block.append_instruction(asm_mov);
                    }
                }
            }

            asm_function.append_basic_block(asm_basic_block);
        }

        //
        // Clone debug information
        //
        if let Some(debug_info) = lir_function.get_debug_info() {
            asm_function.update_debug_info(debug_info.clone());
        }

        // Mark functions as processed
        compiler_state.set_lowered_function(lir_function);
        compiler_state.set_assembly_function(asm_function);
        compiler_state.set_label_mappings(label_mappings);

        Ok(target)
    }
}
