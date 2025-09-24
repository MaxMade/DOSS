//! Interpreter for resource-constrained environments.

use core::ffi::c_void;
use core::fmt::Display;
use core::sync::atomic;
use core::sync::atomic::AtomicU16;
use core::sync::atomic::AtomicU32;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::AtomicU8;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::linked_list::LinkedList;
use alloc::vec::Vec;
use llvm_ir_parser::bitcode::instructions::atomicfence::AtomicFence;
use llvm_ir_parser::bitcode::instructions::atomicrmw::AtomicRMW;
use llvm_ir_parser::bitcode::instructions::atomicstore::AtomicStore;
use llvm_ir_parser::bitcode::r#type::Typed;
use llvm_ir_parser::parser::codes::opcode::RMWOperation;

use crate::compiler::symbol::Symbol;
use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JITRegisterState;
use crate::jit::jit::JIT;
use crate::utils::bump_allocator::BumpAllocator;
use crate::utils::bump_allocator::BumpAllocatorToken;
use crate::utils::ringbuffer::RingBufferUsize;

use llvm_ir_parser::bitcode::basic_block::BasicBlockID as LLVMBasicBlockID;
use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
use llvm_ir_parser::bitcode::instructions::alloca::Alloca as LLVMAlloca;
use llvm_ir_parser::bitcode::instructions::bin_op::BinOp as LLVMBinOp;
use llvm_ir_parser::bitcode::instructions::br::Br as LLVMBr;
use llvm_ir_parser::bitcode::instructions::call::Call as LLVMCall;
use llvm_ir_parser::bitcode::instructions::cast_op::CastOp as LLVMCastOp;
use llvm_ir_parser::bitcode::instructions::cmpxchg::CompareExchange as LLVMAtomicCompareExchange;
use llvm_ir_parser::bitcode::instructions::extract_val::ExtractValue as LLVMExtractValue;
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
use llvm_ir_parser::parser::codes::opcode::AtomicOrderingCode as LLVMAtomicOrdering;

/// Buffer for batching compiling requests from the interpreter.
pub static INTERPRETER_REQUESTS: RingBufferUsize<32> = RingBufferUsize::new();

type UnsignedValue = u64;
type SignedValue = i64;

/// Operand representation used by interpreter.
#[derive(Debug)]
struct Operand<'a>(Vec<u8, &'a BumpAllocator>);

impl<'a> Operand<'a> {
    /// Create uninitialized [`Operand`].
    const fn new(allocator: &'a BumpAllocator) -> Self {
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

impl<'a> Display for Operand<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:x?}", self.0)
    }
}

/// Function-specific state of interpreter.
#[derive(Debug)]
pub struct InterpreterState<'a> {
    pc: LLVMPC,
    prev_bb: Option<LLVMBasicBlockID>,
    curr_bb: Option<LLVMBasicBlockID>,
    next_bb: Option<LLVMBasicBlockID>,
    allocator: &'a BumpAllocator,
    operands: BTreeMap<LLVMLocalVariableRef, Operand<'a>, &'a BumpAllocator>,
    anonymous_operands: LinkedList<Operand<'a>, &'a BumpAllocator>,
}

impl<'a> InterpreterState<'a> {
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
    fn register_anonymous(&mut self, operand: Operand<'a>) {
        self.anonymous_operands.push_back(operand);
    }

