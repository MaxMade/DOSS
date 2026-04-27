//! x86_64 Assembler

use core::borrow::Borrow;
use core::error::Error;
use core::ffi::c_void;
use core::fmt::Debug;
use core::fmt::Display;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use zydis::ffi::OperandMemory as ZydisMemory;
use zydis::EncoderOperand as ZydisOperand;
use zydis::EncoderRequest as ZydisEncoderRequest;
use zydis::InstructionAttributes;
use zydis::Mnemonic as ZydisMnemonic;
use zydis::Register as ZydisRegister;

use crate::arch::arch;
use crate::assembler::relocation::Relocation;
use crate::assembler::relocation::RelocationType;
use crate::assembler::relocation::RelocationWidth;
use crate::assembler::state::State;
use crate::assembly::add::Add;
use crate::assembly::and::And;
use crate::assembly::bsf::BSF;
use crate::assembly::bsr::BSR;
use crate::assembly::call::Call;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
use crate::assembly::cmpxchg::CmpXChg;
use crate::assembly::condition::Condition;
use crate::assembly::convert::CDQ;
use crate::assembly::convert::CQO;
use crate::assembly::convert::CWD;
use crate::assembly::div::Div;
use crate::assembly::div::IDiv;
use crate::assembly::function::Function;
use crate::assembly::global_variable::GlobalVariable;
use crate::assembly::imul::IMul;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::int::Int3;
use crate::assembly::jmp::Jmp;
use crate::assembly::lea::Lea;
use crate::assembly::lfence::LFence;
use crate::assembly::mfence::MFence;
use crate::assembly::mov::Mov;
use crate::assembly::mov::MovSB;
use crate::assembly::mov::MovSQ;
use crate::assembly::mov::MovSX;
use crate::assembly::mov::MovZX;
use crate::assembly::mov::StoSB;
use crate::assembly::mov::StoSD;
use crate::assembly::mov::StoSQ;
use crate::assembly::mov::StoSW;
use crate::assembly::neg::Neg;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Register;
use crate::assembly::operand::Scale;
use crate::assembly::operand::Segment;
use crate::assembly::operand::SizedOperand;
use crate::assembly::or::Or;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::setcc::SetCC;
use crate::assembly::shift::SAL;
use crate::assembly::shift::SAR;
use crate::assembly::shift::SHL;
use crate::assembly::shift::SHR;
use crate::assembly::sub::Sub;
use crate::assembly::test::Test;
use crate::assembly::xadd::XAdd;
use crate::assembly::xchg::XChg;
use crate::assembly::xor::Xor;
use crate::compiler::compiler::Compiler;
use crate::compiler::elf::ELF64Rela;
use crate::compiler::elf::Section;
use crate::compiler::elf::ELF;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::jit::prefix::Prefix;

/// [`Assembler](crate:assembler] specific [`Error`]s.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AssemblerError {
    /// Out of memory.
    OutOfMemory,

    /// Invalid relocation.
    ///
    /// An invalid relocation may occur due to
    /// - a mismatch between the relocation value and its declared width
    /// - an unknown external symbol
    InvalidRelocation,
}

impl Display for AssemblerError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AssemblerError::OutOfMemory => write!(f, "Out of memory"),
            AssemblerError::InvalidRelocation => write!(f, "Invalid relocation"),
        }
    }
}

impl Error for AssemblerError {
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

/// Generic x86_64 Assembler.
pub struct Assembler {}

impl Assembler {
    fn require_abs_addressing(symbol: &Symbol) -> bool {
        if symbol.identifier().starts_with("__jit") {
            return true;
        }

        if symbol.external() && !symbol.identifier().starts_with("llvm.") {
            return true;
        }

        false
    }

    /// Process a [`GlobalVariable`].
    pub fn global_variable(state: &mut State, global_var: &GlobalVariable) {
        Self::assemble_initializer(state, global_var.initializer());
    }

