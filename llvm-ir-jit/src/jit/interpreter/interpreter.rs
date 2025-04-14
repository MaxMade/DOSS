//! Interpreter for resource-constrained environments.

use core::ffi::c_void;
use core::fmt::Display;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::linked_list::LinkedList;
use alloc::vec::Vec;
use llvm_ir_parser::bitcode::r#type::Typed;

use crate::compiler::symbol::Symbol;
use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JITRegisterState;
use crate::jit::jit::JIT;
use crate::utils::bump_allocator::BumpAllocator;
use crate::utils::bump_allocator::BumpAllocatorToken;

use llvm_ir_parser::bitcode::basic_block::BasicBlockID as LLVMBasicBlockID;
use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
use llvm_ir_parser::bitcode::instructions::alloca::Alloca as LLVMAlloca;
use llvm_ir_parser::bitcode::instructions::bin_op::BinOp as LLVMBinOp;
use llvm_ir_parser::bitcode::instructions::br::Br as LLVMBr;
use llvm_ir_parser::bitcode::instructions::call::Call as LLVMCall;
use llvm_ir_parser::bitcode::instructions::cast_op::CastOp as LLVMCastOp;
use llvm_ir_parser::bitcode::instructions::gep::Gep as LLVMGep;
use llvm_ir_parser::bitcode::instructions::icmp::ICmp as LLVMICmp;
use llvm_ir_parser::bitcode::instructions::instruction::Instruction as LLVMInstruction;
use llvm_ir_parser::bitcode::instructions::load::Load as LLVMLoad;
use llvm_ir_parser::bitcode::instructions::phi::Phi as LLVMPhi;
use llvm_ir_parser::bitcode::instructions::ret::Ret as LLVMRet;
use llvm_ir_parser::bitcode::instructions::select::Select as LLVMSelect;
use llvm_ir_parser::bitcode::instructions::store::Store as LLVMStore;
use llvm_ir_parser::bitcode::instructions::switch::Switch as LLVMSwitch;
use llvm_ir_parser::bitcode::local_variable::LocalVariableRef as LLVMLocalVariableRef;
use llvm_ir_parser::bitcode::operand::Operand as LLVMOperand;
use llvm_ir_parser::bitcode::program_counter::ProgramCounter;
use llvm_ir_parser::bitcode::program_counter::PC as LLVMPC;
use llvm_ir_parser::bitcode::r#type::Type as LLVMType;

type UnsignedValue = u64;
type SignedValue = i64;

/// Operand representation used by interpreter.
#[derive(Debug)]
struct Operand<'a, 'b>(Vec<u8, &'a BumpAllocator<'b>>);

impl<'a, 'b> Operand<'a, 'b> {
    /// Create uninitialized [`Operand`].
    const fn new(allocator: &'a BumpAllocator<'b>) -> Self {
        Self(Vec::new_in(allocator))
    }

    /// Assign a raw `value` to an [`Operand`].
    fn write_raw_unsigned(&mut self, ty: &LLVMType, value: UnsignedValue) {
        if self.0.len() != 0 && self.0.len() != ty.size() {
            panic!("Unable to modify size of operand!");
        }

        match ty {
            LLVMType::Void => todo!(),
            LLVMType::Float => todo!(),
            LLVMType::Double => todo!(),
            LLVMType::Label => todo!(),
            LLVMType::Opaque { .. } => todo!(),
            LLVMType::Integer { width } if *width == 1 || *width == 8 => {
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
                let value = value as u64;
                self.0.resize(core::mem::size_of_val(&value), 0);
                self.0[0..].copy_from_slice(value.to_ne_bytes().as_slice());
            }
            LLVMType::Array { .. } => {
                self.0.resize(ty.size(), 0);
                if value != 0 {
                    panic!("Unable to initialze operand of type {} with {}", ty, value);
                }
            }
            LLVMType::Struct { .. } => {
                self.0.resize(ty.size(), 0);
                if value != 0 {
                    panic!("Unable to initialze operand of type {} with {}", ty, value);
                }
            }
            LLVMType::Function { .. } => todo!(),
            LLVMType::Pointer { .. } | LLVMType::OpaquePointer { .. } => {
                let value = value as UnsignedValue;
                self.0.resize(core::mem::size_of_val(&value), 0);
                self.0[0..].copy_from_slice(value.to_ne_bytes().as_slice());
            }
            _ => panic!("Unexpected operand type: {}", ty),
        }
    }

