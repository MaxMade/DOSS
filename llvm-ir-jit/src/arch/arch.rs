//! Architecture-specific information.

#![allow(unused)]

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
pub const NUM_PARAM_REGS: usize = INSTRUCTION_PARAM_REGS.len();

/// Stack pointer register.
pub const INSTRUCTION_STACK_POINTER: crate::instructions::operand::PhysicalRegister =
    crate::instructions::operand::PhysicalRegister::RSP;

/// Registers used for returning values from a function call.
pub const INSTRUCTION_RET_VAL_REGS: [crate::instructions::operand::PhysicalRegister; 2] = [
    crate::instructions::operand::PhysicalRegister::RAX,
    crate::instructions::operand::PhysicalRegister::RDX,
];

/// Registers used for passing parameters to a function call.
pub const INSTRUCTION_PARAM_REGS: [crate::instructions::operand::PhysicalRegister; 6] = [
    crate::instructions::operand::PhysicalRegister::RDI,
    crate::instructions::operand::PhysicalRegister::RSI,
    crate::instructions::operand::PhysicalRegister::RDX,
    crate::instructions::operand::PhysicalRegister::RCX,
    crate::instructions::operand::PhysicalRegister::R8,
    crate::instructions::operand::PhysicalRegister::R9,
];

/// Registers saved by caller (if further needed).
pub const INSTRUCTION_CALLER_SAVED_REGS: [crate::instructions::operand::PhysicalRegister; 9] = [
    crate::instructions::operand::PhysicalRegister::RAX,
    crate::instructions::operand::PhysicalRegister::RDI,
    crate::instructions::operand::PhysicalRegister::RSI,
    crate::instructions::operand::PhysicalRegister::RDX,
    crate::instructions::operand::PhysicalRegister::RCX,
    crate::instructions::operand::PhysicalRegister::R8,
    crate::instructions::operand::PhysicalRegister::R9,
    crate::instructions::operand::PhysicalRegister::R10,
    crate::instructions::operand::PhysicalRegister::R11,
];

/// Registers saved by callee (if further needed).
pub const INSTRUCTION_CALLEE_SAVED_REGS: [crate::instructions::operand::PhysicalRegister; 5] = [
    crate::instructions::operand::PhysicalRegister::RBX,
    crate::instructions::operand::PhysicalRegister::R12,
    crate::instructions::operand::PhysicalRegister::R13,
    crate::instructions::operand::PhysicalRegister::R14,
    crate::instructions::operand::PhysicalRegister::R15,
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