    /// Process a [`Function`].
    pub fn function(state: &mut State, function: &Function) {
        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                if let Some(prefix) = instruction.get_prefix() {
                    state.buffer_add(&[u8::from(Prefix::from(prefix))]);
                };

                match instruction {
                    Instruction::Label(label) => state.add_label(*label),
                    Instruction::Add(add) => Self::assemble_add(state, function, add),
                    Instruction::And(and) => Self::assemble_and(state, function, and),
                    Instruction::Call(call) => Self::assemble_call(state, function, call),
                    Instruction::Cmp(cmp) => Self::assemble_cmp(state, function, cmp),
                    Instruction::Test(test) => Self::assemble_test(state, function, test),
                    Instruction::CWD(cwd) => Self::assemble_cwd(state, function, cwd),
                    Instruction::CDQ(cdq) => Self::assemble_cdq(state, function, cdq),
                    Instruction::CQO(cqo) => Self::assemble_cqo(state, function, cqo),
                    Instruction::Div(div) => Self::assemble_div(state, function, div),
                    Instruction::IDiv(idiv) => Self::assemble_idiv(state, function, idiv),
                    Instruction::IMul(imul) => Self::assemble_imul(state, function, imul),
                    Instruction::Jmp(jmp) => Self::assemble_jmp(state, function, jmp),
                    Instruction::Int(_) => todo!(),
                    Instruction::Int0(_) => todo!(),
                    Instruction::Int1(_) => todo!(),
                    Instruction::Int3(int3) => Self::assemble_int3(state, function, int3),
                    Instruction::Lea(lea) => Self::assemble_lea(state, function, lea), // TOOO
                    Instruction::MFence(fence) => Self::assemble_mfence(state, function, fence),
                    Instruction::LFence(fence) => Self::assemble_lfence(state, function, fence),
                    Instruction::Mov(mov) => Self::assemble_mov(state, function, mov),
                    Instruction::MovSX(movsx) => Self::assemble_movsx(state, function, movsx),
                    Instruction::MovZX(movzx) => Self::assemble_movzx(state, function, movzx),
                    Instruction::CMov(cmov) => Self::assemble_cmov(state, function, cmov),
                    Instruction::MovSB(movsb) => Self::assemble_movsb(state, function, movsb),
                    Instruction::MovSW(_) => todo!(),
                    Instruction::MovSD(_) => todo!(),
                    Instruction::MovSQ(movsq) => Self::assemble_movsq(state, function, movsq),
                    Instruction::StoSB(stosb) => Self::assemble_stosb(state, function, stosb),
                    Instruction::StoSW(stosw) => Self::assemble_stosw(state, function, stosw),
                    Instruction::StoSD(stosd) => Self::assemble_stosd(state, function, stosd),
                    Instruction::StoSQ(stosq) => Self::assemble_stosq(state, function, stosq),
                    Instruction::Or(or) => Self::assemble_or(state, function, or),
                    Instruction::Xor(xor) => Self::assemble_xor(state, function, xor),
                    Instruction::Neg(neg) => Self::assemble_neg(state, function, neg),
                    Instruction::Pop(pop) => Self::assemble_pop(state, function, pop),
                    Instruction::Push(push) => Self::assemble_push(state, function, push),
                    Instruction::Ret(ret) => Self::assemble_ret(state, function, ret),
                    Instruction::Sub(sub) => Self::assemble_sub(state, function, sub),
                    Instruction::SAL(sal) => Self::assemble_sal(state, function, sal),
                    Instruction::SAR(sar) => Self::assemble_sar(state, function, sar),
                    Instruction::SetCC(setcc) => Self::assemble_setcc(state, function, setcc),
                    Instruction::SHL(shl) => Self::assemble_shl(state, function, shl),
                    Instruction::SHR(shr) => Self::assemble_shr(state, function, shr),
                    Instruction::XChg(xchg) => Self::assemble_xchg(state, function, xchg),
                    Instruction::XAdd(xadd) => Self::assemble_xadd(state, function, xadd),
                    Instruction::CmpXChg(cmpxchg) => {
                        Self::assemble_cmpxchg(state, function, cmpxchg)
                    }
                    Instruction::Nop(_) => { /* Nothing to do here! */ }
                    Instruction::BSF(bsf) => Self::assemble_bsf(state, function, bsf),
                    Instruction::BSR(bsr) => Self::assemble_bsr(state, function, bsr),
                }
            }
        }
    }

    fn assemble_initializer(state: &mut State, operand: &Operand) {
        match operand {
            Operand::Immediate(Immediate::Immediate8(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate16(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate32(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate64(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Memory(Memory {
                size: _,
                base: None,
                segment: None,
                symbol: Some(symbol),
                tmp_symbol: None,
                index: None,
                scale: _,
                displacement,
            }) => {
                let addend = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(immediate)) => isize::try_from(*immediate).unwrap(),
                    Some(Immediate::Immediate16(immediate)) => isize::try_from(*immediate).unwrap(),
                    Some(Immediate::Immediate32(immediate)) => isize::try_from(*immediate).unwrap(),
                    Some(Immediate::Immediate64(immediate)) => isize::try_from(*immediate).unwrap(),
                };
                let relocation = Relocation::data(
                    state.buffer_len(),
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Quad,
                    addend,
                );
                state.add_relocation(relocation);

                state.buffer_add(&[0; arch::WORD_SIZE]);
            }
            Operand::Symbol(symbol) => {
                let relocation = Relocation::data(
                    state.buffer_len(),
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Quad,
                    0,
                );
                state.add_relocation(relocation);

                state.buffer_add(&[0; arch::WORD_SIZE]);
            }
            Operand::Blob(operands) => {
                for operand in operands {
                    Self::assemble_initializer(state, operand);
                }
            }
            Operand::Null(operand) => {
                for _ in 0..*operand {
                    state.buffer_add(&[0x00])
                }
            }
            Operand::String(string) => {
                state.buffer_add(&string[..]);
            }
            _ => panic!("Unable to initialize global variable with {}", operand),
        }
    }

    fn assemble_register(_: &mut State, register: &Register) -> ZydisRegister {
        match register {
            Register::RAX => ZydisRegister::RAX,
            Register::RBX => ZydisRegister::RBX,
            Register::RCX => ZydisRegister::RCX,
            Register::RDX => ZydisRegister::RDX,
            Register::RDI => ZydisRegister::RDI,
            Register::RSI => ZydisRegister::RSI,
            Register::RBP => ZydisRegister::RBP,
            Register::RSP => ZydisRegister::RSP,
            Register::R8 => ZydisRegister::R8,
            Register::R9 => ZydisRegister::R9,
            Register::R10 => ZydisRegister::R10,
            Register::R11 => ZydisRegister::R11,
            Register::R12 => ZydisRegister::R12,
            Register::R13 => ZydisRegister::R13,
            Register::R14 => ZydisRegister::R14,
            Register::R15 => ZydisRegister::R15,
            Register::RIP => ZydisRegister::RIP,
            Register::RFLAGS => ZydisRegister::RFLAGS,
            Register::EAX => ZydisRegister::EAX,
            Register::EBX => ZydisRegister::EBX,
            Register::ECX => ZydisRegister::ECX,
            Register::EDX => ZydisRegister::EDX,
            Register::EDI => ZydisRegister::EDI,
            Register::ESI => ZydisRegister::ESI,
            Register::EBP => ZydisRegister::EBP,
            Register::ESP => ZydisRegister::ESP,
            Register::R8D => ZydisRegister::R8D,
            Register::R9D => ZydisRegister::R9D,
            Register::R10D => ZydisRegister::R10D,
            Register::R11D => ZydisRegister::R11D,
            Register::R12D => ZydisRegister::R12D,
            Register::R13D => ZydisRegister::R13D,
            Register::R14D => ZydisRegister::R14D,
            Register::R15D => ZydisRegister::R15D,
            Register::EIP => ZydisRegister::EIP,
            Register::EFLAGS => ZydisRegister::EFLAGS,
            Register::AX => ZydisRegister::AX,
            Register::BX => ZydisRegister::BX,
            Register::CX => ZydisRegister::CX,
            Register::DX => ZydisRegister::DX,
            Register::DI => ZydisRegister::DI,
            Register::SI => ZydisRegister::SI,
            Register::BP => ZydisRegister::BP,
            Register::SP => ZydisRegister::SP,
            Register::R8W => ZydisRegister::R8W,
            Register::R9W => ZydisRegister::R9W,
            Register::R10W => ZydisRegister::R10W,
            Register::R11W => ZydisRegister::R11W,
            Register::R12W => ZydisRegister::R12W,
            Register::R13W => ZydisRegister::R13W,
            Register::R14W => ZydisRegister::R14W,
            Register::R15W => ZydisRegister::R15W,
            Register::IP => ZydisRegister::IP,
            Register::FLAGS => ZydisRegister::FLAGS,
            Register::AH => ZydisRegister::AH,
            Register::BH => ZydisRegister::BH,
            Register::CH => ZydisRegister::CH,
            Register::DH => ZydisRegister::DH,
            Register::AL => ZydisRegister::AL,
            Register::BL => ZydisRegister::BL,
            Register::CL => ZydisRegister::CL,
            Register::DL => ZydisRegister::DL,
            Register::SIL => ZydisRegister::SIL,
            Register::DIL => ZydisRegister::DIL,
            Register::BPL => ZydisRegister::BPL,
            Register::SPL => ZydisRegister::SPL,
            Register::R8B => ZydisRegister::R8B,
            Register::R9B => ZydisRegister::R9B,
            Register::R10B => ZydisRegister::R10B,
            Register::R11B => ZydisRegister::R11B,
            Register::R12B => ZydisRegister::R12B,
            Register::R13B => ZydisRegister::R13B,
            Register::R14B => ZydisRegister::R14B,
            Register::R15B => ZydisRegister::R15B,
        }
    }

    fn assemble_immediate(_: &mut State, immediate: &Immediate) -> ZydisOperand {
        match immediate {
            Immediate::Immediate8(immediate) => ZydisOperand::from(*immediate),
            Immediate::Immediate16(immediate) => ZydisOperand::from(*immediate),
            Immediate::Immediate32(immediate) => ZydisOperand::from(*immediate),
            Immediate::Immediate64(immediate) => ZydisOperand::from(*immediate),
        }
    }

    fn assemble_memory(state: &mut State, memory: &Memory) -> ZydisOperand {
        if let Some(symbol) = &memory.symbol {
            todo!("Unsupported symbol ({}) in memory operand", symbol);
        }

        let base = memory
            .base
            .map(|base| Self::assemble_register(state, &base));

        let index = memory
            .index
            .map(|index| Self::assemble_register(state, &index));

        let scale = memory.scale.map(|scale| match scale {
            Scale::Scale1 => 1,
            Scale::Scale2 => 2,
            Scale::Scale4 => 4,
            Scale::Scale8 => 8,
        });

        let displacement: Option<i64> =
            memory.displacement.map(|displacement| match displacement {
                Immediate::Immediate8(immediate) => immediate as _,
                Immediate::Immediate16(immediate) => immediate as _,
                Immediate::Immediate32(immediate) => immediate as _,
                Immediate::Immediate64(immediate) => immediate as _,
            });

        let size = memory.size as _;

        match (base, index, scale, displacement) {
            (None, None, None, Some(displacement)) => {
                ZydisOperand::mem_abs(size, u64::try_from(displacement).unwrap())
            }
            (Some(base), None, _, None) => ZydisOperand::mem_base_disp(size, base, 0),
            (Some(base), None, _, Some(displacement)) => {
                ZydisOperand::mem_base_disp(size, base, i32::try_from(displacement).unwrap())
            }
            _ => panic!("Unsupported memory operand: {}", memory),
        }
    }

    fn assemble_operand(state: &mut State, operand: &Operand) -> ZydisOperand {
        match operand {
            Operand::Register(register) => Self::assemble_register(state, register).into(),
            Operand::Immediate(immediate) => Self::assemble_immediate(state, immediate),
            Operand::Memory(memory) => Self::assemble_memory(state, memory),
            Operand::Symbol(_) => todo!(),
            Operand::TemporarySymbol(_) => todo!(),
            Operand::Null(_) => todo!(),
            Operand::String(_) | Operand::Blob(_) | Operand::Label(_) => {
                panic!("Invalid operand for Zydis: {}", operand)
            }
        }
    }

    fn assemble_push(state: &mut State, _: &Function, instruction: &Push) {
        let src = instruction.get_src().unwrap();
        let operand = Self::assemble_operand(state, src);
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::PUSH)
            .add_operand(operand)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_mov(state: &mut State, _: &Function, instruction: &Mov) {
        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        match instruction.get_src() {
            Some(Operand::Symbol(symbol)) if Self::require_abs_addressing(symbol) => {
                let instruction_offset = state.buffer().len();
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
                    .add_operand(dst)
                    .add_operand(Self::assemble_operand(
                        state,
                        &Operand::Immediate(Immediate::Immediate64(0x1122334455667788)),
                    ))
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
                let instruction_len = state.buffer().len() - instruction_offset;
                let offset = 2;

                assert!(state.buffer()[instruction_offset + offset + 7] == 0x11);
                assert!(state.buffer()[instruction_offset + offset + 6] == 0x22);
                assert!(state.buffer()[instruction_offset + offset + 5] == 0x33);
                assert!(state.buffer()[instruction_offset + offset + 4] == 0x44);
                assert!(state.buffer()[instruction_offset + offset + 3] == 0x55);
                assert!(state.buffer()[instruction_offset + offset + 2] == 0x66);
                assert!(state.buffer()[instruction_offset + offset + 1] == 0x77);
                assert!(state.buffer()[instruction_offset + offset + 0] == 0x88);

                let relocation = Relocation::text(
                    instruction_offset,
                    instruction_len,
                    offset,
                    RelocationType::External(symbol.id()),
                    RelocationWidth::Quad,
                    0,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, symbol);
                state.add_relocation(relocation);
            }
            Some(Operand::Memory(Memory {
                size,
                segment: Some(Segment::GS),
                base: None,
                symbol: None,
                tmp_symbol: None,
                index: None,
                scale: None,
                displacement: Some(displacement),
            })) => {
                let displacement: i64 = (*displacement).try_into().unwrap();
                let src = ZydisOperand::mem_abs(*size as _, displacement as _);

                let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
                    .add_operand(dst)
                    .add_operand(src)
                    .set_prefixes(InstructionAttributes::HAS_SEGMENT_GS)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            Some(Operand::Memory(Memory {
                size,
                segment: Some(Segment::GS),
                base: Some(base),
                symbol: None,
                tmp_symbol: None,
                index: None,
                scale: None,
                displacement: None,
            })) => {
                let base = Self::assemble_register(state, base);
                let src = ZydisOperand::mem_base_disp(*size as _, base, 0);

                let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
                    .add_operand(dst)
                    .add_operand(src)
                    .set_prefixes(InstructionAttributes::HAS_SEGMENT_GS)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            _ => {
                let src = instruction.get_src().unwrap();
                let src = Self::assemble_operand(state, src);

                let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
        };
    }

    fn assemble_sub(state: &mut State, _: &Function, instruction: &Sub) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SUB)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_pop(state: &mut State, _: &Function, instruction: &Pop) {
        let dst = instruction.get_dst().unwrap();
        let operand = Self::assemble_operand(state, dst);
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::POP)
            .add_operand(operand)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_ret(state: &mut State, _: &Function, _: &Ret) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::RET)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_jmp(state: &mut State, _: &Function, instruction: &Jmp) {
        let mnemonic = match instruction.get_condition() {
            None => ZydisMnemonic::JMP,
            Some(Condition::A) => ZydisMnemonic::JNBE,
            Some(Condition::AE) => ZydisMnemonic::JNB,
            Some(Condition::B) => ZydisMnemonic::JB,
            Some(Condition::BE) => ZydisMnemonic::JBE,
            Some(Condition::E) => ZydisMnemonic::JZ,
            Some(Condition::NE) => ZydisMnemonic::JNZ,
            Some(Condition::G) => ZydisMnemonic::JNLE,
            Some(Condition::GE) => ZydisMnemonic::JNL,
            Some(Condition::NG) => todo!(),
            Some(Condition::NGE) => todo!(),
            Some(Condition::L) => ZydisMnemonic::JL,
            Some(Condition::LE) => ZydisMnemonic::JLE,
            Some(Condition::NL) => todo!(),
            Some(Condition::NLE) => todo!(),
            Some(Condition::C) => todo!(),
            Some(Condition::NC) => todo!(),
            Some(Condition::ECXZ) => todo!(),
            Some(Condition::RCXZ) => todo!(),
            Some(Condition::NO) => todo!(),
            Some(Condition::NP) => todo!(),
            Some(Condition::NS) => todo!(),
            Some(Condition::NZ) => ZydisMnemonic::JNZ,
            Some(Condition::O) => todo!(),
            Some(Condition::PE) => todo!(),
            Some(Condition::PO) => todo!(),
            Some(Condition::S) => todo!(),
            Some(Condition::Z) => ZydisMnemonic::JZ,
        };

        let src = instruction.get_src().unwrap();
        match src {
            Operand::Label(label) => {
                // Use 32bit displacement, just to be sure ;-)
                // Encoding: 0F XX aa bb cc dd
                let src = Self::assemble_immediate(state, &Immediate::Immediate32(0x11_22_33_44));
                let request = ZydisEncoderRequest::new64(mnemonic)
                    .add_operand(src)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Label(*label),
                    RelocationWidth::Word,
                    0,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, label);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            Operand::Register(_) => todo!(),
            Operand::Immediate(_) => todo!(),
            Operand::Memory(_) => todo!(),
            Operand::Symbol(_) => todo!(),
            _ => panic!("Unsupported operand for JMP/JCC: {}", src),
        };
    }

    fn assemble_cmp(state: &mut State, _: &Function, instruction: &Cmp) {
        let src = instruction.get_left_src();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_right_src();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CMP)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_setcc(state: &mut State, _: &Function, instruction: &SetCC) {
        let mnemonic = match instruction.get_condition().unwrap() {
            Condition::A => ZydisMnemonic::SETNBE,
            Condition::AE => ZydisMnemonic::SETNB,
            Condition::B => ZydisMnemonic::SETB,
            Condition::BE => ZydisMnemonic::SETBE,
            Condition::E => ZydisMnemonic::SETZ,
            Condition::NE => ZydisMnemonic::SETNZ,
            Condition::G => ZydisMnemonic::SETNLE,
            Condition::GE => ZydisMnemonic::SETNL,
            Condition::NG => todo!(),
            Condition::NGE => todo!(),
            Condition::L => ZydisMnemonic::SETL,
            Condition::LE => ZydisMnemonic::SETLE,
            Condition::NL => todo!(),
            Condition::NLE => todo!(),
            Condition::C => todo!(),
            Condition::NC => todo!(),
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
            Condition::NO => todo!(),
            Condition::NP => todo!(),
            Condition::NS => todo!(),
            Condition::NZ => ZydisMnemonic::SETNZ,
            Condition::O => todo!(),
            Condition::PE => todo!(),
            Condition::PO => todo!(),
            Condition::S => todo!(),
            Condition::Z => ZydisMnemonic::SETZ,
        };

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(mnemonic)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_add(state: &mut State, _: &Function, instruction: &Add) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::ADD)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cmov(state: &mut State, _: &Function, instruction: &CMov) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let mnemonic = match instruction.get_condition().unwrap() {
            Condition::A => todo!(),
            Condition::AE => todo!(),
            Condition::B => todo!(),
            Condition::BE => todo!(),
            Condition::E => ZydisMnemonic::CMOVZ,
            Condition::NE => ZydisMnemonic::CMOVNZ,
            Condition::G => todo!(),
            Condition::GE => todo!(),
            Condition::NG => todo!(),
            Condition::NGE => todo!(),
            Condition::L => todo!(),
            Condition::LE => todo!(),
            Condition::NL => todo!(),
            Condition::NLE => todo!(),
            Condition::C => todo!(),
            Condition::NC => todo!(),
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
            Condition::NO => todo!(),
            Condition::NP => todo!(),
            Condition::NS => todo!(),
            Condition::NZ => ZydisMnemonic::CMOVNZ,
            Condition::O => todo!(),
            Condition::PE => todo!(),
            Condition::PO => todo!(),
            Condition::S => todo!(),
            Condition::Z => ZydisMnemonic::CMOVZ,
        };

        let request = ZydisEncoderRequest::new64(mnemonic)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_call(state: &mut State, _: &Function, instruction: &Call) {
        match instruction.get_target() {
            Operand::Symbol(symbol) if Self::require_abs_addressing(symbol) => {
                // Use absolute addressing
                let target = Self::assemble_immediate(
                    state,
                    &Immediate::Immediate64(0x11_22_33_44_55_66_77_88),
                );
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
                    .add_operand(ZydisOperand::reg(ZydisRegister::R10))
                    .add_operand(target)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 8);
                assert!(request[len - 8] == 0x88);
                assert!(request[len - 7] == 0x77);
                assert!(request[len - 6] == 0x66);
                assert!(request[len - 5] == 0x55);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 8,
                    RelocationType::External(symbol.id()),
                    RelocationWidth::Quad,
                    0,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, symbol);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);

                let request = ZydisEncoderRequest::new64(ZydisMnemonic::CALL)
                    .add_operand(ZydisOperand::reg(ZydisRegister::R10))
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            Operand::Symbol(symbol) => {
                // Use 32bit displacement, just to be sure ;-)
                let target =
                    Self::assemble_immediate(state, &Immediate::Immediate32(0x11_22_33_44));
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::CALL)
                    .add_operand(target)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Word,
                    0,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, symbol);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            Operand::Register(register) => {
                let target: ZydisOperand = Self::assemble_register(state, register).into();
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::CALL)
                    .add_operand(target)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            Operand::Immediate(_) => todo!(),
            Operand::Memory(_) => todo!(),
            target => panic!("Unexpected target ({}) for CALL instruction", target),
        }
    }

    fn assemble_shl(state: &mut State, _: &Function, instruction: &SHL) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SHL)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_shr(state: &mut State, _: &Function, instruction: &SHR) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SHR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_imul(state: &mut State, _: &Function, instruction: &IMul) {
        let original_src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, original_src);

        let original_dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, original_dst);

        match (original_src, original_dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::IMUL)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            (Operand::Immediate(_), Operand::Register(_)) => {
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::IMUL)
                    .add_operand(dst.clone())
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            _ => todo!("Unsupported operand combination for {}", instruction),
        };
    }

    fn assemble_div(state: &mut State, _: &Function, instruction: &Div) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::DIV)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_idiv(state: &mut State, _: &Function, instruction: &IDiv) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::IDIV)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_and(state: &mut State, _: &Function, instruction: &And) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::AND)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_or(state: &mut State, _: &Function, instruction: &Or) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::OR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_xor(state: &mut State, _: &Function, instruction: &Xor) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::XOR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_neg(state: &mut State, _: &Function, instruction: &Neg) {
        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::NEG)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_lea(state: &mut State, _: &Function, instruction: &Lea) {
        let src = instruction.get_src().unwrap();
        let dst = instruction.get_dst().unwrap();

        match (src, dst) {
            (
                Operand::Memory(Memory {
                    base: Some(base),
                    symbol: None,
                    index: Some(index),
                    scale: Some(scale),
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) => {
                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                };

                let scale = match scale {
                    Scale::Scale1 => 1,
                    Scale::Scale2 => 2,
                    Scale::Scale4 => 4,
                    Scale::Scale8 => 8,
                };

                let src = ZydisOperand::mem_custom(ZydisMemory {
                    base: Self::assemble_register(state, base),
                    index: Self::assemble_register(state, index),
                    scale,
                    displacement,
                    size: arch::WORD_SIZE as _,
                });

                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            (
                Operand::Memory(Memory {
                    base: None,
                    symbol: Some(symbol),
                    index: None,
                    scale: _,
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) if Self::require_abs_addressing(symbol) => {
                // Use absolute addressing
                let src = Self::assemble_immediate(
                    state,
                    &Immediate::Immediate64(0x11_22_33_44_55_66_77_88),
                );
                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 8] == 0x88);
                assert!(request[len - 7] == 0x77);
                assert!(request[len - 6] == 0x66);
                assert!(request[len - 5] == 0x55);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                };

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 8,
                    RelocationType::External(symbol.id()),
                    RelocationWidth::Quad,
                    displacement,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, symbol);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            (
                Operand::Memory(Memory {
                    base: None,
                    symbol: Some(symbol),
                    index: None,
                    scale: _,
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) => {
                // Use 32bit displacement, just to be sure ;-)
                let src = ZydisOperand::mem_custom(ZydisMemory {
                    base: ZydisRegister::RIP,
                    index: ZydisRegister::NONE,
                    scale: 0,
                    displacement: 0x11_22_33_44,
                    size: arch::WORD_SIZE as _,
                });

                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                };

                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst.clone())
                    .add_operand(src)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Word,
                    displacement,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, symbol);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            (
                Operand::Memory(Memory {
                    base: None,
                    symbol: None,
                    tmp_symbol: Some(tmp_symbol),
                    index: None,
                    scale: _,
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) => {
                // Use 32bit displacement, just to be sure ;-)
                let src = ZydisOperand::mem_custom(ZydisMemory {
                    base: ZydisRegister::RIP,
                    index: ZydisRegister::NONE,
                    scale: 0,
                    displacement: 0x11_22_33_44,
                    size: arch::WORD_SIZE as _,
                });

                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        isize::try_from(*displacement).unwrap()
                    }
                };

                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst.clone())
                    .add_operand(src)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let symbol_id: &SymbolID = tmp_symbol.borrow();

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Symbol(*symbol_id),
                    RelocationWidth::Word,
                    displacement,
                );
                log::trace!("Adding internal relocation {} ({})", relocation, tmp_symbol);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            (
                Operand::Memory(Memory {
                    base: Some(base),
                    index: None,
                    scale: _,
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) => {
                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                };

                let src = ZydisOperand::mem_base_disp(
                    arch::WORD_SIZE as _,
                    Self::assemble_register(state, base),
                    displacement,
                );

                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            _ => {
                let src = Self::assemble_operand(state, src);
                let dst = Self::assemble_operand(state, dst);

                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .expect(alloc::format!("{}", instruction).as_str());
                state.buffer_add(&request[..]);
            }
        }
    }

    fn assemble_movsx(state: &mut State, _: &Function, instruction: &MovSX) {
        let src = instruction.get_src().unwrap();
        let dst = instruction.get_dst().unwrap();

        let mnemonic = match src.size() == 4 && dst.size() == 8 {
            true => ZydisMnemonic::MOVSXD,
            false => ZydisMnemonic::MOVSX,
        };

        let src = Self::assemble_operand(state, src);

        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(mnemonic)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_movzx(state: &mut State, _: &Function, instruction: &MovZX) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOVZX)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_movsb(state: &mut State, _: &Function, _: &MovSB) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOVSB)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_movsq(state: &mut State, _: &Function, _: &MovSQ) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOVSQ)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_sar(state: &mut State, _: &Function, instruction: &SAR) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SAR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cdq(state: &mut State, _: &Function, _: &CDQ) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CDQ)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cwd(state: &mut State, _: &Function, _: &CWD) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CWD)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cqo(state: &mut State, _: &Function, _: &CQO) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CQO)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_xchg(state: &mut State, _: &Function, instruction: &XChg) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::XCHG)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_xadd(state: &mut State, _: &Function, instruction: &XAdd) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::XADD)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cmpxchg(state: &mut State, _: &Function, instruction: &CmpXChg) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CMPXCHG)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_int3(state: &mut State, _: &Function, _: &Int3) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::INT3)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_mfence(state: &mut State, _: &Function, _: &MFence) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MFENCE)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_lfence(state: &mut State, _: &Function, _: &LFence) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::LFENCE)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosb(state: &mut State, _: &Function, _: &StoSB) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSB)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosw(state: &mut State, _: &Function, _: &StoSW) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSW)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosd(state: &mut State, _: &Function, _: &StoSD) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSD)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosq(state: &mut State, _: &Function, _: &StoSQ) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSQ)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_bsf(state: &mut State, _: &Function, instruction: &BSF) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::BSF)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_bsr(state: &mut State, _: &Function, instruction: &BSR) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::BSR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_test(state: &mut State, _: &Function, instruction: &Test) {
        let src = instruction.get_left_src();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_right_src();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::TEST)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_sal(state: &mut State, _: &Function, instruction: &SAL) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SHL)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }
}

