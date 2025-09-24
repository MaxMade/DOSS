//! Architecture-specific information.

#![allow(unused)]

use crate::lowered::instruction::Instruction;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::VirtualRegister;

/// Requested stack alignment for x86_64 according to System-V ABI.
pub const STACK_ALIGNMENT: usize = 16;

/// Natural CPU word size of the x86_64 architecture.
pub const WORD_SIZE: usize = 8;

/// Minimum CPU cache line size for the x86_64 architecture.
pub const CACHE_LINE_SIZE: usize = 64;

/// Support size of immediate values (in bytes) in instruction encoding
pub const SUPPORTED_IMMEDIATE_SIZE_INSTRUCTIONS: usize = 4;

/// Support of sign extending larger immediate values than
/// [SUPPORTED_IMMEDIATE_SIZE_INSTRUCTIONS].
pub const SUPPORTED_IMMEDIATE_SIGN_EXTENSION: bool = true;

/// Support size of displacement values (in bytes) in instruction encoding
pub const SUPPORTED_DISPLACEMENT_SIZE_INSTRUCTIONS: usize = 2;

/// Number of parameter registers.
pub const NUM_PARAM_REGS: usize = LIR_PARAM_REGS.len();

/// Stack pointer register.
pub const LIR_STACK_POINTER: crate::lowered::operand::PhysicalRegister =
    crate::lowered::operand::PhysicalRegister::RSP;

/// Registers used for returning values from a function call.
pub const LIR_RET_VAL_REGS: [crate::lowered::operand::PhysicalRegister; 2] = [
    crate::lowered::operand::PhysicalRegister::RAX,
    crate::lowered::operand::PhysicalRegister::RDX,
];

/// Registers used for passing parameters to a function call.
pub const LIR_PARAM_REGS: [crate::lowered::operand::PhysicalRegister; 6] = [
    crate::lowered::operand::PhysicalRegister::RDI,
    crate::lowered::operand::PhysicalRegister::RSI,
    crate::lowered::operand::PhysicalRegister::RDX,
    crate::lowered::operand::PhysicalRegister::RCX,
    crate::lowered::operand::PhysicalRegister::R8,
    crate::lowered::operand::PhysicalRegister::R9,
];

/// Registers saved by caller (if further needed).
pub const LIR_CALLER_SAVED_REGS: [crate::lowered::operand::PhysicalRegister; 9] = [
    crate::lowered::operand::PhysicalRegister::RAX,
    crate::lowered::operand::PhysicalRegister::RDI,
    crate::lowered::operand::PhysicalRegister::RSI,
    crate::lowered::operand::PhysicalRegister::RDX,
    crate::lowered::operand::PhysicalRegister::RCX,
    crate::lowered::operand::PhysicalRegister::R8,
    crate::lowered::operand::PhysicalRegister::R9,
    crate::lowered::operand::PhysicalRegister::R10,
    crate::lowered::operand::PhysicalRegister::R11,
];

/// Registers saved by callee (if further needed).
pub const LIR_CALLEE_SAVED_REGS: [crate::lowered::operand::PhysicalRegister; 5] = [
    crate::lowered::operand::PhysicalRegister::RBX,
    crate::lowered::operand::PhysicalRegister::R12,
    crate::lowered::operand::PhysicalRegister::R13,
    crate::lowered::operand::PhysicalRegister::R14,
    crate::lowered::operand::PhysicalRegister::R15,
];

/// Stack pointer register.
pub const ASSEMBLY_STACK_POINTER: crate::assembly::operand::Register =
    crate::assembly::operand::Register::RSP;

/// Registers used for returning values from a function call.
pub const ASSEMBLY_RET_VAL_REGS: [crate::assembly::operand::Register; 2] = [
    crate::assembly::operand::Register::RAX,
    crate::assembly::operand::Register::RDX,
];

/// Registers used for passing parameters to a function call.
pub const ASSEMBLY_PARAM_REGS: [crate::assembly::operand::Register; 6] = [
    crate::assembly::operand::Register::RDI,
    crate::assembly::operand::Register::RSI,
    crate::assembly::operand::Register::RDX,
    crate::assembly::operand::Register::RCX,
    crate::assembly::operand::Register::R8,
    crate::assembly::operand::Register::R9,
];

/// Registers saved by caller (if further needed).
pub const ASSEMBLY_CALLER_SAVED_REGS: [crate::assembly::operand::Register; 9] = [
    crate::assembly::operand::Register::RAX,
    crate::assembly::operand::Register::RDI,
    crate::assembly::operand::Register::RSI,
    crate::assembly::operand::Register::RDX,
    crate::assembly::operand::Register::RCX,
    crate::assembly::operand::Register::R8,
    crate::assembly::operand::Register::R9,
    crate::assembly::operand::Register::R10,
    crate::assembly::operand::Register::R11,
];

/// Registers saved by callee (if further needed).
pub const ASSEMBLY_CALLEE_SAVED_REGS: [crate::assembly::operand::Register; 5] = [
    crate::assembly::operand::Register::RBX,
    crate::assembly::operand::Register::R12,
    crate::assembly::operand::Register::R13,
    crate::assembly::operand::Register::R14,
    crate::assembly::operand::Register::R15,
];

/// Maximum instruction size (in bytes).
pub const MAXIMUM_INSTRUCTION_SIZE: usize = 17;

/// Required function alignment (in bytes).
pub const FUNCTION_ALIGNMENT: usize = 16;