    /// Read unsigned raw value from [`Operand`].
    fn read_raw_unsigned(&self, ty: &LLVMType) -> UnsignedValue {
        match ty {
            LLVMType::Void => todo!(),
            LLVMType::Float => todo!(),
            LLVMType::Double => todo!(),
            LLVMType::Label => todo!(),
            LLVMType::Opaque { .. } => todo!(),
            LLVMType::Integer { width } if *width == 1 || *width == 8 => {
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
            LLVMType::Integer { width } if *width == 64 => {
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
        self.write_raw_unsigned(ty, 0);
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
    prev_bb: Option<LLVMBasicBlockID>,
    curr_bb: Option<LLVMBasicBlockID>,
    next_bb: Option<LLVMBasicBlockID>,
    allocator: &'a BumpAllocator<'b>,
    operands: BTreeMap<LLVMLocalVariableRef, Operand<'a, 'b>, &'a BumpAllocator<'b>>,
    anonymous_operands: LinkedList<Operand<'a, 'b>, &'a BumpAllocator<'b>>,
}

impl<'a, 'b> InterpreterState<'a, 'b> {
    /// Access [`Operand`] for given [`LLVMLocalVariableRef`].
    fn access_local_variable<R, F: Fn(&mut Operand) -> R>(
        &mut self,
        local_var: &LLVMLocalVariableRef,
        f: F,
    ) -> R {
        if let Some(operand) = self.operands.get_mut(local_var) {
            return f(operand);
        }

        let mut operand = Operand::new(self.allocator);
        let result = f(&mut operand);
        self.operands.insert(local_var.clone(), operand);
        result
    }

    /// Register anonymous [`Operand`].
    fn register_anonymous(&mut self, operand: Operand<'a, 'b>) {
        self.anonymous_operands.push_back(operand);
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

    // # Safety
    //
    // Per invocation of `interpret`, only a single token must exists. `BumpAllocatorToken::create`
    // is nowhere else used.
    let token = unsafe { BumpAllocatorToken::create() };

    // XXX: Handle llvm.memcpy.* seperately
    if symbol.identifier().starts_with("llvm.memcpy") {
        let dst = *reg_state.rdi() as *mut u8;
        let src = *reg_state.rsi() as *const u8;
        let len = *reg_state.rdx() as u32;

        unsafe {
            let dst = core::slice::from_raw_parts_mut(dst, len as _);
            let src = core::slice::from_raw_parts(src, len as _);
            dst.copy_from_slice(src);
        }

        return;

    // XXX: Handle llvm.memcpy.* seperately
    } else if symbol.identifier().starts_with("llvm.memset") {
        let dst = *reg_state.rdi() as *mut u8;
        let value = *reg_state.rsi() as u8;
        let len = *reg_state.rdx() as u32;

        unsafe {
            let dst = core::slice::from_raw_parts_mut(dst, len as _);
            dst.fill(value);
        }

        return;
    }

    let function = jit
        .compiler()
        .bitcode
        .functions
        .iter()
        .find(|function| function.identifier == symbol.identifier())
        .unwrap();

    let stack = jit.stack();
    let remaining = stack.remaining();
    let allocator = stack.produce(token).unwrap();
    let mut state = InterpreterState {
        pc: function.instructions.first().unwrap().get_pc(),
        prev_bb: None,
        curr_bb: Some(function.basic_blocks.first().unwrap().get_id()),
        next_bb: None,
        allocator: &allocator,
        operands: BTreeMap::new_in(&allocator),
        anonymous_operands: LinkedList::new_in(&allocator),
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

        state.access_local_variable(parameter, |operand| {
            operand.write_raw_unsigned(&parameter.ty, UnsignedValue::try_from(*value).unwrap());
        });
    }

    // Step 2: Interpret next instruction
    let min_pc = function.instructions.first().unwrap().get_pc();
    let max_pc = function.instructions.last().unwrap().get_pc();
    loop {
        // Update basic block ID
        if let Some(next_bb) = state.next_bb.take() {
            state.prev_bb = state.curr_bb;
            state.curr_bb = Some(next_bb);
        }

        // Fetch next instruction
        assert!(min_pc <= state.pc && state.pc <= max_pc);
        let idx = state.pc - min_pc;

        let instruction = &function.instructions[idx];
        log::debug!("Interpreting {}", instruction);

        // Interpret next instruction
        match &**instruction {
            LLVMInstruction::Alloca(instruction) => {
                interpret_alloca(instruction, &mut state, jit);
            }
            LLVMInstruction::Store(instruction) => {
                interpret_store(instruction, &mut state, jit);
            }
            LLVMInstruction::Load(instruction) => {
                interpret_load(instruction, &mut state, jit);
            }
            LLVMInstruction::Ret(instruction) => {
                *reg_state.rax_mut() = interpret_ret(instruction, &mut state, jit);
                break;
            }
            LLVMInstruction::Call(instruction) => {
                interpret_call(instruction, &mut state, jit);
            }
            LLVMInstruction::ICmp(instruction) => {
                interpret_icmp(instruction, &mut state, jit);
            }
            LLVMInstruction::Br(instruction) => {
                interpret_br(instruction, &mut state, jit);
                continue;
            }
            LLVMInstruction::BinOp(instruction) => {
                interpret_binop(instruction, &mut state, jit);
            }
            LLVMInstruction::CastOp(instruction) => {
                interpret_castop(instruction, &mut state, jit);
            }
            LLVMInstruction::Gep(instruction) => {
                interpret_getelemntptr(instruction, &mut state, jit);
            }
            LLVMInstruction::Phi(instruction) => {
                log::warn!("Ignoring parallel semantic of PHI functions");
                interpret_phi(instruction, &mut state, jit);
            }
            LLVMInstruction::Switch(instruction) => {
                interpret_switch(instruction, &mut state, jit);
                continue;
            }
            LLVMInstruction::Unreachable(_instruction) => todo!(),
            LLVMInstruction::Select(instruction) => {
                interpret_select(instruction, &mut state, jit);
            }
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

fn interpret_operand_read<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    operand: &LLVMOperand,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) -> UnsignedValue {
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
            LLVMConstant::CeCast {
                opcode, operand, ..
            } => {
                match opcode {
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::Trunc => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::ZExt => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::SExt => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::FpToUi => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::FpToSi => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::UiToFp => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::SiToFp => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::FpTrunc => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::FpExt => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::PtrToInt => {
                        // Nothing to do here: every value will be implicited truncated upon writing (if
                        // necessary)!
                        interpret_operand_read(operand, state, jit)
                    }
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::IntToPtr => {
                        // Nothing to do here!
                        interpret_operand_read(operand, state, jit)
                    }
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::BitCast => todo!(),
                    llvm_ir_parser::parser::codes::opcode::CastOpcode::AddrspaceCast => todo!(),
                }
            }
            LLVMConstant::CeGep {
                base_ty,
                src_operand,
                offsets,
                ..
            } => getelementptr_helper(src_operand, &offsets, base_ty, state, jit),
            LLVMConstant::CeInboundsGep {
                base_ty,
                src_operand,
                offsets,
                ..
            } => getelementptr_helper(src_operand, &offsets, base_ty, state, jit),
            LLVMConstant::Data { .. } => todo!(),
            LLVMConstant::Inlineasm { .. } => todo!(),
        },
        LLVMOperand::Function(function) => {
            let function = function.upgrade().unwrap();
            return jit.address(&function.identifier).unwrap().as_ptr() as _;
        }
        LLVMOperand::GlobalVariable(global_variable) => {
            return jit.address(&global_variable.identifier).unwrap().as_ptr() as _;
        }
        LLVMOperand::LocalVariable(local_variable) => state
            .access_local_variable(local_variable, |operand| {
                operand.read_raw_unsigned(&local_variable.ty)
            }),
        LLVMOperand::Metadata(_) => todo!(),
    };

    if operand.size() > core::mem::size_of_val(&ret) {
        panic!("Unable to operand to raw value: {}", operand);
    }

    ret
}

fn interpret_operand_write<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    operand: &LLVMOperand,
    value: UnsignedValue,
    state: &mut InterpreterState<'a, 'b>,
    _: &JIT<CBs, Alloc>,
) {
    match operand {
        LLVMOperand::LocalVariable(local_var) => {
            state.access_local_variable(local_var, |operand| {
                operand.write_raw_unsigned(&local_var.ty, value as _);
            });
        }
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::Constant(_) => todo!(),
        LLVMOperand::Function(_) => todo!(),
        LLVMOperand::Metadata(_) => todo!(),
    }
}

fn signed(value: UnsignedValue, ty: &LLVMType) -> SignedValue {
    let mut width = ty.size() as UnsignedValue;
    width *= u8::BITS as UnsignedValue;

    let signed = (value & 1 << (width - 1)) != 0;

    match signed {
        true => (value | !((1 << width) - 1)) as SignedValue,
        false => (value & ((1 << width) - 1)) as SignedValue,
    }
}

fn getelementptr_helper<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    operand: &LLVMOperand,
    offsets: &[LLVMOperand],
    base_ty: &LLVMType,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) -> UnsignedValue {
    let mut ptr = interpret_operand_read(operand, state, jit) as *const c_void;

    let mut offsets = &offsets[..];

    // Calculate initial type
    let mut ty = match &*operand.typed() {
        LLVMType::Pointer { .. } | LLVMType::OpaquePointer { .. } => {
            let offset = interpret_operand_read(&offsets[0], state, jit);
            offsets = &offsets[1..];
            ptr = unsafe { ptr.byte_add(offset as usize * base_ty.size()) };
            base_ty
        }
        _ => base_ty,
    };

    for offset in offsets.iter() {
        let offset = interpret_operand_read(offset, state, jit);

        ty = match &*ty {
            LLVMType::Void => todo!(),
            LLVMType::Float => todo!(),
            LLVMType::Double => todo!(),
            LLVMType::Label => todo!(),
            LLVMType::Opaque { .. } => todo!(),
            LLVMType::Integer { .. } => todo!(),
            LLVMType::Pointer { .. } | LLVMType::OpaquePointer { .. } => todo!(),
            LLVMType::Array { len, ty } => {
                assert!(offset < *len as _);

                ptr = unsafe { ptr.byte_add(offset as usize * ty.size()) };
                ty
            }
            LLVMType::Metadata => todo!(),
            LLVMType::Struct { packed, tys, .. } => {
                let mut next_ty = ty;

                let struct_size = ty.size();
                let struct_alignment = ty.alignment();

                // Skip preceeding struct members
                let mut displacement = 0;
                for i in 0..=offset {
                    // Update ty
                    next_ty = &tys[i as usize];

                    // Only update ty, not displacement
                    if i == offset {
                        break;
                    }

                    let size = next_ty.size();
                    let alignment = next_ty.alignment();

                    if !packed {
                        // Meet required alignment
                        assert!(alignment <= struct_alignment);
                        displacement = (displacement + alignment - 1) & !(alignment - 1);
                    }

                    // Skip member
                    displacement += size;
                }

                // Consider alignment of current member
                let size = tys[offset as usize].size();
                let alignment = tys[offset as usize].alignment();
                if !packed {
                    // Meet required alignment
                    assert!(alignment <= struct_alignment);
                    displacement = (displacement + alignment - 1) & !(alignment - 1);
                }
                assert!(displacement + size <= struct_size);

                ptr = unsafe { ptr.byte_add(displacement) };

                next_ty
            }
            LLVMType::Function { .. } => todo!(),
        };
    }

    ptr as UnsignedValue
}

fn interpret_alloca<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMAlloca,
    state: &mut InterpreterState<'a, 'b>,
    _: &JIT<CBs, Alloc>,
) {
    let mut anonymus_operand = Operand::new(state.allocator);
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

    state.access_local_variable(local_var, |operand| {
        operand.write_raw_unsigned(&local_var.ty, ptr as _);
    });
}

fn interpret_load<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMLoad,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let ptr = interpret_operand_read(&instruction.src_operand, state, jit) as *const c_void;

    let value = match instruction.dst_operand.size() {
        1 => unsafe { ptr.cast::<u8>().read() as UnsignedValue },
        2 => unsafe { ptr.cast::<u16>().read() as UnsignedValue },
        4 => unsafe { ptr.cast::<u32>().read() as UnsignedValue },
        8 => unsafe { ptr.cast::<u64>().read() as UnsignedValue },
        size => panic!("Unexpected operand size for load: {}", size),
    };

    match &instruction.dst_operand {
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::LocalVariable(local_var) => {
            state.access_local_variable(local_var, |operand| {
                operand.write_raw_unsigned(&local_var.ty, value);
            });
        }
        dst_operand => panic!(
            "Unexpected destination operand for store instruction: {}",
            dst_operand
        ),
    }
}

fn interpret_store<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMStore,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let value = interpret_operand_read(&instruction.src_operand, state, jit);