    fn interpret_operand_read<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        operand: &LLVMOperand,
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
                            self.interpret_operand_read(operand, jit)
                        }
                        llvm_ir_parser::parser::codes::opcode::CastOpcode::IntToPtr => {
                            // Nothing to do here!
                            self.interpret_operand_read(operand, jit)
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
                } => self.getelementptr_helper(src_operand, &offsets, base_ty, jit),
                LLVMConstant::CeInboundsGep {
                    base_ty,
                    src_operand,
                    offsets,
                    ..
                } => self.getelementptr_helper(src_operand, &offsets, base_ty, jit),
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
            LLVMOperand::LocalVariable(local_variable) => self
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

    fn interpret_operand_write<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        operand: &LLVMOperand,
        value: UnsignedValue,
        _: &JIT<CBs, Alloc>,
    ) {
        match operand {
            LLVMOperand::LocalVariable(local_var) => {
                self.access_local_variable(local_var, |operand| {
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

    fn getelementptr_helper<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        operand: &LLVMOperand,
        offsets: &[LLVMOperand],
        base_ty: &LLVMType,
        jit: &JIT<CBs, Alloc>,
    ) -> UnsignedValue {
        let mut ptr = self.interpret_operand_read(operand, jit) as *const c_void;

        let mut offsets = &offsets[..];

        // Calculate initial type
        let mut ty = match &*operand.typed() {
            LLVMType::Pointer { .. } | LLVMType::OpaquePointer { .. } => {
                let offset = self.interpret_operand_read(&offsets[0], jit);
                offsets = &offsets[1..];
                ptr = unsafe { ptr.byte_add(offset as usize * base_ty.size()) };
                base_ty
            }
            _ => base_ty,
        };

        for offset in offsets.iter() {
            let offset = self.interpret_operand_read(offset, jit);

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

    fn interpret_alloca<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMAlloca,
        _: &JIT<CBs, Alloc>,
    ) {
        let mut anonymus_operand = Operand::new(self.allocator);
        anonymus_operand.zeroed(&instruction.ty);
        let ptr = anonymus_operand.as_ptr();
        self.register_anonymous(anonymus_operand);

        let local_var = match &instruction.dst_operand {
            LLVMOperand::LocalVariable(local_var) => local_var,
            llvm_operand => panic!(
                "Unexpected destination operand for alloca instruction: {}",
                llvm_operand
            ),
        };

        self.access_local_variable(local_var, |operand| {
            operand.write_raw_unsigned(&local_var.ty, ptr as _);
        });
    }

    fn interpret_load<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMLoad,
        jit: &JIT<CBs, Alloc>,
    ) {
        let ptr = self.interpret_operand_read(&instruction.src_operand, jit) as *const c_void;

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
                self.access_local_variable(local_var, |operand| {
                    operand.write_raw_unsigned(&local_var.ty, value);
                });
            }
            dst_operand => panic!(
                "Unexpected destination operand for store instruction: {}",
                dst_operand
            ),
        }
    }

    fn interpret_store<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMStore,
        jit: &JIT<CBs, Alloc>,
    ) {
        let value = self.interpret_operand_read(&instruction.src_operand, jit);

        let ptr = match &instruction.dst_operand {
            LLVMOperand::GlobalVariable(global_variable) => {
                jit.address(&global_variable.identifier).unwrap().as_ptr() as _
            }
            LLVMOperand::LocalVariable(local_var) => self
                .access_local_variable(local_var, |operand| {
                    operand.read_raw_unsigned(&local_var.ty) as *mut c_void
                }),
            LLVMOperand::Constant(constant) => match &**constant {
                LLVMConstant::CeCast { .. } => todo!(),
                LLVMConstant::CeGep {
                    base_ty,
                    src_operand,
                    offsets,
                    ..
                }
                | LLVMConstant::CeInboundsGep {
                    base_ty,
                    src_operand,
                    offsets,
                    ..
                } => self.getelementptr_helper(src_operand, offsets, base_ty, jit) as _,
                dst_operand => panic!(
                    "Unexpected destination operand for store instruction: {}",
                    dst_operand
                ),
            },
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

    fn interpret_ret<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMRet,
        jit: &JIT<CBs, Alloc>,
    ) -> UnsignedValue {
        match &instruction.operand {
            None => 0,
            Some(operand) => self.interpret_operand_read(operand, jit),
        }
    }

    fn interpret_br<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMBr,
        jit: &JIT<CBs, Alloc>,
    ) {
        match &instruction.condition {
            Some(condition) => {
                let value = self.interpret_operand_read(condition, jit);
                match value != 0 {
                    true => {
                        self.pc = self
                            .pc
                            .checked_add_signed(instruction.if_true_dst.unwrap())
                            .unwrap();

                        self.next_bb = Some(instruction.if_true_dst_label.unwrap());
                    }
                    false => {
                        self.pc = self
                            .pc
                            .checked_add_signed(instruction.if_false_dst.unwrap())
                            .unwrap();

                        self.next_bb = Some(instruction.if_false_dst_label.unwrap());
                    }
                }
            }
            None => {
                self.pc = self
                    .pc
                    .checked_add_signed(instruction.dst.unwrap())
                    .unwrap();

                self.next_bb = Some(instruction.dst_label.unwrap());
            }
        };
    }

    fn interpret_switch<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMSwitch,
        jit: &JIT<CBs, Alloc>,
    ) {
        let value = self.interpret_operand_read(&instruction.condition, jit);

        // Test all non-default labels
        for ((operand, pc_offset), bb_id) in instruction
            .values
            .iter()
            .zip(instruction.labels_dst.iter())
            .zip(instruction.labels.iter())
        {
            if value == self.interpret_operand_read(operand, jit) {
                self.pc = self.pc.checked_add_signed(*pc_offset).unwrap();
                self.next_bb = Some(*bb_id);
                return;
            }
        }

        // Use default label
        self.pc = instruction.default_label_dst;
        self.next_bb = Some(instruction.default_label);
    }

    fn interpret_call<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMCall,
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
            LLVMOperand::LocalVariable(_) => self.interpret_operand_read(func, jit) as _,
            LLVMOperand::Metadata(_) => todo!(),
        };

        let ret_value = match instruction.parameters.len() {
            0 => {
                let function: fn() -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
                function()
            }
            1 => {
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let function: fn(UnsignedValue) -> UnsignedValue =
                    unsafe { core::mem::transmute(ptr) };
                function(arg0)
            }
            2 => {
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let function: fn(UnsignedValue, UnsignedValue) -> UnsignedValue =
                    unsafe { core::mem::transmute(ptr) };
                function(arg0, arg1)
            }
            3 => {
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let arg2 = self.interpret_operand_read(&instruction.parameters[2], jit);
                let function: fn(UnsignedValue, UnsignedValue, UnsignedValue) -> UnsignedValue =
                    unsafe { core::mem::transmute(ptr) };
                function(arg0, arg1, arg2)
            }
            4 => {
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let arg2 = self.interpret_operand_read(&instruction.parameters[2], jit);
                let arg3 = self.interpret_operand_read(&instruction.parameters[3], jit);
                let function: fn(
                    UnsignedValue,
                    UnsignedValue,
                    UnsignedValue,
                    UnsignedValue,
                ) -> UnsignedValue = unsafe { core::mem::transmute(ptr) };
                function(arg0, arg1, arg2, arg3)
            }
            5 => {
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let arg2 = self.interpret_operand_read(&instruction.parameters[2], jit);
                let arg3 = self.interpret_operand_read(&instruction.parameters[3], jit);
                let arg4 = self.interpret_operand_read(&instruction.parameters[4], jit);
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
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let arg2 = self.interpret_operand_read(&instruction.parameters[2], jit);
                let arg3 = self.interpret_operand_read(&instruction.parameters[3], jit);
                let arg4 = self.interpret_operand_read(&instruction.parameters[4], jit);
                let arg5 = self.interpret_operand_read(&instruction.parameters[5], jit);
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
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let arg2 = self.interpret_operand_read(&instruction.parameters[2], jit);
                let arg3 = self.interpret_operand_read(&instruction.parameters[3], jit);
                let arg4 = self.interpret_operand_read(&instruction.parameters[4], jit);
                let arg5 = self.interpret_operand_read(&instruction.parameters[5], jit);
                let arg6 = self.interpret_operand_read(&instruction.parameters[6], jit);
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
                let arg0 = self.interpret_operand_read(&instruction.parameters[0], jit);
                let arg1 = self.interpret_operand_read(&instruction.parameters[1], jit);
                let arg2 = self.interpret_operand_read(&instruction.parameters[2], jit);
                let arg3 = self.interpret_operand_read(&instruction.parameters[3], jit);
                let arg4 = self.interpret_operand_read(&instruction.parameters[4], jit);
                let arg5 = self.interpret_operand_read(&instruction.parameters[5], jit);
                let arg6 = self.interpret_operand_read(&instruction.parameters[6], jit);
                let arg7 = self.interpret_operand_read(&instruction.parameters[7], jit);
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
                    self.access_local_variable(local_var, |operand| {
                        operand.write_raw_unsigned(&local_var.ty, ret_value);
                    });
                }
                LLVMOperand::Metadata(_) => todo!(),
            };
        }
    }

    fn interpret_icmp<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMICmp,
        jit: &JIT<CBs, Alloc>,
    ) {
        let left_src_ty = instruction.left_src_operand.typed();
        let left_src_operand = self.interpret_operand_read(&instruction.left_src_operand, jit);

        let right_src_ty = instruction.right_src_operand.typed();
        let right_src_operand = self.interpret_operand_read(&instruction.right_src_operand, jit);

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
                Self::signed(left_src_operand, &left_src_ty)
                    > Self::signed(right_src_operand, &right_src_ty)
            }
            llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSge => {
                Self::signed(left_src_operand, &left_src_ty)
                    >= Self::signed(right_src_operand, &right_src_ty)
            }
            llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSlt => {
                Self::signed(left_src_operand, &left_src_ty)
                    < Self::signed(right_src_operand, &right_src_ty)
            }
            llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSle => {
                Self::signed(left_src_operand, &left_src_ty)
                    <= Self::signed(right_src_operand, &right_src_ty)
            }
        };

        self.interpret_operand_write(&instruction.dst_operand, value as _, jit);
    }

    fn interpret_select<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMSelect,
        jit: &JIT<CBs, Alloc>,
    ) {
        let condition = self.interpret_operand_read(&instruction.condition, jit);
        let value = if condition != 0 {
            self.interpret_operand_read(&instruction.true_operand, jit)
        } else {
            self.interpret_operand_read(&instruction.false_operand, jit)
        };

        self.interpret_operand_write(&instruction.dst_operand, value, jit);
    }

    fn interpret_binop<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMBinOp,
        jit: &JIT<CBs, Alloc>,
    ) {
        let left_src_ty = instruction.left_src_operand.typed();
        let left_src_operand = self.interpret_operand_read(&instruction.left_src_operand, jit);

        let right_src_ty = instruction.right_src_operand.typed();
        let right_src_operand = self.interpret_operand_read(&instruction.right_src_operand, jit);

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
                let result = Self::signed(left_src_operand, &left_src_ty)
                    / Self::signed(right_src_operand, &right_src_ty);
                result as _
            }
            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem => {
                left_src_operand % right_src_operand
            }
            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem => {
                let result = Self::signed(left_src_operand, &left_src_ty)
                    % Self::signed(right_src_operand, &right_src_ty);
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

        self.interpret_operand_write(&instruction.dst_operand, value, jit);
    }

    fn interpret_castop<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMCastOp,
        jit: &JIT<CBs, Alloc>,
    ) {
        let src_operand = self.interpret_operand_read(&instruction.src_operand, jit);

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

        self.interpret_operand_write(&instruction.dst_operand, value, jit);
    }

    fn interpret_getelemntptr<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMGep,
        jit: &JIT<CBs, Alloc>,
    ) {
        let value = self.getelementptr_helper(
            &instruction.src_operand,
            &instruction.offsets,
            &instruction.base_ty,
            jit,
        );
        self.interpret_operand_write(&instruction.dst_operand, value, jit);
    }

    fn interpret_extractvalue<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMExtractValue,
        jit: &JIT<CBs, Alloc>,
    ) {
        let mut offset = 0;

        let mut ty = &*instruction.src_operand.typed();
        for index in instruction.indices.iter().cloned() {
            ty = match ty {
                LLVMType::Void => todo!(),
                LLVMType::Float => todo!(),
                LLVMType::Double => todo!(),
                LLVMType::Label => todo!(),
                LLVMType::Opaque { .. } => todo!(),
                LLVMType::Integer { .. } => todo!(),
                LLVMType::Pointer { .. } => todo!(),
                LLVMType::Array { .. } => todo!(),
                LLVMType::Metadata => todo!(),
                LLVMType::Struct { packed, tys, .. } => {
                    let mut next_ty = ty;

                    let struct_size = ty.size();
                    let struct_alignment = ty.alignment();

                    // Skip preceeding struct members
                    let mut displacement = 0;
                    for i in 0..=index {
                        // Update ty
                        next_ty = &tys[i];

                        // Only update ty, not displacement
                        if i == index {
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
                    let size = tys[index].size();
                    let alignment = tys[index].alignment();
                    if !packed {
                        // Meet required alignment
                        assert!(alignment <= struct_alignment);
                        displacement = (displacement + alignment - 1) & !(alignment - 1);
                    }
                    assert!(displacement + size <= struct_size);

                    offset += displacement;

                    next_ty
                }
                LLVMType::Function { .. } => todo!(),
                LLVMType::OpaquePointer { .. } => todo!(),
            }
        }

        let value = match &instruction.src_operand {
            LLVMOperand::Constant(_) => todo!(),
            LLVMOperand::Function(_) => todo!(),
            LLVMOperand::GlobalVariable(_) => todo!(),
            LLVMOperand::LocalVariable(local_variable) => {
                self.access_local_variable(local_variable, |operand| {
                    match instruction.dst_operand.size() {
                        size @ 1 => {
                            let mut bytes = [0; 1];
                            bytes.copy_from_slice(&operand.0[offset..offset + size]);
                            u8::from_ne_bytes(bytes) as UnsignedValue
                        }
                        size @ 2 => {
                            let mut bytes = [0; 2];
                            bytes.copy_from_slice(&operand.0[offset..offset + size]);
                            u16::from_ne_bytes(bytes) as UnsignedValue
                        }
                        size @ 4 => {
                            let mut bytes = [0; 4];
                            bytes.copy_from_slice(&operand.0[offset..offset + size]);
                            u32::from_ne_bytes(bytes) as UnsignedValue
                        }
                        size @ 8 => {
                            let mut bytes = [0; 8];
                            bytes.copy_from_slice(&operand.0[offset..offset + size]);
                            u64::from_ne_bytes(bytes) as UnsignedValue
                        }
                        size => panic!("Unexpected operand size for extractvalue: {}", size),
                    }
                })
            }
            LLVMOperand::Metadata(_) => todo!(),
        };

        self.interpret_operand_write(&instruction.dst_operand, value, jit);
    }

    fn interpret_phi<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMPhi,
        jit: &JIT<CBs, Alloc>,
    ) {
        let prev_bb = self.prev_bb.unwrap();

        let mut value = None;
        for (bb, src_operand) in instruction.src_operands.iter() {
            if *bb == prev_bb {
                value = Some(self.interpret_operand_read(src_operand, jit));
                break;
            }
        }
        let value = value.unwrap();

        self.interpret_operand_write(&instruction.dst_operand, value, jit);
    }

    fn interpret_compare_exchange<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &LLVMAtomicCompareExchange,
        jit: &JIT<CBs, Alloc>,
    ) {
        // Parse arguments
        let src_operand = self.interpret_operand_read(&instruction.src_operand, jit);
        let expected_value = self.interpret_operand_read(&instruction.expected_value, jit);
        let next_value = self.interpret_operand_read(&instruction.next_value, jit);
        let succes_ordering = match instruction.success_ordering {
            LLVMAtomicOrdering::NotAtomic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Unordered => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Monotonic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Acquire => AtomicOrdering::Acquire,
            LLVMAtomicOrdering::Release => AtomicOrdering::Release,
            LLVMAtomicOrdering::AcqRel => AtomicOrdering::AcqRel,
            LLVMAtomicOrdering::SeqCst => AtomicOrdering::SeqCst,
        };

        let failure_ordering = match instruction.failure_ordering {
            LLVMAtomicOrdering::NotAtomic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Unordered => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Monotonic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Acquire => AtomicOrdering::Acquire,
            LLVMAtomicOrdering::Release => AtomicOrdering::Release,
            LLVMAtomicOrdering::AcqRel => AtomicOrdering::AcqRel,
            LLVMAtomicOrdering::SeqCst => AtomicOrdering::SeqCst,
        };

        let dst_local_var = match &instruction.dst_operand {
            LLVMOperand::LocalVariable(local_var) => local_var,
            operand => panic!(
                "Unexpected destination operand for cmpxchg instruction: {}",
                operand
            ),
        };

        match instruction.expected_value.size() {
            1 => {
                let src_operand = unsafe { (src_operand as *const AtomicU8).as_ref().unwrap() };
                let expected_value = expected_value as u8;
                let next_value = next_value as u8;

                let (success, previous) = match src_operand.compare_exchange(
                    expected_value,
                    next_value,
                    succes_ordering,
                    failure_ordering,
                ) {
                    Ok(previous) => (true, previous),
                    Err(previous) => (false, previous),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                    operand.0.push(success as u8);
                });
            }
            2 => {
                let src_operand = unsafe { (src_operand as *const AtomicU16).as_ref().unwrap() };
                let expected_value = expected_value as u16;
                let next_value = next_value as u16;

                let (success, previous) = match src_operand.compare_exchange(
                    expected_value,
                    next_value,
                    succes_ordering,
                    failure_ordering,
                ) {
                    Ok(previous) => (true, previous),
                    Err(previous) => (false, previous),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                    operand.0.push(success as u8);
                });
            }
            4 => {
                let src_operand = unsafe { (src_operand as *const AtomicU32).as_ref().unwrap() };
                let expected_value = expected_value as u32;
                let next_value = next_value as u32;

                let (success, previous) = match src_operand.compare_exchange(
                    expected_value,
                    next_value,
                    succes_ordering,
                    failure_ordering,
                ) {
                    Ok(previous) => (true, previous),
                    Err(previous) => (false, previous),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                    operand.0.push(success as u8);
                });
            }
            8 => {
                let src_operand = unsafe { (src_operand as *const AtomicU64).as_ref().unwrap() };
                let expected_value = expected_value as u64;
                let next_value = next_value as u64;

                let (success, previous) = match src_operand.compare_exchange(
                    expected_value,
                    next_value,
                    succes_ordering,
                    failure_ordering,
                ) {
                    Ok(previous) => (true, previous),
                    Err(previous) => (false, previous),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                    operand.0.push(success as u8);
                });
            }
            _ => panic!(
                "Unexpected operand type: {}",
                instruction.dst_operand.typed()
            ),
        };
    }

    fn interpret_atomic_rmw<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &AtomicRMW,
        jit: &JIT<CBs, Alloc>,
    ) {
        // Parse arguments
        let src_operand = self.interpret_operand_read(&instruction.src_operand, jit);
        let next_value = self.interpret_operand_read(&instruction.next_value, jit);
        let ordering = match instruction.ordering {
            LLVMAtomicOrdering::NotAtomic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Unordered => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Monotonic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Acquire => AtomicOrdering::Acquire,
            LLVMAtomicOrdering::Release => AtomicOrdering::Release,
            LLVMAtomicOrdering::AcqRel => AtomicOrdering::AcqRel,
            LLVMAtomicOrdering::SeqCst => AtomicOrdering::SeqCst,
        };

        let dst_local_var = match &instruction.dst_operand {
            LLVMOperand::LocalVariable(local_var) => local_var,
            operand => panic!(
                "Unexpected destination operand for cmpxchg instruction: {}",
                operand
            ),
        };

        match instruction.next_value.size() {
            1 => {
                let src_operand = unsafe { (src_operand as *const AtomicU8).as_ref().unwrap() };
                let next_value = next_value as u8;
                let next_value = next_value as u8;

                let previous = match instruction.opcode {
                    RMWOperation::Xchg => src_operand.swap(next_value, ordering),
                    RMWOperation::Add => src_operand.fetch_add(next_value, ordering),
                    RMWOperation::Sub => src_operand.fetch_sub(next_value, ordering),
                    RMWOperation::And => src_operand.fetch_and(next_value, ordering),
                    RMWOperation::Nand => todo!(),
                    RMWOperation::Or => src_operand.fetch_or(next_value, ordering),
                    RMWOperation::Xor => src_operand.fetch_xor(next_value, ordering),
                    RMWOperation::Max => todo!(),
                    RMWOperation::Min => todo!(),
                    RMWOperation::Umax => todo!(),
                    RMWOperation::Umin => todo!(),
                    RMWOperation::Fadd => todo!(),
                    RMWOperation::Fsub => todo!(),
                    RMWOperation::Fmax => todo!(),
                    RMWOperation::Fmin => todo!(),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                });
            }
            2 => {
                let src_operand = unsafe { (src_operand as *const AtomicU16).as_ref().unwrap() };
                let next_value = next_value as u16;
                let next_value = next_value as u16;

                let previous = match instruction.opcode {
                    RMWOperation::Xchg => src_operand.swap(next_value, ordering),
                    RMWOperation::Add => src_operand.fetch_add(next_value, ordering),
                    RMWOperation::Sub => src_operand.fetch_sub(next_value, ordering),
                    RMWOperation::And => src_operand.fetch_and(next_value, ordering),
                    RMWOperation::Nand => todo!(),
                    RMWOperation::Or => src_operand.fetch_or(next_value, ordering),
                    RMWOperation::Xor => src_operand.fetch_xor(next_value, ordering),
                    RMWOperation::Max => todo!(),
                    RMWOperation::Min => todo!(),
                    RMWOperation::Umax => todo!(),
                    RMWOperation::Umin => todo!(),
                    RMWOperation::Fadd => todo!(),
                    RMWOperation::Fsub => todo!(),
                    RMWOperation::Fmax => todo!(),
                    RMWOperation::Fmin => todo!(),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                });
            }
            4 => {
                let src_operand = unsafe { (src_operand as *const AtomicU32).as_ref().unwrap() };
                let next_value = next_value as u32;
                let next_value = next_value as u32;

                let previous = match instruction.opcode {
                    RMWOperation::Xchg => src_operand.swap(next_value, ordering),
                    RMWOperation::Add => src_operand.fetch_add(next_value, ordering),
                    RMWOperation::Sub => src_operand.fetch_sub(next_value, ordering),
                    RMWOperation::And => src_operand.fetch_and(next_value, ordering),
                    RMWOperation::Nand => todo!(),
                    RMWOperation::Or => src_operand.fetch_or(next_value, ordering),
                    RMWOperation::Xor => src_operand.fetch_xor(next_value, ordering),
                    RMWOperation::Max => todo!(),
                    RMWOperation::Min => todo!(),
                    RMWOperation::Umax => todo!(),
                    RMWOperation::Umin => todo!(),
                    RMWOperation::Fadd => todo!(),
                    RMWOperation::Fsub => todo!(),
                    RMWOperation::Fmax => todo!(),
                    RMWOperation::Fmin => todo!(),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                });
            }
            8 => {
                let src_operand = unsafe { (src_operand as *const AtomicU64).as_ref().unwrap() };
                let next_value = next_value as u64;
                let next_value = next_value as u64;

                let previous = match instruction.opcode {
                    RMWOperation::Xchg => src_operand.swap(next_value, ordering),
                    RMWOperation::Add => src_operand.fetch_add(next_value, ordering),
                    RMWOperation::Sub => src_operand.fetch_sub(next_value, ordering),
                    RMWOperation::And => src_operand.fetch_and(next_value, ordering),
                    RMWOperation::Nand => todo!(),
                    RMWOperation::Or => src_operand.fetch_or(next_value, ordering),
                    RMWOperation::Xor => src_operand.fetch_xor(next_value, ordering),
                    RMWOperation::Max => todo!(),
                    RMWOperation::Min => todo!(),
                    RMWOperation::Umax => todo!(),
                    RMWOperation::Umin => todo!(),
                    RMWOperation::Fadd => todo!(),
                    RMWOperation::Fsub => todo!(),
                    RMWOperation::Fmax => todo!(),
                    RMWOperation::Fmin => todo!(),
                };

                self.access_local_variable(dst_local_var, |operand| {
                    operand.0.clear();
                    operand
                        .0
                        .extend_from_slice(previous.to_ne_bytes().as_slice());
                });
            }
            _ => panic!("Unnext operand type: {}", instruction.dst_operand.typed()),
        };
    }

    fn interpret_atomic_store<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &AtomicStore,
        jit: &JIT<CBs, Alloc>,
    ) {
        let value = self.interpret_operand_read(&instruction.src_operand, jit);

        let ordering = match instruction.ordering {
            LLVMAtomicOrdering::NotAtomic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Unordered => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Monotonic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Acquire => AtomicOrdering::Acquire,
            LLVMAtomicOrdering::Release => AtomicOrdering::Release,
            LLVMAtomicOrdering::AcqRel => AtomicOrdering::AcqRel,
            LLVMAtomicOrdering::SeqCst => AtomicOrdering::SeqCst,
        };

        let ptr = match &instruction.dst_operand {
            LLVMOperand::GlobalVariable(global_variable) => {
                jit.address(&global_variable.identifier).unwrap().as_ptr() as _
            }
            LLVMOperand::LocalVariable(local_var) => self
                .access_local_variable(local_var, |operand| {
                    operand.read_raw_unsigned(&local_var.ty) as *mut c_void
                }),
            LLVMOperand::Constant(constant) => match &**constant {
                LLVMConstant::CeCast { .. } => todo!(),
                LLVMConstant::CeGep {
                    base_ty,
                    src_operand,
                    offsets,
                    ..
                }
                | LLVMConstant::CeInboundsGep {
                    base_ty,
                    src_operand,
                    offsets,
                    ..
                } => self.getelementptr_helper(src_operand, offsets, base_ty, jit) as _,
                dst_operand => panic!(
                    "Unexpected destination operand for store instruction: {}",
                    dst_operand
                ),
            },
            dst_operand => panic!(
                "Unexpected destination operand for store instruction: {}",
                dst_operand
            ),
        };

        match instruction.dst_operand.size() {
            1 => {
                let dst = unsafe { (ptr as *const AtomicU8).as_ref().unwrap() };
                dst.store(value as _, ordering);
            }
            2 => {
                let dst = unsafe { (ptr as *const AtomicU16).as_ref().unwrap() };
                dst.store(value as _, ordering);
            }
            4 => {
                let dst = unsafe { (ptr as *const AtomicU32).as_ref().unwrap() };
                dst.store(value as _, ordering);
            }
            8 => {
                let dst = unsafe { (ptr as *const AtomicU64).as_ref().unwrap() };
                dst.store(value as _, ordering);
            }
            size => panic!("Unexpected operand size for store: {}", size),
        };
    }

    fn interpret_atomic_fence<CBs: Callbacks, Alloc: Allocator>(
        &mut self,
        instruction: &AtomicFence,
        _: &JIT<CBs, Alloc>,
    ) {
        let ordering = match instruction.ordering {
            LLVMAtomicOrdering::NotAtomic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Unordered => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Monotonic => AtomicOrdering::Relaxed,
            LLVMAtomicOrdering::Acquire => AtomicOrdering::Acquire,
            LLVMAtomicOrdering::Release => AtomicOrdering::Release,
            LLVMAtomicOrdering::AcqRel => AtomicOrdering::AcqRel,
            LLVMAtomicOrdering::SeqCst => AtomicOrdering::SeqCst,
        };

        atomic::fence(ordering);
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

    // Signal compiling request to DOSS daemon
    let _ = INTERPRETER_REQUESTS.push(symbol.id().raw());

    let function = jit
        .compiler()
        .bitcode
        .functions
        .iter()
        .find(|function| function.identifier == symbol.identifier())
        .unwrap();

    let allocator = jit.stack_with(|stack| stack.produce(token).unwrap());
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
                state.interpret_alloca(instruction, jit);
            }
            LLVMInstruction::Store(instruction) => {
                state.interpret_store(instruction, jit);
            }
            LLVMInstruction::Load(instruction) => {
                state.interpret_load(instruction, jit);
            }
            LLVMInstruction::Ret(instruction) => {
                *reg_state.rax_mut() = state.interpret_ret(instruction, jit);
                break;
            }
            LLVMInstruction::Call(instruction) => {
                state.interpret_call(instruction, jit);
            }
            LLVMInstruction::ICmp(instruction) => {
                state.interpret_icmp(instruction, jit);
            }
            LLVMInstruction::Br(instruction) => {
                state.interpret_br(instruction, jit);
                continue;
            }
            LLVMInstruction::BinOp(instruction) => {
                state.interpret_binop(instruction, jit);
            }
            LLVMInstruction::CastOp(instruction) => {
                state.interpret_castop(instruction, jit);
            }
            LLVMInstruction::Gep(instruction) => {
                state.interpret_getelemntptr(instruction, jit);
            }
            LLVMInstruction::Phi(instruction) => {
                // XXX: Ignoring parallel semantic of PHI functions...
                state.interpret_phi(instruction, jit);
            }
            LLVMInstruction::Switch(instruction) => {
                state.interpret_switch(instruction, jit);
                continue;
            }
            LLVMInstruction::Unreachable(_instruction) => todo!(),
            LLVMInstruction::Select(instruction) => {
                state.interpret_select(instruction, jit);
            }
            LLVMInstruction::ExtractValue(instruction) => {
                state.interpret_extractvalue(instruction, jit);
            }
            LLVMInstruction::CompareExchange(instruction) => {
                state.interpret_compare_exchange(instruction, jit);
            }
            LLVMInstruction::AtomicFence(instruction) => {
                state.interpret_atomic_fence(instruction, jit);
            }
            LLVMInstruction::AtomicRMW(instruction) => {
                state.interpret_atomic_rmw(instruction, jit);
            }
            LLVMInstruction::AtomicLoad(_instruction) => todo!(),
            LLVMInstruction::AtomicStore(instruction) => {
                state.interpret_atomic_store(instruction, jit);
            }
        }

        state.pc += 1;
    }

    drop(state);
    drop(allocator);
}
