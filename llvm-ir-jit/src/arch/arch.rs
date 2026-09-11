//! Architecture-specific information.

use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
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

/// Registers.
pub const LIR_REGS: [crate::lowered::operand::PhysicalRegister; 14] = [
    crate::lowered::operand::PhysicalRegister::R8,
    crate::lowered::operand::PhysicalRegister::R9,
    crate::lowered::operand::PhysicalRegister::R10,
    crate::lowered::operand::PhysicalRegister::R11,
    crate::lowered::operand::PhysicalRegister::R12,
    crate::lowered::operand::PhysicalRegister::R13,
    crate::lowered::operand::PhysicalRegister::R14,
    crate::lowered::operand::PhysicalRegister::R15,
    crate::lowered::operand::PhysicalRegister::RAX,
    crate::lowered::operand::PhysicalRegister::RBX,
    crate::lowered::operand::PhysicalRegister::RCX,
    crate::lowered::operand::PhysicalRegister::RDI,
    crate::lowered::operand::PhysicalRegister::RDX,
    crate::lowered::operand::PhysicalRegister::RSI,
];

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

/// Precedence for register allocation.
pub const LIR_REGISTER_ALLOCATION_PRECEDENCE: [crate::lowered::operand::PhysicalRegister; 14] = [
    // Caller-saved Registers
    // Callee-saved Registers
    crate::lowered::operand::PhysicalRegister::RBX,
    crate::lowered::operand::PhysicalRegister::R12,
    crate::lowered::operand::PhysicalRegister::R13,
    crate::lowered::operand::PhysicalRegister::R14,
    crate::lowered::operand::PhysicalRegister::R15,
    // Used by several instructions
    crate::lowered::operand::PhysicalRegister::RAX,
    // Parameter Registers (reverse order)
    crate::lowered::operand::PhysicalRegister::R11,
    crate::lowered::operand::PhysicalRegister::R10,
    crate::lowered::operand::PhysicalRegister::R9,
    crate::lowered::operand::PhysicalRegister::R8,
    crate::lowered::operand::PhysicalRegister::RCX,
    crate::lowered::operand::PhysicalRegister::RDX,
    crate::lowered::operand::PhysicalRegister::RSI,
    crate::lowered::operand::PhysicalRegister::RDI,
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

fn register_hint<F>(operand: &Operand, hint: PhysicalRegister, callback: F, defined: bool)
where
    F: FnMut(&VirtualRegister, Option<PhysicalRegister>, bool),
{
    let mut callback = callback;

    match operand {
        Operand::VirtualRegister(virt_reg) => {
            callback(virt_reg, Some(hint), defined);
        }
        Operand::VirtualRegisterPair(_, _) => {
            panic!("Unexpected operand for register hint: {}", operand);
        }
        Operand::VirtualRegisterIndirect(_) => {
            panic!("Unexpected operand for register hint: {}", operand);
        }
        _ => { /* Nothing to do here! */ }
    };
}

fn no_register_hint<F>(operand: &Operand, callback: F, defined: bool)
where
    F: FnMut(&VirtualRegister, Option<PhysicalRegister>, bool),
{
    let mut callback = callback;

    match operand {
        Operand::VirtualRegister(virt_reg) => {
            callback(virt_reg, None, defined);
        }
        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
            callback(virt_reg_a, None, defined);
            callback(virt_reg_b, None, defined);
        }
        Operand::VirtualRegisterIndirect(virt_reg_indirect) => {
            callback(&virt_reg_indirect.virt_reg, None, false);
        }
        _ => { /* Nothing to do here! */ }
    };
}

fn no_register_hints<I, F>(instruction: &I, callback: F)
where
    I: LoweredInstruction,
    F: FnMut(&VirtualRegister, Option<PhysicalRegister>, bool),
{
    let mut callback = callback;

    instruction.for_each_input_operand(|operand| {
        no_register_hint(operand, &mut callback, false);
    });

    instruction.for_each_output_operand(|operand| {
        no_register_hint(operand, &mut callback, true);
    });
}