    let ptr = match &instruction.dst_operand {
        LLVMOperand::GlobalVariable(global_variable) => {
            jit.address(&global_variable.identifier).unwrap().as_ptr() as _
        }
        LLVMOperand::LocalVariable(local_var) => state
            .access_local_variable(local_var, |operand| {
                operand.read_raw_unsigned(&local_var.ty) as *mut c_void
            }),
        dst_operand => panic!(
            "Unexpected destination operand for store instruction: {}",
            dst_operand
        ),
    };

    match instruction.src_operand.size() {
        1 => unsafe { ptr.cast::<u8>().write(value as u8) },
        2 => unsafe { ptr.cast::<u16>().write(value as u16) },
        4 => unsafe { ptr.cast::<u32>().write(value as u32) },
        8 => unsafe { ptr.cast::<u64>().write(value as u64) },
        size => panic!("Unexpected operand size for store: {}", size),
    };
}

fn interpret_ret<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMRet,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) -> UnsignedValue {
    match &instruction.operand {
        None => 0,
        Some(operand) => interpret_operand_read(operand, state, jit),
    }
}

fn interpret_br<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMBr,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    match &instruction.condition {
        Some(condition) => {
            let value = interpret_operand_read(condition, state, jit);
            match value != 0 {
                true => {
                    state.pc = state
                        .pc
                        .checked_add_signed(instruction.if_true_dst.unwrap())
                        .unwrap();

                    state.next_bb = Some(instruction.if_true_dst_label.unwrap());
                }
                false => {
                    state.pc = state
                        .pc
                        .checked_add_signed(instruction.if_false_dst.unwrap())
                        .unwrap();

                    state.next_bb = Some(instruction.if_false_dst_label.unwrap());
                }
            }
        }
        None => {
            state.pc = state
                .pc
                .checked_add_signed(instruction.dst.unwrap())
                .unwrap();

            state.next_bb = Some(instruction.dst_label.unwrap());
        }
    };
}

