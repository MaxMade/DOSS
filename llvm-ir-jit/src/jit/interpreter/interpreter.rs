//! Interpreter for resource-constrained environments.

use core::ffi::c_void;
use core::fmt::Display;

use alloc::collections::linked_list::LinkedList;
use alloc::vec::Vec;

use crate::compiler::symbol::Symbol;
use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JITRegisterState;
use crate::jit::jit::JIT;
use crate::utils::bump_allocator::BumpAllocator;

use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
use llvm_ir_parser::bitcode::instructions::alloca::Alloca as LLVMAlloca;
use llvm_ir_parser::bitcode::instructions::call::Call as LLVMCall;
use llvm_ir_parser::bitcode::instructions::instruction::Instruction as LLVMInstruction;
use llvm_ir_parser::bitcode::instructions::ret::Ret as LLVMRet;
use llvm_ir_parser::bitcode::instructions::store::Store as LLVMStore;
use llvm_ir_parser::bitcode::local_variable::LocalVariableRef as LLVMLocalVariableRef;
use llvm_ir_parser::bitcode::operand::Operand as LLVMOperand;
use llvm_ir_parser::bitcode::program_counter::ProgramCounter;
use llvm_ir_parser::bitcode::program_counter::PC as LLVMPC;
use llvm_ir_parser::bitcode::r#type::Type as LLVMType;

type Value = u64;

/// Operand representation used by interpreter.
#[derive(Debug)]
struct Operand<'a, 'b>(Vec<u8, &'a BumpAllocator<'b>>);

impl<'a, 'b> Operand<'a, 'b> {
    /// Create uninitialized [`Operand`].
    const fn new(allocator: &'a BumpAllocator<'b>) -> Self {
        Self(Vec::new_in(allocator))
    }

    /// Assign a raw `value` to an [`Operand`].
    fn write_raw(&mut self, ty: &LLVMType, value: Value) {
        if self.0.len() != 0 && self.0.len() != ty.size() {
            panic!("Unable to modify size of operand!");
        }

        match ty {
            LLVMType::Void => todo!(),
            LLVMType::Float => todo!(),
            LLVMType::Double => todo!(),
            LLVMType::Label => todo!(),
            LLVMType::Opaque { .. } => todo!(),
            LLVMType::Integer { width } if *width == 8 => {
                self.0.resize(1, 0);
                self.0[0] = value as _;
            }
            LLVMType::Integer { width } if *width == 16 => {
                let value = value as u16;
                self.0.resize(core::mem::size_of_val(&value), 0);
                self.0[0..].copy_from_slice(value.to_ne_bytes().as_slice());
            }
            LLVMType::Integer { width } if *width == 32 => {
                let value = value as u32;
                self.0.resize(core::mem::size_of_val(&value), 0);
                self.0[0..].copy_from_slice(value.to_ne_bytes().as_slice());
            }
            LLVMType::Integer { width } if *width == 64 => {
                let value = value as Value;
                self.0.resize(core::mem::size_of_val(&value), 0);
                self.0[0..].copy_from_slice(value.to_ne_bytes().as_slice());
            }
            LLVMType::Array { .. } => todo!(),
            LLVMType::Struct { .. } => todo!(),
            LLVMType::Function { .. } => todo!(),
            LLVMType::Pointer { .. } | LLVMType::OpaquePointer { .. } => {
                let value = value as Value;
                self.0.resize(core::mem::size_of_val(&value), 0);
                self.0[0..].copy_from_slice(value.to_ne_bytes().as_slice());
            }
            _ => panic!("Unexpected operand type: {}", ty),
        }
    }

    /// Read raw value from [`Operand`].
    fn read_raw(&self, ty: &LLVMType) -> Value {
        match ty {
            LLVMType::Void => todo!(),
            LLVMType::Float => todo!(),
            LLVMType::Double => todo!(),
            LLVMType::Label => todo!(),
            LLVMType::Opaque { .. } => todo!(),
            LLVMType::Integer { width } if *width == 8 => {
                let mut bytes = [0; 1];
                bytes.copy_from_slice(&self.0[..]);
                u8::from_ne_bytes(bytes) as _
            }
            LLVMType::Integer { width } if *width == 16 => {
                let mut bytes = [0; 2];
                bytes.copy_from_slice(&self.0[..]);
                u16::from_ne_bytes(bytes) as _
            }
            LLVMType::Integer { width } if *width == 32 => {
                let mut bytes = [0; 4];
                bytes.copy_from_slice(&self.0[..]);
                u32::from_ne_bytes(bytes) as _
            }
            LLVMType::Integer { width } if *width == 32 => {
                let mut bytes = [0; 8];
                bytes.copy_from_slice(&self.0[..]);
                u64::from_ne_bytes(bytes) as _
            }
            LLVMType::Pointer { .. } => todo!(),
            LLVMType::Array { .. } => todo!(),
            LLVMType::Metadata => todo!(),
            LLVMType::Struct { .. } => todo!(),
            LLVMType::Function { .. } | LLVMType::OpaquePointer { .. } => {
                let mut bytes = [0; 8];
                bytes.copy_from_slice(&self.0[..]);
                u64::from_ne_bytes(bytes) as _
            }
            _ => panic!("Unexpected operand type: {}", ty),
        }
    }