/// [`Assembler`] to create object files in the [`ELF`] format.
pub struct ObjAssembler {
    symbols: BTreeSet<SymbolID>,

    alignment_data: usize,
    alignment_bss: usize,
    alignment_rodata: usize,
    alignment_text: usize,

    state_data: State,
    state_bss: State,
    state_rodata: State,
    state_text: State,

    text_offsets: BTreeMap<SymbolID, usize>,

    elf: ELF,
}

impl ObjAssembler {
    /// Add [`GlobalVariable`] to [`ObjAssembler`].
    pub fn global_variable(&mut self, global_var: &GlobalVariable) {
        // Early out: external global variable
        if global_var.external() {
            // Nothing to do here!
            return;
        }

        // Early out: already processed variable
        let symbol_id = global_var.id();
        if !self.symbols.insert(symbol_id) {
            // Nothing to do here!
            return;
        }

        // Determine target section
        let (section, section_alignment, section_state) = if global_var.constant() {
            // Found .rodata
            (
                Section::RODATA,
                &mut self.alignment_rodata,
                &mut self.state_rodata,
            )
        } else if matches!(global_var.initializer(), Operand::Null(_)) {
            // Found .bss
            (Section::BSS, &mut self.alignment_bss, &mut self.state_bss)
        } else {
            // Found .data
            (
                Section::DATA,
                &mut self.alignment_data,
                &mut self.state_data,
            )
        };

        // Increase alignment of section if necessary
        let alignment = global_var.alignment();
        *section_alignment = usize::max(*section_alignment, alignment);

        // Align symbol
        let offset = section_state.buffer_len() % alignment;
        if offset != 0 {
            let padding = alignment - offset;
            for _ in 0..padding {
                section_state.buffer_add(&[0x00]);
            }
        }

        // Process function
        let start = section_state.buffer_len();
        Assembler::assemble_initializer(section_state, global_var.initializer());
        let end = section_state.buffer_len();
        let size = end - start;

        // Add symbol to ELF
        self.elf.add_global_symbol(
            global_var.identifier(),
            global_var.global(),
            section,
            start as _,
            size,
        );
    }

