//! Interpreter for resource-constrained environments.

use core::ffi::c_void;
use core::fmt::Display;

use alloc::collections::linked_list::LinkedList;
use llvm_ir_parser::bitcode::instructions::instruction::HasDestinationOperand;

use crate::compiler::symbol::Symbol;
use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::interpreter::operand::Operand;
use crate::jit::jit::JITRegisterState;
use crate::jit::jit::INTERPRETER_STACKS;
use crate::jit::jit::JIT;
use crate::utils::bump_allocator::BumpAllocators;

use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
use llvm_ir_parser::bitcode::instructions::alloca::Alloca as LLVMAlloca;
use llvm_ir_parser::bitcode::instructions::instruction::Instruction as LLVMInstruction;
use llvm_ir_parser::bitcode::instructions::ret::Ret as LLVMRet;
use llvm_ir_parser::bitcode::instructions::store::Store as LLVMStore;
use llvm_ir_parser::bitcode::local_variable::LocalVariableRef as LLVMLocalVariableRef;
use llvm_ir_parser::bitcode::operand::Operand as LLVMOperand;
use llvm_ir_parser::bitcode::program_counter::ProgramCounter;
use llvm_ir_parser::bitcode::program_counter::PC as LLVMPC;

/// Unique identifer for a [`Operand`] within [`InterpreterState`].
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub struct OperandID(usize);

impl Display for OperandID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "OperandID({:04x})", self.0)
    }
}

/// Function-specific state of interpreter.
#[derive(Debug)]
pub struct InterpreterState<CBs: Callbacks + 'static> {
    pc: LLVMPC,
    operands: LinkedList<(Option<LLVMLocalVariableRef>, Operand), &'static BumpAllocators<CBs>>,
}

impl<CBs: Callbacks + 'static> InterpreterState<CBs> {
    /// Register [`Operand`] for given [`LLVMLocalVariableRef`].
    pub fn register_local_variable(
        &mut self,
        local_var: LLVMLocalVariableRef,
        operand: Operand,
    ) -> OperandID {
        let id = OperandID(self.operands.len());
        self.operands.push_back((Some(local_var), operand));
        id
    }

    /// Register anonymous [`Operand`].
    pub fn create_anonymous(&mut self, operand: Operand) -> OperandID {
        let id = OperandID(self.operands.len());
        self.operands.push_back((None, operand));
        id
    }

    /// Get Operand for [`LLVMLocalVariableRef`].
    pub fn get_operand_for_local_var(&self, local_var: &LLVMLocalVariableRef) -> Option<&Operand> {
        for element in self.operands.iter() {
            if matches!(&element.0, Some(element) if element == local_var) {
                return Some(&element.1);
            }
        }
        None
    }

    /// Get Operand for [`LLVMLocalVariableRef`].
    pub fn get_operand_for_local_var_mut(
        &mut self,
        local_var: &LLVMLocalVariableRef,
    ) -> Option<&mut Operand> {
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

    let mut state = InterpreterState {
        pc: function.instructions.first().unwrap().get_pc(),
        operands: LinkedList::new_in(&INTERPRETER_STACKS),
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

        let operand = Operand::from_raw(parameter.ty.clone(), u64::try_from(*value).unwrap());
        state.register_local_variable(parameter.clone(), operand);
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
                interpret_alloca(instruction, &mut state, jit);
            }
            LLVMInstruction::Store(instruction) => {
                interpret_store(instruction, &mut state, jit);
            }
            LLVMInstruction::Load(_instruction) => todo!(),
            LLVMInstruction::Ret(instruction) => {
                *reg_state.rax_mut() = interpret_ret(instruction, &mut state, jit) as _;
                break;
            }
            LLVMInstruction::Call(_instruction) => todo!(),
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
}

fn interpret_operand<JITCBs: Callbacks, StateCBs: Callbacks, Alloc: Allocator>(
    operand: &LLVMOperand,
    state: &mut InterpreterState<StateCBs>,
    _: &JIT<JITCBs, Alloc>,
) -> Operand {
    match operand {
        LLVMOperand::Constant(constant) => match &**constant {
            LLVMConstant::Null { ty } => Operand::from_raw(ty.clone(), 0),
            LLVMConstant::Undef { ty } => Operand::from_raw(ty.clone(), 0),
            LLVMConstant::Poison { ty } => Operand::from_raw(ty.clone(), 0),
            LLVMConstant::Integer { ty, value } => Operand::from_raw(ty.clone(), *value as _),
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
        LLVMOperand::LocalVariable(local_var) => {
            state.get_operand_for_local_var(local_var).unwrap().clone()
        }
        operand => panic!("Unexpected operand: {}", operand),
    }
}

fn interpret_alloca<JITCBs: Callbacks, StateCBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMAlloca,
    state: &mut InterpreterState<StateCBs>,
    _: &JIT<JITCBs, Alloc>,
) {
    let anonymus_operand = Operand::zeroed(instruction.ty.clone());
    let anonymus_operand_id = state.create_anonymous(anonymus_operand);

    let operand = Operand::LocalPointer(anonymus_operand_id);

    let local_var = match instruction.get_destination_operand() {
        LLVMOperand::LocalVariable(local_var) => local_var,
        llvm_operand => panic!(
            "Unexpected destination operand for alloca instruction: {}",
            llvm_operand
        ),
    };

    state.register_local_variable(local_var, operand);
}

fn interpret_store<JITCBs: Callbacks, StateCBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMStore,
    state: &mut InterpreterState<StateCBs>,
    jit: &JIT<JITCBs, Alloc>,
) {
    let src_operand = interpret_operand(&instruction.src_operand, state, jit);

    match &instruction.dst_operand {
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::LocalVariable(local_variable) => {
            let dst_operand = state.get_operand_for_local_var_mut(local_variable).unwrap();
            *dst_operand = src_operand;
        }
        dst_operand => panic!(
            "Unexpected destination operand for store instruction: {}",
            dst_operand
        ),
    }
}

fn interpret_ret<JITCBs: Callbacks, StateCBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMRet,
    _: &mut InterpreterState<StateCBs>,
    _: &JIT<JITCBs, Alloc>,
) -> usize {
    match &instruction.operand {
        None => 0,
        Some(LLVMOperand::Constant(constant)) => match &**constant {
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
        Some(LLVMOperand::LocalVariable(_)) => todo!(),
        Some(LLVMOperand::GlobalVariable(_)) => todo!(),
        Some(operand) => panic!(
            "Unexpected destination operand for ret instruction: {}",
            operand
        ),
    }
}