    /// Zero an [`Operand`].
    fn zeroed(&mut self, ty: &LLVMType) {
        self.write_raw(ty, 0);
    }

    /// Get underlying pointer of [`Operand`].
    fn as_ptr(&self) -> *const c_void {
        if self.0.len() == 0 {
            panic!("Unable to determine address of uninitialized operand!");
        }

        self.0.as_ptr().cast()
    }
}

impl<'a, 'b> Display for Operand<'a, 'b> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:x?}", self.0)
    }
}

/// Function-specific state of interpreter.
#[derive(Debug)]
pub struct InterpreterState<'a, 'b> {
    pc: LLVMPC,
    operands: LinkedList<(Option<LLVMLocalVariableRef>, Operand<'a, 'b>), &'a BumpAllocator<'b>>,
}

impl<'a, 'b> InterpreterState<'a, 'b> {
    /// Register [`Operand`] for given [`LLVMLocalVariableRef`].
    fn register_local_variable(
        &mut self,
        local_var: &LLVMLocalVariableRef,
        operand: Operand<'a, 'b>,
    ) {
        self.operands.push_back((Some(local_var.clone()), operand));
    }

    /// Register anonymous [`Operand`].
    fn register_anonymous(&mut self, operand: Operand<'a, 'b>) {
        self.operands.push_back((None, operand));
    }

    /// Get Operand for [`LLVMLocalVariableRef`].
    fn get_operand_for_local_var(
        &self,
        local_var: &LLVMLocalVariableRef,
    ) -> Option<&Operand<'a, 'b>> {
        for element in self.operands.iter() {
            if matches!(&element.0, Some(element) if element == local_var) {
                return Some(&element.1);
            }
        }
        None
    }

    /// Get Operand for [`LLVMLocalVariableRef`].
    fn get_operand_for_local_var_mut(
        &mut self,
        local_var: &LLVMLocalVariableRef,
    ) -> Option<&mut Operand<'a, 'b>> {
        for element in self.operands.iter_mut() {
            if matches!(&element.0, Some(element) if element == local_var) {
                return Some(&mut element.1);
            }
        }
        None
    }
}

/// Interpret the function associated with `symbol`.
pub fn interpret<CBs: Callbacks, Alloc: Allocator>(
    symbol: &Symbol,
    jit: &JIT<CBs, Alloc>,
    reg_state: &mut JITRegisterState,
    param_save_space: *mut c_void,
) {
    let _ = param_save_space;

    let function = jit
        .compiler()
        .bitcode
        .functions
        .iter()
        .find(|function| function.identifier == symbol.identifier())
        .unwrap();

    let stack = jit.stack();
    let remaining = stack.remaining();
    let allocator = stack.produce().unwrap();
    let mut state = InterpreterState {
        pc: function.instructions.first().unwrap().get_pc(),
        operands: LinkedList::new_in(&allocator),
    };

    // Step 1: Prepare parameters
    for (i, parameter) in function.parameters.iter().enumerate() {
        let value = match i {
            0 => reg_state.rdi(),
            1 => reg_state.rsi(),
            2 => reg_state.rdx(),
            3 => reg_state.rcx(),
            4 => reg_state.r8(),
            5 => reg_state.r9(),
            _ => todo!(),
        };

        let mut operand = Operand::new(&allocator);
        operand.write_raw(&parameter.ty, Value::try_from(*value).unwrap());
        state.register_local_variable(parameter, operand);
    }

    // Step 2: Interpret next instruction
    let min_pc = function.instructions.first().unwrap().get_pc();
    let max_pc = function.instructions.last().unwrap().get_pc();
    loop {
        assert!(min_pc <= state.pc && state.pc <= max_pc);
        let idx = state.pc - min_pc;

        let instruction = &function.instructions[idx];
        log::debug!("Interpreting {}", instruction);

        match &**instruction {
            LLVMInstruction::Alloca(instruction) => {
                interpret_alloca(instruction, &mut state, &allocator, jit);
            }
            LLVMInstruction::Store(instruction) => {
                interpret_store(instruction, &mut state, &allocator, jit);
            }
            LLVMInstruction::Load(_instruction) => todo!(),
            LLVMInstruction::Ret(instruction) => {
                *reg_state.rax_mut() = interpret_ret(instruction, &mut state, &allocator, jit);
                break;
            }
            LLVMInstruction::Call(instruction) => {
                interpret_call(instruction, &mut state, &allocator, jit);
            }
            LLVMInstruction::ICmp(_instruction) => todo!(),
            LLVMInstruction::Br(_instruction) => todo!(),
            LLVMInstruction::BinOp(_instruction) => todo!(),
            LLVMInstruction::CastOp(_instruction) => todo!(),
            LLVMInstruction::Gep(_instruction) => todo!(),
            LLVMInstruction::Phi(_instruction) => todo!(),
            LLVMInstruction::Switch(_instruction) => todo!(),
            LLVMInstruction::Unreachable(_instruction) => todo!(),
            LLVMInstruction::Select(_instruction) => todo!(),
            LLVMInstruction::ExtractValue(_instruction) => todo!(),
            LLVMInstruction::CompareExchange(_instruction) => todo!(),
            LLVMInstruction::AtomicFence(_instruction) => todo!(),
            LLVMInstruction::AtomicRMW(_instruction) => todo!(),
            LLVMInstruction::AtomicLoad(_instruction) => todo!(),
            LLVMInstruction::AtomicStore(_instruction) => todo!(),
        }

        state.pc += 1;
    }

    drop(state);
    drop(allocator);
    assert!(stack.remaining() == remaining);
}