fn interpret_switch<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMSwitch,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let value = interpret_operand_read(&instruction.condition, state, jit);

    // Test all non-default labels
    for ((operand, pc_offset), bb_id) in instruction
        .values
        .iter()
        .zip(instruction.labels_dst.iter())
        .zip(instruction.labels.iter())
    {
        if value == interpret_operand_read(operand, state, jit) {
            state.pc = state.pc.checked_add_signed(*pc_offset).unwrap();
            state.next_bb = Some(*bb_id);
            return;
        }
    }

    // Use default label
    state.pc = instruction.default_label_dst;
    state.next_bb = Some(instruction.default_label);
}

fn interpret_call<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMCall,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let func = &instruction.func;
    let ptr = match func {
        LLVMOperand::Constant(_) => todo!(),
        LLVMOperand::Function(function) => {
            let function = function.upgrade().unwrap();

            // Early out: ignore debugging intrinsics
            if function.identifier.starts_with("llvm.dbg") {
                return;
            }

            // Early out: ignore lifetime intrinsics
            if function.identifier.starts_with("llvm.lifetime") {
                return;
            }

            let address = jit.address(&function.identifier).unwrap();
            address.as_ptr()
        }
        LLVMOperand::GlobalVariable(_) => todo!(),
        LLVMOperand::LocalVariable(_) => interpret_operand_read(func, state, jit) as _,
        LLVMOperand::Metadata(_) => todo!(),
    };

    let ret_value = match instruction.parameters.len() {
        0 => {
            let function: fn() -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function()
        }
        1 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let function: fn(UnsignedValue) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function(arg0)
        }
        2 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let function: fn(UnsignedValue, UnsignedValue) -> UnsignedValue =
                unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1)
        }
        3 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let arg2 = interpret_operand_read(&instruction.parameters[2], state, jit);
            let function: fn(UnsignedValue, UnsignedValue, UnsignedValue) -> UnsignedValue =
                unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1, arg2)
        }
        4 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let arg2 = interpret_operand_read(&instruction.parameters[2], state, jit);
            let arg3 = interpret_operand_read(&instruction.parameters[3], state, jit);
            let function: fn(
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
            ) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1, arg2, arg3)
        }
        5 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let arg2 = interpret_operand_read(&instruction.parameters[2], state, jit);
            let arg3 = interpret_operand_read(&instruction.parameters[3], state, jit);
            let arg4 = interpret_operand_read(&instruction.parameters[4], state, jit);
            let function: fn(
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
            ) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1, arg2, arg3, arg4)
        }
        6 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let arg2 = interpret_operand_read(&instruction.parameters[2], state, jit);
            let arg3 = interpret_operand_read(&instruction.parameters[3], state, jit);
            let arg4 = interpret_operand_read(&instruction.parameters[4], state, jit);
            let arg5 = interpret_operand_read(&instruction.parameters[5], state, jit);
            let function: fn(
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
            ) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1, arg2, arg3, arg4, arg5)
        }
        7 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let arg2 = interpret_operand_read(&instruction.parameters[2], state, jit);
            let arg3 = interpret_operand_read(&instruction.parameters[3], state, jit);
            let arg4 = interpret_operand_read(&instruction.parameters[4], state, jit);
            let arg5 = interpret_operand_read(&instruction.parameters[5], state, jit);
            let arg6 = interpret_operand_read(&instruction.parameters[6], state, jit);
            let function: fn(
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
            ) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1, arg2, arg3, arg4, arg5, arg6)
        }
        8 => {
            let arg0 = interpret_operand_read(&instruction.parameters[0], state, jit);
            let arg1 = interpret_operand_read(&instruction.parameters[1], state, jit);
            let arg2 = interpret_operand_read(&instruction.parameters[2], state, jit);
            let arg3 = interpret_operand_read(&instruction.parameters[3], state, jit);
            let arg4 = interpret_operand_read(&instruction.parameters[4], state, jit);
            let arg5 = interpret_operand_read(&instruction.parameters[5], state, jit);
            let arg6 = interpret_operand_read(&instruction.parameters[6], state, jit);
            let arg7 = interpret_operand_read(&instruction.parameters[7], state, jit);
            let function: fn(
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
                UnsignedValue,
            ) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
            function(arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7)
        }
        num => panic!("Unsupported number of arguments: {}", num),
    };

    if let Some(operand) = &instruction.dst_operand {
        match operand {
            LLVMOperand::Constant(_) => todo!(),
            LLVMOperand::Function(_) => todo!(),
            LLVMOperand::GlobalVariable(_) => todo!(),
            LLVMOperand::LocalVariable(local_var) => {
                state.access_local_variable(local_var, |operand| {
                    operand.write_raw_unsigned(&local_var.ty, ret_value);
                });
            }
            LLVMOperand::Metadata(_) => todo!(),
        };
    }
}