/// Get register hints for lowered instruction.
pub fn register_hints<F>(instruction: &Instruction, callback: F)
where
    F: FnMut(&VirtualRegister, &PhysicalRegister),
{
    let mut callback = callback;

    match instruction {
        Instruction::Add(add) => { /* Nothing to do here! */ }
        Instruction::And(and) => { /* Nothing to do here! */ }
        Instruction::Call(call) => {
            // Process source operands
            for (parameter, phys_reg) in call.get_parameters().zip(LIR_PARAM_REGS.iter()) {
                if let Operand::VirtualRegister(virt_reg) = parameter {
                    let size = virt_reg.size();
                    let phys_reg = phys_reg.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
            }
            // Process destination operands
            if let Some(dst) = call.get_dst() {
                match dst {
                    Operand::VirtualRegister(virt_reg) => {
                        let size = virt_reg.size();
                        let phys_reg = LIR_RET_VAL_REGS[0].resize(size);
                        callback(virt_reg, &phys_reg);
                    }
                    Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                        let size = virt_reg_a.size();
                        let phys_reg = LIR_RET_VAL_REGS[0].resize(size);
                        callback(virt_reg_a, &phys_reg);

                        let size = virt_reg_b.size();
                        let phys_reg = LIR_RET_VAL_REGS[1].resize(size);
                        callback(virt_reg_b, &phys_reg);
                    }
                    _ => panic!(),
                };
            }
        }
        Instruction::Cmp(cmp) => { /* Nothing to do here! */ }
        Instruction::AtomicExchange(exchange) => { /* Nothing to do here! */ }
        Instruction::AtomicCompareExchange(cmpxchg) => match cmpxchg.get_expected() {
            Operand::VirtualRegister(virt_reg) => {
                let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                callback(virt_reg, &phys_reg);
            }
            _ => panic!(),
        },
        Instruction::AtomicExchangeAdd(exchange_add) => { /* Nothing to do here! */ }
        Instruction::AtomicExchangeSub(exchange_sub) => { /* Nothing to do here! */ }
        Instruction::AtomicLoad(load) => { /* Nothing to do here! */ }
        Instruction::AtomicStore(store) => { /* Nothing to do here! */ }
        Instruction::UDiv(udiv) => {
            match udiv.get_quotient() {
                Operand::VirtualRegister(virt_reg) => {
                    let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                _ => panic!(),
            }

            match udiv.get_remainder() {
                Operand::VirtualRegister(virt_reg) => {
                    let phys_reg = PhysicalRegister::RDX.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                _ => panic!(),
            }

            match udiv.get_dividend() {
                Operand::VirtualRegister(virt_reg) => {
                    let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                _ => panic!(),
            }
        }
        Instruction::SDiv(sdiv) => {
            match sdiv.get_quotient() {
                Operand::VirtualRegister(virt_reg) => {
                    let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                _ => panic!(),
            }

            match sdiv.get_remainder() {
                Operand::VirtualRegister(virt_reg) => {
                    let phys_reg = PhysicalRegister::RDX.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                _ => panic!(),
            }

            match sdiv.get_dividend() {
                Operand::VirtualRegister(virt_reg) => {
                    let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                _ => panic!(),
            }
        }
        Instruction::Jmp(jmp) => { /* Nothing to do here! */ }
        Instruction::Lea(lea) => { /* Nothing to do here! */ }
        Instruction::Mov(mov) => { /* Nothing to do here! */ }
        Instruction::MovSx(mov_sx) => { /* Nothing to do here! */ }
        Instruction::CMov(cmov) => { /* Nothing to do here! */ }
        Instruction::MovZx(mov_zx) => { /* Nothing to do here! */ }
        Instruction::MovAbs(movabs) => { /* Nothing to do here! */ }
        Instruction::Mul(mul) => { /* Nothing to do here! */ }
        Instruction::Or(or) => { /* Nothing to do here! */ }
        Instruction::Push(push) => { /* Nothing to do here! */ }
        Instruction::Pop(pop) => { /* Nothing to do here! */ }
        Instruction::Ret(ret) => {
            match ret.get_src() {
                Some(Operand::VirtualRegister(virt_reg)) => {
                    let phys_reg = LIR_RET_VAL_REGS[0].resize(virt_reg.size());
                    callback(virt_reg, &phys_reg);
                }
                Some(Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b)) => {
                    let phys_reg = LIR_RET_VAL_REGS[0].resize(virt_reg_a.size());
                    callback(virt_reg_a, &phys_reg);

                    let phys_reg = LIR_RET_VAL_REGS[1].resize(virt_reg_b.size());
                    callback(virt_reg_b, &phys_reg);
                }
                _ => { /* Nothing to do here! */ }
            }
        }
        Instruction::Shift(shift) => {
            if let Operand::VirtualRegister(virt_reg) = shift.get_src() {
                let phys_reg = PhysicalRegister::RCX.resize(virt_reg.size());
                callback(virt_reg, &phys_reg);
            }
        }
        Instruction::Sub(sub) => { /* Nothing to do here! */ }
        Instruction::Unreachable(unreachable) => { /* Nothing to do here! */ }
        Instruction::Xor(xor) => { /* Nothing to do here! */ }
        Instruction::AtomicFence(_) => { /* Nothing to do here! */ }
        Instruction::AtomicExchangeOr(exchange_or) => match exchange_or.get_dst() {
            Operand::VirtualRegister(virt_reg) => {
                let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                callback(virt_reg, &phys_reg);
            }
            _ => panic!(),
        },
        Instruction::AtomicExchangeAnd(exchange_and) => match exchange_and.get_dst() {
            Operand::VirtualRegister(virt_reg) => {
                let phys_reg = PhysicalRegister::RAX.resize(virt_reg.size());
                callback(virt_reg, &phys_reg);
            }
            _ => panic!(),
        },
    }
}

/// Perform serializing instruction
pub fn serialize() {
    unsafe { core::arch::x86_64::__cpuid(0x80000001) };
}