fn interpret_operand<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    operand: &LLVMOperand,
    state: &mut InterpreterState<'a, 'b>,
    _: &'a BumpAllocator<'b>,
    _: &JIT<CBs, Alloc>,
) -> Value {
    let ret = match operand {
        LLVMOperand::Constant(constant) => match &**constant {
            LLVMConstant::Null { .. } => 0,
            LLVMConstant::Undef { .. } => 0,
            LLVMConstant::Poison { .. } => 0,
            LLVMConstant::Integer { value, .. } => *value as _,
            LLVMConstant::Float { .. } => todo!(),
            LLVMConstant::Aggregate { .. } => todo!(),
            LLVMConstant::String { .. } => todo!(),
            LLVMConstant::CeBinop { .. } => todo!(),
            LLVMConstant::CeCast { .. } => todo!(),
            LLVMConstant::CeGep { .. } => todo!(),
            LLVMConstant::CeInboundsGep { .. } => todo!(),
            LLVMConstant::Data { .. } => todo!(),
            LLVMConstant::Inlineasm { .. } => todo!(),
        },
        LLVMOperand::Function(_) => todo!(),
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::LocalVariable(local_variable) => {
            let operand = state.get_operand_for_local_var(local_variable).unwrap();
            operand.read_raw(&local_variable.ty)
        }
        LLVMOperand::Metadata(_) => todo!(),
    };

    if operand.size() > core::mem::size_of_val(&ret) {
        panic!("Unable to operand to raw value: {}", operand);
    }

    ret
}

fn interpret_alloca<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMAlloca,
    state: &mut InterpreterState<'a, 'b>,
    allocator: &'a BumpAllocator<'b>,
    _: &JIT<CBs, Alloc>,
) {
    let mut anonymus_operand = Operand::new(allocator);
    anonymus_operand.zeroed(&instruction.ty);
    let ptr = anonymus_operand.as_ptr();
    state.register_anonymous(anonymus_operand);

    let local_var = match &instruction.dst_operand {
        LLVMOperand::LocalVariable(local_var) => local_var,
        llvm_operand => panic!(
            "Unexpected destination operand for alloca instruction: {}",
            llvm_operand
        ),
    };

    let mut dst_operand = Operand::new(allocator);
    dst_operand.write_raw(&local_var.ty, ptr as _);
    state.register_local_variable(local_var, dst_operand);
}

fn interpret_store<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMStore,
    state: &mut InterpreterState<'a, 'b>,
    allocator: &'a BumpAllocator<'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let value = interpret_operand(&instruction.src_operand, state, allocator, jit);

    match &instruction.dst_operand {
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::LocalVariable(local_variable) => {
            let dst_operand = state.get_operand_for_local_var_mut(local_variable).unwrap();
            dst_operand.write_raw(&local_variable.ty, value);
        }
        dst_operand => panic!(
            "Unexpected destination operand for store instruction: {}",
            dst_operand
        ),
    }
}

fn interpret_ret<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMRet,
    state: &mut InterpreterState<'a, 'b>,
    allocator: &'a BumpAllocator<'b>,
    jit: &JIT<CBs, Alloc>,
) -> Value {
    match &instruction.operand {
        None => 0,
        Some(operand) => interpret_operand(operand, state, allocator, jit),
    }
}

fn interpret_call<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMCall,
    _: &mut InterpreterState<'a, 'b>,
    _: &'a BumpAllocator<'b>,
    _: &JIT<CBs, Alloc>,
) {
    match &instruction.func {
        LLVMOperand::Constant(_) => todo!(),
        LLVMOperand::Function(function) => {
            let function = function.upgrade().unwrap();

            // Early out: ignore debugging intrinsics
            if function.identifier.starts_with("llvm.dbg") {
                return;
            }

            todo!();
        }
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::LocalVariable(_) => todo!(),
        LLVMOperand::Metadata(_) => todo!(),
    }
}