    /// Add [`Function`] to [`ObjAssembler`].
    pub fn function(&mut self, function: &Function) {
        // Early out: external functions
        let symbol = function.symbol();
        if function.external() {
            // Nothing to do here!
            if !Compiler::is_callable_intrinsic(&symbol) {
                return;
            }
        }

        // Early out: already processed function
        let symbol_id = symbol.id();
        if !self.symbols.insert(symbol_id) {
            // Nothing to do here!
            return;
        }

        // Increase alignment of section if necessary
        let alignment = symbol.alignment();
        self.alignment_text = usize::max(self.alignment_text, alignment);

        // Align symbol
        let offset = self.state_text.buffer_len() % alignment;
        if offset != 0 {
            let padding = alignment - offset;
            for _ in 0..padding {
                self.state_text.buffer_add(&[0x00]);
            }
        }

        // Process function
        let start = self.state_text.buffer_len();
        Assembler::function(&mut self.state_text, function);
        let end = self.state_text.buffer_len();
        let size = end - start;

        // Add symbol to ELF
        self.elf.add_function(
            symbol.identifier(),
            symbol.global(),
            start as *const c_void,
            size,
        );

        // Add to internal symbol map
        self.text_offsets.insert(symbol.id(), start);
    }

    /// Generate [`ELF`] from [`ObjAssembler`].
    pub fn generate(mut self, compiler: &Compiler) -> ELF {
        // Resolve global variables
        const DATA_IDX: usize = 0;
        const BSS_IDX: usize = 1;
        const RODATA_IDX: usize = 2;
        let mut states = [
            &mut self.state_data,
            &mut self.state_bss,
            &mut self.state_rodata,
        ];

        for (i, state) in states.iter_mut().enumerate() {
            state.try_resolve(|_, relocation| {
                assert!(relocation.get_instruction_offset() == 0);
                assert!(relocation.get_instruction_len() == 0);
                let offset = relocation.get_offset();
                let addend = relocation.get_addend();

                match relocation.get_ty() {
                    RelocationType::Label(label) => panic!(
                        "Unsupported reference in initializer of global variable: {}",
                        label
                    ),
                    RelocationType::Symbol(target) => {
                        let target = compiler.symbols.get_by_id(*target);

                        let info = ELF64Rela::R_X86_64_64;
                        let elf64rela = ELF64Rela {
                            r_offset: offset as _,
                            r_info: info as _,
                            r_addend: addend as _,
                        };

                        match i {
                            DATA_IDX => self.elf.add_data_relocation(&target, elf64rela),
                            BSS_IDX => self.elf.add_bss_relocation(&target, elf64rela),
                            RODATA_IDX => self.elf.add_rodata_relocation(&target, elf64rela),
                            _ => panic!(),
                        };
                    }
                    RelocationType::External(_) => todo!(),
                };

                true
            });
        }

        // Resolve functions
        self.state_text.try_resolve(|state, relocation| {
            let instruction_offset = relocation.get_instruction_offset();
            let instruction_len = relocation.get_instruction_len();
            let base = instruction_offset + instruction_len;
            let addend = relocation.get_addend();

            let offset = relocation.get_instruction_offset() + relocation.get_offset();

            let target = match relocation.get_ty() {
                RelocationType::Label(label) => state.label(label).unwrap(),
                RelocationType::Symbol(target) => match self.text_offsets.get(target) {
                    Some(target) => *target,
                    None => {
                        let target = compiler.symbols.get_by_id(*target);

                        let addend = isize::try_from(relocation.get_offset()).unwrap()
                            - isize::try_from(relocation.get_instruction_len()).unwrap()
                            + addend;

                        let info = match target.external() {
                            true => ELF64Rela::R_X86_64_PLT32,
                            false => ELF64Rela::R_X86_64_PC32,
                        };
                        let elf64rela = ELF64Rela {
                            r_offset: offset as _,
                            r_info: info as _,
                            r_addend: addend as _,
                        };
                        self.elf.add_text_relocation(&target, elf64rela);
                        return true;
                    }
                },
                RelocationType::External(target) => match self.text_offsets.get(target) {
                    Some(target) => *target,
                    None => {
                        let target = compiler.symbols.get_by_id(*target);

                        let elf64rela = ELF64Rela {
                            r_offset: offset as _,
                            r_info: ELF64Rela::R_X86_64_64 as _,
                            r_addend: 0,
                        };
                        self.elf.add_text_relocation(&target, elf64rela);
                        return true;
                    }
                },
            };

            let mut value = isize::try_from(target).unwrap() - isize::try_from(base).unwrap();
            value += addend;

            match relocation.get_width() {
                RelocationWidth::Byte => match i8::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 1]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
                RelocationWidth::HalfWord => match i16::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 2]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
                RelocationWidth::Word => match i32::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 4]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
                RelocationWidth::Quad => match i64::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 8]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
            }

            true
        });

        // Take ELF
        let mut elf = ELF::new();
        core::mem::swap(&mut self.elf, &mut elf);

        // Add .data section
        elf.add_data_section(states[DATA_IDX].buffer(), self.alignment_data);

        // Add .bss section
        elf.add_bss_section(states[BSS_IDX].buffer(), self.alignment_bss);

        // Add .rodata section
        elf.add_rodata_section(states[RODATA_IDX].buffer(), self.alignment_rodata);

        // Add .text section
        elf.add_text_section(self.state_text.buffer(), self.alignment_text);

        elf
    }

    /// Create a new [`ObjAssembler`].
    pub fn new() -> Self {
        Self {
            symbols: BTreeSet::new(),
            alignment_data: 1,
            alignment_bss: 1,
            alignment_rodata: 1,
            alignment_text: 1,
            state_data: State::new(),
            state_bss: State::new(),
            state_rodata: State::new(),
            state_text: State::new(),
            text_offsets: BTreeMap::new(),
            elf: ELF::new(),
        }
    }
}