/// Get register hints for lowered instruction.
pub fn register_hints<F>(instruction: &Instruction, callback: F)
where
    F: FnMut(&VirtualRegister, Option<PhysicalRegister>, bool),
{
    let mut callback = callback;

    match instruction {
        Instruction::Add(add) => {
            no_register_hints(add, callback);
        }
        Instruction::And(and) => {
            no_register_hints(and, &mut callback);
        }
        Instruction::Call(call) => {
            // Process parameter registers
            for (i, operand) in call.get_parameters().take(NUM_PARAM_REGS).enumerate() {
                match operand {
                    Operand::VirtualRegister(virt_reg) => {
                        callback(virt_reg, Some(LIR_PARAM_REGS[i]), false)
                    }
                    _ => panic!("Unexpected operand {} for {}", operand, call),
                };
            }

            // Process return value
            match call.get_dst() {
                Some(Operand::VirtualRegister(virt_reg)) => {
                    register_hint(
                        &Operand::VirtualRegister(virt_reg.clone()),
                        LIR_RET_VAL_REGS[0],
                        &mut callback,
                        true,
                    );
                }
                Some(Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b)) => {
                    register_hint(
                        &Operand::VirtualRegister(virt_reg_a.clone()),
                        LIR_RET_VAL_REGS[0],
                        &mut callback,
                        true,
                    );
                    register_hint(
                        &Operand::VirtualRegister(virt_reg_b.clone()),
                        LIR_RET_VAL_REGS[1],
                        &mut callback,
                        true,
                    );
                }
                _ => { /* Nothing to do here! */ }
            };

            // Process parameter registers
            for (i, operand) in call.get_parameters().enumerate() {
                match LIR_PARAM_REGS.get(i) {
                    Some(phys_reg) => {
                        match operand {
                            Operand::VirtualRegister(virt_reg) => {
                                callback(virt_reg, Some(*phys_reg), false)
                            }
                            _ => panic!("Unexpected operand {} for {}", operand, call),
                        };
                    }
                    None => { /* First assign hinted registers, then others... */ }
                };
            }

            // Process remaining parameters
            for operand in call.get_parameters().skip(NUM_PARAM_REGS) {
                no_register_hint(operand, &mut callback, false);
            }

            // Process target
            no_register_hint(&call.get_target(), &mut callback, false);
        }
        Instruction::Cmp(cmp) => {
            no_register_hints(cmp, callback);
        }
        Instruction::AtomicExchange(atomic_exchange) => {
            no_register_hints(atomic_exchange, callback);
        }
        Instruction::AtomicFence(atomic_fence) => {
            no_register_hints(atomic_fence, callback);
        }
        Instruction::AtomicCompareExchange(atomic_cmpxchg) => {
            no_register_hint(&atomic_cmpxchg.get_src(), &mut callback, false);
            no_register_hint(&atomic_cmpxchg.get_expected(), &mut callback, false);
            no_register_hint(&atomic_cmpxchg.get_desired(), &mut callback, false);
            no_register_hint(&atomic_cmpxchg.get_success(), &mut callback, true);
            register_hint(
                &atomic_cmpxchg.get_dst(),
                PhysicalRegister::RAX,
                &mut callback,
                true,
            );
        }
        Instruction::AtomicExchangeAdd(atomic_xadd) => {
            no_register_hints(atomic_xadd, callback);
        }
        Instruction::AtomicExchangeSub(atomic_xsub) => {
            no_register_hints(atomic_xsub, callback);
        }
        Instruction::AtomicExchangeOr(atomic_xor) => {
            register_hint(
                atomic_xor.get_dst(),
                PhysicalRegister::RAX,
                &mut callback,
                true,
            );

            atomic_xor.for_each_input_operand(|operand| {
                no_register_hint(operand, &mut callback, false);
            });
        }
        Instruction::AtomicExchangeAnd(atomic_xand) => {
            register_hint(
                atomic_xand.get_dst(),
                PhysicalRegister::RAX,
                &mut callback,
                true,
            );

            atomic_xand.for_each_input_operand(|operand| {
                no_register_hint(operand, &mut callback, false);
            });
        }

        Instruction::AtomicLoad(atomic_load) => {
            no_register_hints(atomic_load, callback);
        }
        Instruction::AtomicStore(atomic_store) => {
            no_register_hints(atomic_store, callback);
        }
        Instruction::UDiv(div) => {
            // quotient:remainder = divisor / dividend
            //     %rax:%rdx      =    %rax      <reg>
            //
            //     %rdx:-         =    %rax      <reg>
            //        -:%rdx      =    %rax      <reg>
            //
            // Division:          Remainder
            // push %rax          push %rax
            // xor %rdx, %rdx     xor %rdx, %rdx
            // udiv <reg>         udiv <reg>
            // mov %rax, %rdx     %pop %rax
            // pop %rax
            register_hint(
                div.get_divisor(),
                PhysicalRegister::RAX,
                &mut callback,
                false,
            );

            if let Some(quotient) = div.get_quotient() {
                register_hint(quotient, PhysicalRegister::RDX, &mut callback, true);
            }

            if let Some(remainder) = div.get_remainder() {
                register_hint(remainder, PhysicalRegister::RDX, &mut callback, true);
            }

            no_register_hint(div.get_dividend(), &mut callback, false);
        }
        Instruction::SDiv(div) => {
            // quotient:remainder = divisor / dividend
            //     %rax:%rdx      =    %rax      <reg>
            //
            //     %rdx:-         =    %rax      <reg>
            //        -:%rdx      =    %rax      <reg>
            //
            // Division:          Remainder
            // push %rax          push %rax
            // cwd/cdq/cqo        cwd/cdq/cqo
            // idiv <reg>         idiv <reg>
            // mov %rax, %rdx     %pop %rax
            // pop %rax
            register_hint(
                div.get_divisor(),
                PhysicalRegister::RAX,
                &mut callback,
                false,
            );
            if let Some(quotient) = div.get_quotient() {
                register_hint(quotient, PhysicalRegister::RDX, &mut callback, true);
            }

            if let Some(remainder) = div.get_remainder() {
                register_hint(remainder, PhysicalRegister::RDX, &mut callback, true);
            }

            no_register_hint(div.get_dividend(), &mut callback, false);
        }
        Instruction::Jmp(jmp) => {
            no_register_hints(jmp, callback);
        }
        Instruction::Lea(lea) => {
            no_register_hints(lea, callback);
        }
        Instruction::Mov(mov) => {
            no_register_hints(mov, callback);
        }
        Instruction::MovSx(movsx) => {
            no_register_hints(movsx, callback);
        }
        Instruction::CMov(cmov) => {
            no_register_hints(cmov, callback);
        }
        Instruction::MovZx(movzx) => {
            no_register_hints(movzx, callback);
        }
        Instruction::MovAbs(_) => todo!(),
        Instruction::Mul(mul) => {
            no_register_hints(mul, &mut callback);
        }
        Instruction::Or(or) => {
            no_register_hints(or, callback);
        }
        Instruction::Push(push) => {
            no_register_hints(push, &mut callback);
        }
        Instruction::Pop(pop) => {
            no_register_hints(pop, &mut callback);
        }
        Instruction::Ret(ret) => {
            no_register_hints(ret, callback);
        }
        Instruction::Shift(shift) => {
            register_hint(
                shift.get_right_src(),
                PhysicalRegister::RCX,
                &mut callback,
                false,
            );

            no_register_hint(shift.get_dst(), &mut callback, true);

            no_register_hint(shift.get_left_src(), &mut callback, false);
        }
        Instruction::Sub(sub) => {
            no_register_hints(sub, &mut callback);
        }
        Instruction::Unreachable(unreachable) => {
            no_register_hints(unreachable, &mut callback);
        }
        Instruction::Xor(xor) => {
            no_register_hints(xor, &mut callback);
        }
    }
}

/// Perform serializing instruction
pub fn serialize() {
    core::arch::x86_64::__cpuid(0x80000001);
}