fn interpret_icmp<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMICmp,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let left_src_ty = instruction.left_src_operand.typed();
    let left_src_operand = interpret_operand_read(&instruction.left_src_operand, state, jit);

    let right_src_ty = instruction.right_src_operand.typed();
    let right_src_operand = interpret_operand_read(&instruction.right_src_operand, state, jit);

    let value = match instruction.kind {
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpFalse => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOeq => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOgt => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOge => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOlt => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOle => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOne => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpOrd => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUno => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUeq => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUgt => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUge => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUlt => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUle => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpUne => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::FCmpTrue => todo!(),
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpEq => {
            left_src_operand == right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpNe => {
            left_src_operand != right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUgt => {
            left_src_operand > right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUge => {
            left_src_operand >= right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUlt => {
            left_src_operand < right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUle => {
            left_src_operand <= right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSgt => {
            signed(left_src_operand, &left_src_ty) > signed(right_src_operand, &right_src_ty)
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSge => {
            signed(left_src_operand, &left_src_ty) >= signed(right_src_operand, &right_src_ty)
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSlt => {
            signed(left_src_operand, &left_src_ty) < signed(right_src_operand, &right_src_ty)
        }
        llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSle => {
            signed(left_src_operand, &left_src_ty) <= signed(right_src_operand, &right_src_ty)
        }
    };

    log::error!(
        "{} = {} {} {} = {}",
        instruction.dst_operand,
        left_src_operand,
        instruction.kind,
        right_src_operand,
        value
    );
    log::error!(
        "{} = {} {} {} = {}",
        instruction.dst_operand,
        signed(left_src_operand, &left_src_ty),
        instruction.kind,
        signed(right_src_operand, &right_src_ty),
        value
    );

    interpret_operand_write(&instruction.dst_operand, value as _, state, jit);
}

fn interpret_select<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMSelect,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let condition = interpret_operand_read(&instruction.condition, state, jit);
    let value = if condition != 0 {
        interpret_operand_read(&instruction.true_operand, state, jit)
    } else {
        interpret_operand_read(&instruction.false_operand, state, jit)
    };

    interpret_operand_write(&instruction.dst_operand, value, state, jit);
}

fn interpret_binop<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMBinOp,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let left_src_ty = instruction.left_src_operand.typed();
    let left_src_operand = interpret_operand_read(&instruction.left_src_operand, state, jit);

    let right_src_ty = instruction.right_src_operand.typed();
    let right_src_operand = interpret_operand_read(&instruction.right_src_operand, state, jit);

    let value = match instruction.opcode {
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => {
            left_src_operand + right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
            left_src_operand - right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Mul => {
            left_src_operand * right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv => {
            left_src_operand / right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv => {
            let result =
                signed(left_src_operand, &left_src_ty) / signed(right_src_operand, &right_src_ty);
            result as _
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem => {
            left_src_operand % right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem => {
            let result =
                signed(left_src_operand, &left_src_ty) % signed(right_src_operand, &right_src_ty);
            result as _
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Shl => {
            left_src_operand << right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Lshr => {
            left_src_operand >> right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Ashr => {
            let mut width = instruction.left_src_operand.size() as UnsignedValue;
            width *= u8::BITS as UnsignedValue;

            let signed = (left_src_operand & 1 << (width - 1)) != 0;
            let result = left_src_operand >> right_src_operand;

            match signed {
                true => result | !((1 << width) - 1),
                false => result & ((1 << width) - 1),
            }
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::And => {
            left_src_operand & right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Or => {
            left_src_operand | right_src_operand
        }
        llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Xor => {
            left_src_operand ^ right_src_operand
        }
    };

    log::error!(
        "{} = {} {} {} = {}",
        instruction.dst_operand,
        left_src_operand,
        instruction.opcode,
        right_src_operand,
        value
    );

    interpret_operand_write(&instruction.dst_operand, value, state, jit);
}

fn interpret_castop<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMCastOp,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let src_operand = interpret_operand_read(&instruction.src_operand, state, jit);

    let value = match instruction.opcode {
        llvm_ir_parser::parser::codes::opcode::CastOpcode::Trunc => {
            // Nothing to do here: every value will be implicited truncated upon writing (if
            // necessary)!
            src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CastOpcode::ZExt => {
            let mut width = instruction.src_operand.size() as UnsignedValue;
            width *= u8::BITS as UnsignedValue;

            src_operand & ((1 << width) - 1)
        }
        llvm_ir_parser::parser::codes::opcode::CastOpcode::SExt => {
            let mut width = instruction.src_operand.size() as UnsignedValue;
            width *= u8::BITS as UnsignedValue;

            let signed = (src_operand & 1 << (width - 1)) != 0;
            match signed {
                true => src_operand | !((1 << width) - 1),
                false => src_operand & ((1 << width) - 1),
            }
        }
        llvm_ir_parser::parser::codes::opcode::CastOpcode::FpToUi => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::FpToSi => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::UiToFp => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::SiToFp => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::FpTrunc => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::FpExt => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::PtrToInt => {
            // Nothing to do here: every value will be implicited truncated upon writing (if
            // necessary)!
            src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CastOpcode::IntToPtr => {
            // Nothing to do here!
            src_operand
        }
        llvm_ir_parser::parser::codes::opcode::CastOpcode::BitCast => todo!(),
        llvm_ir_parser::parser::codes::opcode::CastOpcode::AddrspaceCast => todo!(),
    };

    interpret_operand_write(&instruction.dst_operand, value, state, jit);
}

fn interpret_getelemntptr<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMGep,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let value = getelementptr_helper(
        &instruction.src_operand,
        &instruction.offsets,
        &instruction.base_ty,
        state,
        jit,
    );
    interpret_operand_write(&instruction.dst_operand, value, state, jit);
}

fn interpret_phi<'a, 'b, CBs: Callbacks, Alloc: Allocator>(
    instruction: &LLVMPhi,
    state: &mut InterpreterState<'a, 'b>,
    jit: &JIT<CBs, Alloc>,
) {
    let prev_bb = state.prev_bb.unwrap();

    let mut value = None;
    for (bb, src_operand) in instruction.src_operands.iter() {
        if *bb == prev_bb {
            value = Some(interpret_operand_read(src_operand, state, jit));
            break;
        }
    }
    let value = value.unwrap();

    interpret_operand_write(&instruction.dst_operand, value, state, jit);
}
