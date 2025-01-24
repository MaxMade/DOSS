//! Lower LLVM IR to low-level internal intermediate representation.

use core::marker::PhantomData;

use alloc::boxed::Box;
use alloc::collections::btree_set::BTreeSet;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::debug::location::Location as DebugLocation;
use crate::debug::state::State as DebugState;
use crate::lowered::add::Add as LirAdd;
use crate::lowered::and::And as LirAnd;
use crate::lowered::atomics::CompareExchange as AtomicCompareExchange;
use crate::lowered::atomics::Exchange as LirAtomicExchange;
use crate::lowered::atomics::ExchangeAdd as LirAtomicExchangeAdd;
use crate::lowered::atomics::ExchangeOr as LirAtomicExchangeOr;
use crate::lowered::atomics::ExchangeSub as LirAtomicExchangeSub;
use crate::lowered::atomics::Fence as LirAtomicFence;
use crate::lowered::atomics::Load as AtomicLoad;
use crate::lowered::atomics::Ordering as LirOrdering;
use crate::lowered::atomics::Store as LirAtomicStore;
use crate::lowered::call::Call as LirCall;
use crate::lowered::cmp::Cmp as LirCmp;
use crate::lowered::div::SDiv as LirSDiv;
use crate::lowered::div::UDiv as LirUDiv;
use crate::lowered::function::Function as LirFunction;
use crate::lowered::function::FunctionIndex as LirFunctionIndex;
use crate::lowered::instruction::Instruction as LirInstruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::jmp::Jmp as LirJmp;
use crate::lowered::lea::Lea as LirLea;
use crate::lowered::mov::CMov as LirCMov;
use crate::lowered::mov::Mov as LirMov;
use crate::lowered::mov::MovSx as LirMovSx;
use crate::lowered::mov::MovZx as LirMovZx;
use crate::lowered::mul::Mul as LirMul;
use crate::lowered::operand::GlobalVariable as LirGlobalVariable;
use crate::lowered::operand::GlobalVariableID as LirGlobalVariableID;
use crate::lowered::operand::Immediate as LirImmediate;
use crate::lowered::operand::Operand as LirOperand;
use crate::lowered::operand::VirtualRegisterIndirect as LirVirtualRegisterIndirect;
use crate::lowered::or::Or as LirOr;
use crate::lowered::phi::Phi as LirPhi;
use crate::lowered::predicate::Predicate as LirPredicate;
use crate::lowered::ret::Ret as LirRet;
use crate::lowered::shift;
use crate::lowered::shift::Shift as LirShift;
use crate::lowered::sub::Sub as LirSub;
use crate::lowered::unreachable::Unreachable as LirUnreachable;
use crate::lowered::xor::Xor;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
use llvm_ir_parser::bitcode::constant::ConstantRef as LLVMConstantRef;
use llvm_ir_parser::bitcode::function::FunctionRef as LLVMFunctionRef;
use llvm_ir_parser::bitcode::global_variable::GlobalVariableRef as LLVMGlobalVariableRef;
use llvm_ir_parser::bitcode::instructions::gep::Offset as LLVMOffset;
use llvm_ir_parser::bitcode::local_variable::LocalVariableRef as LLVMLocalVariableRef;
use llvm_ir_parser::bitcode::metadata::DebugInformation;
use llvm_ir_parser::bitcode::metadata::Metadata as LLVMMetadata;
use llvm_ir_parser::bitcode::metadata::MetadataRef as LLVMMetadataRef;
use llvm_ir_parser::bitcode::operand::Operand as LLVMOperand;
use llvm_ir_parser::bitcode::r#type::Type as LLVMType;
use llvm_ir_parser::bitcode::r#type::TypeRef as LLVMTypeRef;
use llvm_ir_parser::bitcode::r#type::Typed;
use llvm_ir_parser::parser::codes::linkage_code::LinkageCode as LLVMLinkageCode;
use llvm_ir_parser::parser::codes::opcode::AtomicOrderingCode as LLVMOrdering;
use llvm_ir_parser::parser::codes::opcode::CastOpcode as LLVMCastOpcode;

/// Lower LLVM IR to low-level internal intermediate representation.
#[derive(Debug)]
pub struct LoweringPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    // Must **not** be cleared.
    llvm_global_var_to_lir_id: BTreeMap<LLVMGlobalVariableRef, LirGlobalVariableID>,
    // Must **not** be cleared.
    llvm_function_to_lir_index: BTreeMap<LLVMFunctionRef, LirFunctionIndex>,
    // Must be moved.
    functions: BTreeSet<LirFunction>,
    // Must be moved.
    global_variables: Vec<LirGlobalVariable>,
    // Must be moved.
    debug_state: DebugState,
    // Must be cleared.
    local_var_to_operand: BTreeMap<LLVMLocalVariableRef, LirOperand>,
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> LoweringPass<Alloc, Asm> {
    /// Create a new `Lowering` pass.
    pub fn new() -> Self {
        Self {
            llvm_global_var_to_lir_id: BTreeMap::new(),
            llvm_function_to_lir_index: BTreeMap::new(),
            local_var_to_operand: BTreeMap::new(),
            functions: BTreeSet::new(),
            global_variables: Vec::new(),
            debug_state: DebugState::new(),
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    /// Reset internal state after sucessfully parsing a function.
    fn reset_state(&mut self) {
        self.local_var_to_operand.clear()
    }

    /// Resolve a opearnd
    fn resolve_operand(
        &mut self,
        operand: LLVMOperand,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        match operand {
            LLVMOperand::Constant(constant) => self.resolve_constant(constant, lir_function),
            LLVMOperand::Function(function) => {
                self.resolve_function(function.upgrade().unwrap(), lir_function)
            }
            LLVMOperand::GlobalVariable(global_var) => {
                self.resolve_global_variable(global_var, lir_function)
            }
            LLVMOperand::LocalVariable(local_var) => {
                self.resolve_local_variable(local_var, lir_function)
            }
            LLVMOperand::Metadata(_) => todo!(),
        }
    }

    fn resolve_static_operand(&mut self, operand: LLVMOperand) -> LirOperand {
        match operand {
            LLVMOperand::Constant(constant) => match constant.as_ref() {
                LLVMConstant::Null { ty } => self.resolve_static_constant_null(ty.clone()),
                LLVMConstant::Undef { ty } => self.resolve_static_constant_null(ty.clone()),
                LLVMConstant::Poison { ty } => self.resolve_static_constant_null(ty.clone()),
                LLVMConstant::Integer { ty, value } => {
                    self.resolve_static_constant_immediate(ty.clone(), *value)
                }
                LLVMConstant::String { value, .. } => {
                    self.resolve_static_constant_string(value.clone())
                }
                LLVMConstant::Aggregate { ty, values } => {
                    self.resolve_static_constant_aggregate(ty.clone(), &values[..])
                }
                LLVMConstant::Data { values, .. } => self.resovle_static_constant_data(&values[..]),
                LLVMConstant::CeBinop { .. } => panic!("No support for constant operation"),
                LLVMConstant::CeCast { .. } => panic!("No support for constant operation"),
                LLVMConstant::CeGep { .. } => panic!("No support for constant operation"),
                LLVMConstant::CeInboundsGep { .. } => panic!("No support for constant operation"),
                LLVMConstant::Float { .. } => panic!("No support for floating-point values"),
                LLVMConstant::Inlineasm { .. } => panic!("No support for inline assembly"),
            },
            LLVMOperand::Function(function) => {
                self.resolve_static_function(function.upgrade().unwrap())
            }
            LLVMOperand::GlobalVariable(global_var) => {
                self.resolve_static_global_variable(global_var.clone())
            }
            LLVMOperand::LocalVariable(_) => panic!(),
            LLVMOperand::Metadata(_) => todo!(),
        }
    }

    fn resolve_function(
        &mut self,
        llvm_function: LLVMFunctionRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        let function_symbol = self.resolve_static_function(llvm_function);

        let virt_reg = LirOperand::VirtualRegister(
            lir_function.allocate_virtual_register(arch::WORD_SIZE as u32),
        );

        let lea = LirInstruction::Lea(LirLea::new(
            function_symbol,
            virt_reg.clone(),
            None,
            None,
            None,
        ));
        lir_function.append_instruction(lea);
        virt_reg
    }

    fn resolve_static_function(&mut self, function: LLVMFunctionRef) -> LirOperand {
        let function_index = match self.llvm_function_to_lir_index.get(&function) {
            Some(function_index) => *function_index,
            None => {
                let function_index = LirFunctionIndex::new(self.llvm_function_to_lir_index.len());
                let previous = self
                    .llvm_function_to_lir_index
                    .insert(function.clone(), function_index.clone());
                assert!(previous.is_none());
                function_index
            }
        };
        LirOperand::Function(function_index)
    }

    fn resolve_global_variable(
        &mut self,
        global_var: LLVMGlobalVariableRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        let global_variable = self.resolve_static_global_variable(global_var);

        let virt_reg = LirOperand::VirtualRegister(
            lir_function.allocate_virtual_register(arch::WORD_SIZE as u32),
        );

        let lea = LirInstruction::Lea(LirLea::new(
            global_variable,
            virt_reg.clone(),
            None,
            None,
            None,
        ));
        lir_function.append_instruction(lea);
        virt_reg
    }

    fn resolve_static_global_variable(&mut self, global_var: LLVMGlobalVariableRef) -> LirOperand {
        let global_variable_id = match self.llvm_global_var_to_lir_id.get(&global_var) {
            Some(global_variable_id) => *global_variable_id,
            None => {
                let id = LirGlobalVariableID::new(self.llvm_global_var_to_lir_id.len());
                let previous = self
                    .llvm_global_var_to_lir_id
                    .insert(global_var.clone(), id.clone());
                assert!(previous.is_none());

                // Create new global variable
                let identifier = global_var.identifier.clone();
                let ty = global_var.explicit_ty.clone();
                let size = ty.size().try_into().unwrap();
                let alignment = ty.alignment().try_into().unwrap();
                let initializer = match &global_var.initializer {
                    Some(initializer) => self.resolve_static_operand(initializer.clone()),
                    None => LirOperand::Null(global_var.typed().size()),
                };
                let initializer = Box::new(initializer);
                let constant = global_var.constant;
                let global = global_var.linkage == LLVMLinkageCode::External;
                let external = global_var.initializer.is_none();
                let global_variable = LirGlobalVariable::new(
                    identifier,
                    id,
                    size,
                    alignment,
                    initializer,
                    constant,
                    global,
                    external,
                );
                self.global_variables.push(global_variable);

                id
            }
        };

        LirOperand::GlobalVariable(global_variable_id)
    }

    /// Resolve a local variable.
    fn resolve_local_variable(
        &mut self,
        local_var: LLVMLocalVariableRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        if let Some(virt_reg) = self.local_var_to_operand.get(&local_var) {
            return virt_reg.clone();
        }

        // Check for register pairs
        if let LLVMType::Struct { tys, .. } = local_var.typed().as_ref() {
            if tys.len() == 2 {
                let llvm_first_ty = tys[0].clone();
                assert!(matches!(
                    llvm_first_ty.as_ref(),
                    LLVMType::Integer { .. }
                        | LLVMType::Pointer { .. }
                        | LLVMType::OpaquePointer { .. }
                ));
                let first_size = llvm_first_ty.size();

                let llvm_second_ty = tys[1].clone();
                assert!(matches!(
                    llvm_second_ty.as_ref(),
                    LLVMType::Integer { .. }
                        | LLVMType::Pointer { .. }
                        | LLVMType::OpaquePointer { .. }
                ));
                let second_size = llvm_second_ty.size();

                let operand = LirOperand::VirtualRegisterPair(
                    lir_function.allocate_virtual_register(first_size as u32),
                    lir_function.allocate_virtual_register(second_size as u32),
                );

                self.local_var_to_operand
                    .insert(local_var.clone(), operand.clone());

                return operand;
            }
        }

        let size = local_var.typed().as_ref().size();
        let operand = match size {
            1 | 2 | 4 | 8 => {
                LirOperand::VirtualRegister(lir_function.allocate_virtual_register(size as u32))
            }
            _ => panic!("Unsupported size of virtual register: {}", size),
        };

        self.local_var_to_operand
            .insert(local_var.clone(), operand.clone());
        operand
    }

    fn resolve_static_constant_null(&mut self, ty: LLVMTypeRef) -> LirOperand {
        match ty.as_ref().size() {
            1 => LirOperand::Immediate(LirImmediate::Imm8(0)),
            2 => LirOperand::Immediate(LirImmediate::Imm16(0)),
            4 => LirOperand::Immediate(LirImmediate::Imm32(0)),
            8 => LirOperand::Immediate(LirImmediate::Imm64(0)),
            size => LirOperand::Null(size),
        }
    }

    fn resolve_constant_immediate(
        &mut self,
        ty: LLVMTypeRef,
        value: isize,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        if let llvm_ir_parser::bitcode::r#type::Type::Integer { width } = ty.as_ref() {
            let width = *width;
            let immediate = match width {
                1 => LirOperand::Immediate(LirImmediate::Imm8(value as u8)),
                8 => LirOperand::Immediate(LirImmediate::Imm8(value as u8)),
                16 => LirOperand::Immediate(LirImmediate::Imm16(value as u16)),
                32 => LirOperand::Immediate(LirImmediate::Imm32(value as u32)),
                64 => LirOperand::Immediate(LirImmediate::Imm64(value as u64)),
                _ => panic!(),
            };

            // Check if an temporary variable is necessary
            let value = value as u64;
            let num_supported_bits = arch::SUPPORTED_IMMEDIATE_SIZE_INSTRUCTIONS * 8; // e.g.: 32
            if width > num_supported_bits {
                if arch::SUPPORTED_IMMEDIATE_SIGN_EXTENSION {
                    let num_bits = arch::WORD_SIZE * 8; // e.g.: 64
                    let num_sign_bits = num_bits - num_supported_bits + 1; // e.g.: 64 - 32 + 1 = 33
                    let num_rem_bits = num_bits - num_sign_bits; // e.g.: 64 - 33 = 31
                    let sign_bits = value >> num_rem_bits;
                    let sign_mask = (1 << num_sign_bits) - 1;

                    // Check if sign extendible
                    if sign_bits ^ sign_mask == 0 || sign_bits ^ sign_mask == sign_mask {
                        return immediate;
                    }
                }

                // Generate intermediate MOV
                let tmp = LirOperand::VirtualRegister(
                    lir_function.allocate_virtual_register(arch::WORD_SIZE as u32),
                );
                let mov = LirInstruction::Mov(LirMov::new(immediate, tmp.clone()));
                lir_function.append_instruction(mov);
                return tmp;
            }

            return immediate;
        }

        panic!();
    }

    fn resolve_static_constant_immediate(&mut self, ty: LLVMTypeRef, value: isize) -> LirOperand {
        if let llvm_ir_parser::bitcode::r#type::Type::Integer { width } = ty.as_ref() {
            match width {
                1 => return LirOperand::Immediate(LirImmediate::Imm8(value as u8)),
                8 => return LirOperand::Immediate(LirImmediate::Imm8(value as u8)),
                16 => return LirOperand::Immediate(LirImmediate::Imm16(value as u16)),
                32 => return LirOperand::Immediate(LirImmediate::Imm32(value as u32)),
                64 => return LirOperand::Immediate(LirImmediate::Imm64(value as u64)),
                _ => { /* Nothing to do here except from panicing */ }
            }
        }
        panic!();
    }

    fn resolve_static_constant_aggregate(
        &mut self,
        tys: LLVMTypeRef,
        values: &[LLVMOperand],
    ) -> LirOperand {
        let mut offset = 0;
        let mut blob = Vec::new();

        for (i, value) in values.iter().enumerate() {
            // Resolve operand
            let operand = match value {
                LLVMOperand::Constant(constant) => match &*constant.as_ref() {
                    llvm_ir_parser::bitcode::constant::Constant::Null { ty } => {
                        self.resolve_static_constant_null(ty.clone())
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Undef { ty } => {
                        self.resolve_static_constant_null(ty.clone())
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                        self.resolve_static_constant_immediate(ty.clone(), *value)
                    }
                    llvm_ir_parser::bitcode::constant::Constant::String { value, .. } => {
                        self.resolve_static_constant_string(value.clone())
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Aggregate { ty, values } => {
                        self.resolve_static_constant_aggregate(ty.clone(), &values[..])
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Data { ty, values } => {
                        self.resolve_static_constant_aggregate(ty.clone(), &values[..])
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Float { .. } => {
                        panic!("No support for floating-point values")
                    }
                    llvm_ir_parser::bitcode::constant::Constant::CeGep { .. }
                    | llvm_ir_parser::bitcode::constant::Constant::CeInboundsGep { .. } => {
                        let offset = LLVMOffset::calculate_const(&*constant.as_ref());
                        if !offset.is_constant() {
                            panic!("Unable to resolve non-constant CeGep: {}", constant);
                        }

                        let src = self.resolve_static_operand(offset.src().clone());
                        let global_var_id = match src {
                            LirOperand::GlobalVariable(global_var_id) => global_var_id,
                            _ => panic!("Unable to resolve source operand of CeGep: {}", src),
                        };
                        let displacement = isize::try_from(offset.displacement()).unwrap();
                        LirOperand::GlobalVariableWithOffset(global_var_id, displacement)
                    }
                    _ => todo!("{:?}", constant),
                },
                LLVMOperand::Function(function) => {
                    self.resolve_static_function(function.upgrade().unwrap())
                }
                LLVMOperand::GlobalVariable(global_var) => {
                    self.resolve_static_global_variable(global_var.clone())
                }
                LLVMOperand::LocalVariable(_) => panic!(),
                LLVMOperand::Metadata(_) => todo!(),
            };

            // Update offset based on type
            let total_size = tys.size();
            match &*tys.as_ref() {
                LLVMType::Array { .. } => {
                    blob.push(operand);

                    // XXX: In case of a constant array, we can simply output each operand one
                    // after another!
                }
                LLVMType::Struct { packed, tys, .. } => {
                    let size = tys[i].size();
                    let alignment = match packed {
                        true => 1,
                        false => tys[i].alignment(),
                    };

                    // Add padding
                    let rem = offset % alignment;
                    if rem != 0 {
                        for _ in 0..alignment - rem {
                            blob.push(LirOperand::Immediate(LirImmediate::Imm8(0)));
                            offset += 1;
                        }
                    };

                    // Add operand
                    blob.push(operand);
                    offset += size;

                    // Add padding (at end of struct)
                    if i == values.len() - 1 {
                        while offset < total_size {
                            blob.push(LirOperand::Immediate(LirImmediate::Imm8(0)));
                            offset += 1;
                        }
                    }
                }
                _ => panic!(),
            };
        }

        LirOperand::Blob(blob)
    }

    fn resovle_static_constant_data(&mut self, values: &[LLVMOperand]) -> LirOperand {
        let operands = values
            .iter()
            .map(|value| match value {
                LLVMOperand::Constant(constant) => self.resolve_static_constant(constant.clone()),
                LLVMOperand::Function(function) => {
                    self.resolve_static_function(function.upgrade().unwrap())
                }
                LLVMOperand::GlobalVariable(global_var) => {
                    self.resolve_static_global_variable(global_var.clone())
                }
                LLVMOperand::LocalVariable(_) => todo!(),
                LLVMOperand::Metadata(_) => todo!(),
            })
            .collect();
        LirOperand::Blob(operands)
    }

    fn resolve_static_constant_string(&mut self, value: String) -> LirOperand {
        LirOperand::String(value.clone())
    }

    fn resolve_constant(
        &mut self,
        constant: LLVMConstantRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        match &*constant.as_ref() {
            llvm_ir_parser::bitcode::constant::Constant::Null { ty } => {
                self.resolve_static_constant_null(ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Undef { ty } => {
                self.resolve_static_constant_null(ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Poison { ty } => {
                self.resolve_static_constant_null(ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                self.resolve_constant_immediate(ty.clone(), *value, lir_function)
            }
            llvm_ir_parser::bitcode::constant::Constant::Float { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Aggregate { ty, values } => {
                self.resolve_static_constant_aggregate(ty.clone(), &values[..])
            }
            llvm_ir_parser::bitcode::constant::Constant::String { value, .. } => {
                self.resolve_static_constant_string(value.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::CeBinop {
                opcode,
                left_src_operand,
                right_src_operand,
            } => {
                let dst_operand = LirOperand::VirtualRegister(
                    lir_function.allocate_virtual_register(usize::max(
                        left_src_operand.typed().size(),
                        right_src_operand.typed().size(),
                    ) as u32),
                );
                let left_src_operand = self.resolve_operand(left_src_operand.clone(), lir_function);
                let right_src_operand =
                    self.resolve_operand(right_src_operand.clone(), lir_function);

                let mov = LirInstruction::Mov(LirMov::new(left_src_operand, dst_operand.clone()));
                lir_function.append_instruction(mov);
                let src_operand = right_src_operand;

                match opcode {
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
                        let sub =
                            LirInstruction::Sub(LirSub::new(src_operand, dst_operand.clone()));
                        lir_function.append_instruction(sub);
                        dst_operand
                    }
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Mul => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Shl => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Lshr => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Ashr => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::And => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Or => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Xor => todo!(),
                }
            }
            llvm_ir_parser::bitcode::constant::Constant::CeCast {
                opcode, operand, ..
            } => {
                let operand = self.resolve_operand(operand.clone(), lir_function);
                match opcode {
                    LLVMCastOpcode::Trunc => todo!(),
                    LLVMCastOpcode::ZExt => todo!(),
                    LLVMCastOpcode::SExt => todo!(),
                    LLVMCastOpcode::FpToUi => todo!(),
                    LLVMCastOpcode::FpToSi => todo!(),
                    LLVMCastOpcode::UiToFp => todo!(),
                    LLVMCastOpcode::SiToFp => todo!(),
                    LLVMCastOpcode::FpTrunc => todo!(),
                    LLVMCastOpcode::FpExt => todo!(),
                    LLVMCastOpcode::PtrToInt => match operand {
                        LirOperand::Immediate(_) => operand,
                        LirOperand::VirtualRegister(_) => operand,
                        _ => panic!(),
                    },
                    LLVMCastOpcode::IntToPtr => match operand {
                        LirOperand::Immediate(_) => operand,
                        LirOperand::VirtualRegister(_) => operand,
                        _ => panic!(),
                    },
                    LLVMCastOpcode::BitCast => todo!(),
                    LLVMCastOpcode::AddrspaceCast => todo!(),
                }
            }
            llvm_ir_parser::bitcode::constant::Constant::CeGep {
                base_ty,
                src_operand,
                offsets,
                ..
            } => self.resolve_gep(
                lir_function,
                base_ty.clone(),
                src_operand.clone(),
                None,
                &offsets[..],
            ),
            llvm_ir_parser::bitcode::constant::Constant::CeInboundsGep {
                base_ty,
                src_operand,
                offsets,
                ..
            } => self.resolve_gep(
                lir_function,
                base_ty.clone(),
                src_operand.clone(),
                None,
                &offsets[..],
            ),
            llvm_ir_parser::bitcode::constant::Constant::Data { values, .. } => {
                let blob = values
                    .iter()
                    .map(|value| self.resolve_operand(value.clone(), lir_function))
                    .collect();
                LirOperand::Blob(blob)
            }
            llvm_ir_parser::bitcode::constant::Constant::Inlineasm { .. } => todo!(),
        }
    }

    fn resolve_static_constant(&mut self, constant: LLVMConstantRef) -> LirOperand {
        match &*constant.as_ref() {
            llvm_ir_parser::bitcode::constant::Constant::Null { ty } => {
                self.resolve_static_constant_null(ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Undef { ty } => {
                self.resolve_static_constant_null(ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Poison { ty } => {
                self.resolve_static_constant_null(ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                self.resolve_static_constant_immediate(ty.clone(), *value)
            }
            llvm_ir_parser::bitcode::constant::Constant::Aggregate { ty, values } => {
                self.resolve_static_constant_aggregate(ty.clone(), &values[..])
            }
            llvm_ir_parser::bitcode::constant::Constant::String { value, .. } => {
                self.resolve_static_constant_string(value.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Data { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Float { .. } => {
                panic!("No support for floating-point values")
            }
            llvm_ir_parser::bitcode::constant::Constant::CeBinop { .. } => {
                panic!("No support for constant operation")
            }
            llvm_ir_parser::bitcode::constant::Constant::CeCast { .. } => {
                panic!("No support for constant operation")
            }
            llvm_ir_parser::bitcode::constant::Constant::CeGep { .. } => {
                panic!("No support for constant operation")
            }
            llvm_ir_parser::bitcode::constant::Constant::CeInboundsGep { .. } => {
                panic!("No support for constant operation")
            }
            llvm_ir_parser::bitcode::constant::Constant::Inlineasm { .. } => {
                panic!("No support for inline assembly")
            }
        }
    }

    fn resolve_gep(
        &mut self,
        lir_function: &mut LirFunction,
        base_ty: LLVMTypeRef,
        src_operand: LLVMOperand,
        dst_operand: Option<LirOperand>,
        offsets: &[LLVMOperand],
    ) -> LirOperand {
        let num_offsets = offsets.len();

        // Get more accurate representation of the type
        let mut ty = match src_operand.typed().as_ref() {
            LLVMType::Pointer { .. } => LLVMTypeRef::new(LLVMType::Pointer {
                ty: base_ty.clone(),
                addr_space: 0,
            }),
            LLVMType::OpaquePointer { .. } => LLVMTypeRef::new(LLVMType::Pointer {
                ty: base_ty.clone(),
                addr_space: 0,
            }),
            _ => base_ty.clone(),
        };

        // Loop till all offsets are processed
        let mut src = self.resolve_operand(src_operand.clone(), lir_function);
        let mut index: Option<LirOperand> = None;
        let mut scale: Option<LirImmediate> = None;
        let mut displacement: Option<LirImmediate> = None;
        for (i, offset) in offsets.iter().enumerate() {
            let mut next_index: Option<LirOperand> = None;
            let mut next_scale: Option<LirImmediate> = None;
            let mut next_displacement: Option<LirImmediate> = None;
            match ty.as_ref() {
                LLVMType::Pointer {
                    ty: next_ty,
                    addr_space: _,
                } => {
                    match offset {
                        LLVMOperand::Constant(constant) => {
                            // Try to calculate scaled index
                            match constant.as_ref() {
                                LLVMConstant::Null { ty: _ } => {
                                    // Nothing to do here!
                                }
                                LLVMConstant::Integer { ty: _, value } => {
                                    next_index = Some(LirOperand::Immediate(
                                        LirImmediate::try_from(*value)
                                            .unwrap_or(LirImmediate::Imm64(*value as u64)),
                                    ));
                                    next_scale = Some(LirImmediate::from(next_ty.size()));
                                }
                                _ => panic!(
                                    "Did not expect {} as input type of getelementptr instruction",
                                    ty
                                ),
                            }
                        }
                        LLVMOperand::GlobalVariable(_) => todo!(),
                        LLVMOperand::LocalVariable(local_var) => {
                            let element_size = next_ty.size();
                            match element_size {
                                1 | 2 | 4 | 8 => {
                                    // Implement array accesss either as scaled index
                                    next_scale = Some(LirImmediate::from(next_ty.size()));
                                    next_index = Some(self.resolve_operand(
                                        LLVMOperand::LocalVariable(local_var.clone()),
                                        lir_function,
                                    ));
                                }
                                _ => {
                                    // Implement array access using addition/multiplication

                                    // Step 1: shift = element_size
                                    let shift = LirOperand::VirtualRegister(
                                        lir_function
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mov = LirInstruction::Mov(LirMov::new(
                                        LirOperand::Immediate(LirImmediate::Imm32(
                                            element_size as u32,
                                        )),
                                        shift,
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mov);

                                    // Step 2: shift *= local_var
                                    let shift = LirOperand::VirtualRegister(
                                        lir_function
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mul = LirInstruction::Mul(LirMul::new(
                                        self.resolve_local_variable(
                                            local_var.clone(),
                                            lir_function,
                                        ),
                                        shift.clone(),
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mul);

                                    // Step 3: dst = src + shift
                                    let dst = LirOperand::VirtualRegister(
                                        lir_function.allocate_virtual_register(8u32),
                                    );
                                    let lea = LirLea::new(
                                        src.clone(),
                                        dst.clone(),
                                        Some(shift),
                                        Some(LirImmediate::Imm8(1)),
                                        None,
                                    );
                                    log::trace!(
                                        "Lowered getelementptr instruction (based on {}) to '{}'",
                                        src_operand,
                                        lea
                                    );

                                    lir_function
                                        .curr_basic_block_mut()
                                        .append_instruction(LirInstruction::Lea(lea));

                                    // Step 4: src = dst
                                    src = dst;
                                }
                            }
                        }
                        _ => panic!(
                            "Did not expect {} as operand of getelementptr instruction",
                            offset
                        ),
                    }

                    // Update type
                    ty = next_ty.clone();
                }
                LLVMType::Array {
                    len: _,
                    ty: next_ty,
                } => {
                    match offset {
                        LLVMOperand::Constant(constant) => {
                            // Try to calculate index
                            match constant.as_ref() {
                                LLVMConstant::Null { ty: _ } => {
                                    // Nothing to do here!
                                }
                                LLVMConstant::Integer { ty: _, value } => {
                                    let index = *value;

                                    // Implement array accesss either as scaled index
                                    // or as displacement
                                    let element_size = next_ty.size();
                                    match element_size {
                                        1 | 2 | 4 | 8 => {
                                            // Try to calculate scaled index
                                            next_scale = Some(LirImmediate::from(next_ty.size()));
                                            next_index = Some(LirOperand::Immediate(
                                                LirImmediate::try_from(*value)
                                                    .unwrap_or(LirImmediate::Imm64(*value as u64)),
                                            ));
                                        }
                                        _ => {
                                            // Try to calculate displacement
                                            let raw_next_displacement =
                                                index * isize::try_from(element_size).unwrap();
                                            next_displacement = Some(
                                                LirImmediate::try_from(raw_next_displacement)
                                                    .unwrap_or(LirImmediate::Imm64(
                                                        raw_next_displacement as u64,
                                                    )),
                                            );
                                        }
                                    }
                                }
                                _ => panic!(
                                    "Did not expect {} as input type of getelementptr instruction",
                                    ty
                                ),
                            };
                        }
                        LLVMOperand::GlobalVariable(_) => todo!(),
                        LLVMOperand::LocalVariable(local_var) => {
                            // Implement array accesss either as scaled index
                            // or using addition/multiplications
                            let element_size = next_ty.size();
                            match element_size {
                                1 | 2 | 4 | 8 => {
                                    // Try to calculate scaled index
                                    next_scale = Some(LirImmediate::from(next_ty.size()));
                                    next_index = Some(self.resolve_operand(
                                        LLVMOperand::LocalVariable(local_var.clone()),
                                        lir_function,
                                    ));
                                }
                                _ => {
                                    // Implement array access using addition/multiplication

                                    // Step 1: shift = element_size
                                    let shift = LirOperand::VirtualRegister(
                                        lir_function
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mov = LirInstruction::Mov(LirMov::new(
                                        LirOperand::Immediate(LirImmediate::Imm32(
                                            element_size as u32,
                                        )),
                                        shift,
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mov);

                                    // Step 2: shift *= local_var
                                    let shift = LirOperand::VirtualRegister(
                                        lir_function
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mul = LirInstruction::Mul(LirMul::new(
                                        self.resolve_local_variable(
                                            local_var.clone(),
                                            lir_function,
                                        ),
                                        shift.clone(),
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mul);

                                    // Step 3: dst = src + shift
                                    let dst = LirOperand::VirtualRegister(
                                        lir_function.allocate_virtual_register(8u32),
                                    );
                                    let lea = LirLea::new(
                                        src.clone(),
                                        dst.clone(),
                                        Some(shift),
                                        Some(LirImmediate::Imm8(1)),
                                        None,
                                    );
                                    log::trace!(
                                        "Lowered getelementptr instruction (based on {}) to '{}'",
                                        src_operand,
                                        lea
                                    );

                                    lir_function
                                        .curr_basic_block_mut()
                                        .append_instruction(LirInstruction::Lea(lea));

                                    // Step 4: src = dst
                                    src = dst;
                                }
                            }
                        }
                        _ => panic!(
                            "Did not expect {} as operand of getelementptr instruction",
                            offset
                        ),
                    }

                    // Update type
                    ty = next_ty.clone();
                }
                LLVMType::Struct {
                    name: _,
                    packed,
                    tys,
                } => {
                    let mut next_ty = ty.clone();
                    let offset = match offset {
                        LLVMOperand::Constant(constant) => {
                            // Try to calculate scaled index
                            match constant.as_ref() {
                                LLVMConstant::Null { ty: _ } => 0,
                                LLVMConstant::Integer { ty: _, value } => {
                                    usize::try_from(*value).unwrap()
                                }
                                _ => panic!(
                                    "Did not expect {} as input type of getelementptr instruction",
                                    ty
                                ),
                            }
                        }
                        _ => panic!(
                            "Did not expect {} as operand of getelementptr instruction",
                            offset
                        ),
                    };

                    let struct_size = ty.size();
                    let struct_alignment = ty.alignment();

                    // Skip preceeding struct members
                    let mut displacement = 0;
                    for i in 0..=offset {
                        // Update ty
                        next_ty = tys[i].clone();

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
                    let size = tys[offset].size();
                    let alignment = tys[offset].alignment();
                    if !packed {
                        // Meet required alignment
                        assert!(alignment <= struct_alignment);
                        displacement = (displacement + alignment - 1) & !(alignment - 1);
                    }
                    assert!(displacement + size <= struct_size);

                    next_displacement = match next_displacement {
                        Some(curr_displacement) => {
                            let curr_displacement = match curr_displacement {
                                LirImmediate::Imm8(imm) => imm as usize,
                                LirImmediate::Imm16(imm) => imm as usize,
                                LirImmediate::Imm32(imm) => imm as usize,
                                LirImmediate::Imm64(imm) => imm as usize,
                            };
                            Some(LirImmediate::Imm64(
                                (displacement + curr_displacement) as u64,
                            ))
                        }
                        None => Some(LirImmediate::Imm64(displacement as u64)),
                    };

                    ty = next_ty;
                }
                LLVMType::OpaquePointer { addr_space: _ } => todo!(),
                _ => panic!(
                    "Did not expect {} as input type of getelementptr instruction",
                    ty
                ),
            }

            // Check if a new `lea` instruction is necessary
            if index.is_some() && next_index.is_some()
                || scale.is_some() && next_scale.is_some()
                || displacement.is_some() && next_displacement.is_some()
            {
                let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(8u32));

                // Generate lea instruction
                let lea = LirLea::new(
                    src.clone(),
                    dst.clone(),
                    index.clone(),
                    scale.clone(),
                    displacement.clone(),
                );
                log::trace!(
                    "Lowered getelementptr instruction (based on {}) to '{}'",
                    src_operand,
                    lea
                );

                lir_function
                    .curr_basic_block_mut()
                    .append_instruction(LirInstruction::Lea(lea));

                // Upddate src
                src = dst;
            }

            // Check if final `lea` instruction is necessary
            if i == num_offsets - 1 {
                let dst = match dst_operand {
                    Some(dst) => dst,
                    None => LirOperand::VirtualRegister(
                        lir_function.allocate_virtual_register(arch::WORD_SIZE as u32),
                    ),
                };
                // Generate lea instruction
                let lea = LirLea::new(
                    src.clone(),
                    dst.clone(),
                    next_index,
                    next_scale,
                    next_displacement,
                );
                log::trace!(
                    "Lowered getelementptr instruction (based on {}) to '{}'",
                    src_operand,
                    lea
                );

                lir_function
                    .curr_basic_block_mut()
                    .append_instruction(LirInstruction::Lea(lea));
                return dst;
            }

            // Update state
            index = next_index;
            scale = next_scale;
            displacement = next_displacement;
        }

        panic!("Unexpected getelementptr instructions without a single offset");
    }

    fn reslove_ordering(ordering: LLVMOrdering) -> LirOrdering {
        match ordering {
            LLVMOrdering::NotAtomic => todo!(),
            LLVMOrdering::Unordered => LirOrdering::Relaxed,
            LLVMOrdering::Monotonic => LirOrdering::Relaxed,
            LLVMOrdering::Acquire => LirOrdering::Acquire,
            LLVMOrdering::Release => LirOrdering::Release,
            LLVMOrdering::AcqRel => LirOrdering::AcquireRelease,
            LLVMOrdering::SeqCst => LirOrdering::SeqentialConsistency,
        }
    }

    fn resolve_metadata_location(
        &mut self,
        jit: &Compiler<Alloc, Asm>,
        metadata: LLVMMetadataRef,
    ) -> DebugLocation {
        if let LLVMMetadata::DebugLocation {
            line,
            column,
            scope,
            ..
        } = &*metadata.as_ref()
        {
            let scope = jit.bitcode.get_metadata_by_id(*scope);
            if let LLVMMetadata::Subprogram { file, .. } = &*scope.as_ref() {
                let file = jit.bitcode.get_metadata_by_id(file.unwrap());
                if let LLVMMetadata::File {
                    file, directory, ..
                } = &*file.as_ref()
                {
                    if let (
                        LLVMMetadata::String { string: directory },
                        LLVMMetadata::String { string: file },
                    ) = (&*directory.as_ref(), &*file.as_ref())
                    {
                        let file = alloc::format!("{}/{}", directory, file);
                        return self.debug_state.create_location(file, *line, *column);
                    }
                }
            }

            if let LLVMMetadata::LexicalBlock { file, .. } = &*scope.as_ref() {
                let file = jit.bitcode.get_metadata_by_id(file.unwrap());
                if let LLVMMetadata::File {
                    file, directory, ..
                } = &*file.as_ref()
                {
                    if let (
                        LLVMMetadata::String { string: directory },
                        LLVMMetadata::String { string: file },
                    ) = (&*directory.as_ref(), &*file.as_ref())
                    {
                        let file = alloc::format!("{}/{}", directory, file);
                        return self.debug_state.create_location(file, *line, *column);
                    }
                }
            }
        }

        if let LLVMMetadata::Subprogram { scope, line, .. } = &*metadata.as_ref() {
            let scope = jit.bitcode.get_metadata_by_id(*scope);
            if let LLVMMetadata::File {
                file, directory, ..
            } = &*scope.as_ref()
            {
                if let (
                    LLVMMetadata::String { string: directory },
                    LLVMMetadata::String { string: file },
                ) = (&*directory.as_ref(), &*file.as_ref())
                {
                    let file = alloc::format!("{}/{}", directory, file);
                    return self.debug_state.create_location(file, *line, 0);
                }
            }
        }

        panic!("Unsupported location metadata: {}", metadata);
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for LoweringPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::Lowering]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let target_function_identifier = match &target {
            PassTarget::Bitcode(function_identifier) => function_identifier,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::Lowering
            ),
        };

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::Lowering,
            target_function_identifier
        );

        //
        // Step 0: Lower global variables
        //
        log::trace!("Lower functions");
        for global_variable in jit.bitcode.global_variables.iter() {
            self.resolve_static_global_variable(global_variable.clone());
        }

        //
        // Step 1: Lower functions
        //
        log::trace!("Lower functions");
        let mut new_target = None;
        for llvm_function in jit.bitcode.declared_functions.iter() {
            let identifier = llvm_function.as_ref().identifier.clone();

            let is_target = identifier == *target_function_identifier;
            if let Some(index) = self.llvm_function_to_lir_index.get(llvm_function) {
                if self.functions.contains(index) || jit.lowered_functions.contains(index) {
                    if !is_target {
                        // Skipping function due to...
                        // ... being already processed.
                        // ... targeted.
                        continue;
                    }
                }
            }

            // Create empty lowered function.
            let index = match self.resolve_static_function(llvm_function.clone()) {
                LirOperand::Function(function_index) => function_index,
                _ => panic!(),
            };
            let mut lir_function = LirFunction::new(identifier, index);

            // Update visibility of function
            lir_function.mark_as_global(llvm_function.linkage != LLVMLinkageCode::Internal);

            // Update debugging location
            if let Some(metadata) = &llvm_function.metadata {
                let metadata = jit.bitcode.get_metadata_by_id(*metadata);
                let debug_location = self.resolve_metadata_location(jit, metadata);
                lir_function.set_debug_loc(Some(debug_location));
            }

            // Mark function as variadic (if necessary)
            lir_function.mark_as_variadic(llvm_function.variadic);

            // Allocate a label for each basic block
            let mut basic_block_id_to_label = BTreeMap::from_iter(
                llvm_function
                    .basic_blocks
                    .iter()
                    .map(|bb| (bb.get_id(), lir_function.allocate_label())),
            );

            // Update target
            if is_target {
                assert!(new_target.is_none());
                new_target = Some(PassTarget::Lowered(lir_function.get_idx()));
            }

            // In case of prototype: skip lowering of instructions
            if llvm_function.prototype {
                lir_function.mark_as_external(true);

                // Add lowered function
                let unique = self.functions.insert(lir_function);
                assert!(unique);

                continue;
            }

            // Allocate a virtual register for each parameter
            let label = lir_function.allocate_label();
            lir_function.create_basic_block(label);
            for (i, parameter) in llvm_function.parameters.iter().enumerate() {
                let param_virt_reg =
                    lir_function.allocate_virtual_register(parameter.size() as u32);
                lir_function.mark_as_virt_parameter_register(param_virt_reg.clone(), i);

                let src = LirOperand::VirtualRegister(param_virt_reg);
                let dst = self.resolve_local_variable(parameter.clone(), &mut lir_function);

                let mov = LirInstruction::Mov(LirMov::new(src, dst));
                log::trace!("Move parameter to destination: {}", mov);

                lir_function.append_instruction(mov);
            }
            let label = LirOperand::Label(
                *basic_block_id_to_label
                    .get(&llvm_function.basic_blocks.first().unwrap().get_id())
                    .unwrap(),
            );
            let jmp = LirInstruction::Jmp(LirJmp::new_unconditional(label));
            lir_function.append_instruction(jmp);

            //
            // Step 2: Lower instructions
            //
            log::trace!("Lower instructions");
            for basic_block in llvm_function.basic_blocks.iter() {
                // Get label of basic block
                let label = *basic_block_id_to_label.get(&basic_block.get_id()).unwrap();

                // Create a new basic block
                lir_function.create_basic_block(label);

                for instruction in basic_block.instructions.iter() {
                    let location = match instruction.get_debug_info() {
                        Some(debug_info) => {
                            Some(self.resolve_metadata_location(jit, debug_info.clone()))
                        }
                        None => None,
                    };

                    match &*instruction.as_ref() {
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Alloca(instruction) => {
                            let size = instruction.ty.as_ref().size() as u32;
                            let alignment = instruction.alignment as u32;

                            let operand = LirOperand::LocalVariable(lir_function.allocate_symbol(size, alignment));
                            match &instruction.dst_operand {
                                LLVMOperand::LocalVariable(local_var) => {
                                    self.local_var_to_operand.insert(local_var.clone(), operand.clone());
                                }
                                _ => panic!("Destination of alloca must be local variable!")
                            };

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                operand
                            );
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Store(store) => {
                            let src = self.resolve_operand(store.src_operand.clone(), &mut lir_function);
                            let dst = match self.resolve_operand(store.dst_operand.clone(), &mut lir_function) {
                                LirOperand::VirtualRegister(virt_reg) => LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg, size: store.src_operand.typed().size() as u32}),
                                dst => dst,
                            };

                            let mut mov = LirInstruction::Mov(LirMov::new(src, dst));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                store,
                                mov
                            );

                            mov.set_debug_loc(location.clone());
                            lir_function.append_instruction(mov);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Load(load) => {
                            let src = match self.resolve_operand(load.src_operand.clone(), &mut lir_function) {
                                LirOperand::VirtualRegister(virt_reg) => LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg, size: load.dst_operand.typed().size() as u32}),
                                src => src,
                            };
                            let dst = self.resolve_operand(load.dst_operand.clone(), &mut lir_function);

                            match (src, dst) {
                                (LirOperand::LocalVariable(src), LirOperand::VirtualRegister(dst)) => {
                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::LocalVariable(src), LirOperand::VirtualRegister(dst)));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );

                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }
                                (LirOperand::VirtualRegisterIndirect(src), LirOperand::VirtualRegister(dst)) => {
                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(src), LirOperand::VirtualRegister(dst)));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );

                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }
                                (LirOperand::LocalVariable(src), LirOperand::VirtualRegisterPair(dst_a, dst_b)) => {
                                    let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                                    let mut lea = LirInstruction::Lea(LirLea::new(LirOperand::LocalVariable(src.clone()), LirOperand::VirtualRegister(tmp.clone()), None, None, Some(LirImmediate::Imm8(0))));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        lea
                                    );
                                    lea.set_debug_loc(location.clone());
                                    lir_function.append_instruction(lea);

                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: tmp, size: dst_a.size() as u32}), LirOperand::VirtualRegister(dst_a.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);

                                    let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                                    let mut lea = LirInstruction::Lea(LirLea::new(LirOperand::LocalVariable(src), LirOperand::VirtualRegister(tmp.clone()), None, None, Some(LirImmediate::Imm8(dst_a.size() as u8))));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        lea
                                    );
                                    lea.set_debug_loc(location.clone());
                                    lir_function.append_instruction(lea);

                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: tmp, size: dst_b.size() as u32}), LirOperand::VirtualRegister(dst_b.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }
                                (LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: src, size}), LirOperand::VirtualRegisterPair(dst_a, dst_b)) => {
                                    assert!(size as usize == dst_a.size() + dst_b.size());
                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: src.clone(), size: dst_a.size() as u32}), LirOperand::VirtualRegister(dst_a.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);

                                    let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                                    let mut lea = LirInstruction::Lea(LirLea::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: src, size}), LirOperand::VirtualRegister(tmp.clone()), None, None, Some(LirImmediate::Imm8(dst_a.size() as u8))));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        lea
                                    );
                                    lea.set_debug_loc(location.clone());
                                    lir_function.append_instruction(lea);

                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: tmp, size: dst_b.size() as u32}), LirOperand::VirtualRegister(dst_b.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }
                                (src, dst) => panic!("Unexpected source/destination combination for MOV: {}/{} ({})", src, dst, instruction),
                            }
                        }

                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Ret(ret) => {
                            let mut instruction = match &ret.operand {
                                Some(operand) => {
                                    let operand = self.resolve_operand(operand.clone(), &mut lir_function);

                                    // XXX: Generate immediate mov instruction (to satisfy register
                                    // contraints of x86)
                                    let tmp = match &operand {
                                        LirOperand::VirtualRegister(_) | LirOperand::Immediate(_) => {
                                            let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(operand.try_size().unwrap() as _));
                                            let mut mov = LirInstruction::Mov(LirMov::new(operand.clone(), tmp.clone()));
                                            log::trace!(
                                                "Lowered '{}' to '{}' (as preparation)",
                                                instruction,
                                                mov
                                            );
                                            mov.set_debug_loc(location.clone());
                                            lir_function.append_instruction(mov);
                                            tmp
                                        }
                                        LirOperand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                                            let tmp_a = lir_function.allocate_virtual_register(virt_reg_a.size() as _);
                                            let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegister(virt_reg_a.clone()), LirOperand::VirtualRegister(tmp_a.clone())));
                                            log::trace!(
                                                "Lowered '{}' to '{}' (as preparation)",
                                                instruction,
                                                mov
                                            );
                                            mov.set_debug_loc(location.clone());
                                            lir_function.append_instruction(mov);

                                            let tmp_b = lir_function.allocate_virtual_register(virt_reg_b.size() as _);
                                            let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegister(virt_reg_b.clone()), LirOperand::VirtualRegister(tmp_b.clone())));
                                            log::trace!(
                                                "Lowered '{}' to '{}' (as preparation)",
                                                instruction,
                                                mov
                                            );
                                            mov.set_debug_loc(location.clone());
                                            lir_function.append_instruction(mov);

                                            LirOperand::VirtualRegisterPair(tmp_a, tmp_b)
                                        }
                                        _ => panic!("Unexpected operand for RET: {}", operand),
                                    };

                                    LirInstruction::Ret(LirRet::new(Some(tmp)))
                                }
                                None => LirInstruction::Ret(LirRet::new(None)),
                            };

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                ret,
                                instruction
                            );

                            instruction.set_debug_loc(location.clone());
                            lir_function.append_instruction(instruction);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Call(instruction) => {
                            if let LLVMOperand::Function(function) = &instruction.func {
                                // Skip LLVM lifetime intrinsics
                                if function.upgrade().unwrap().identifier.starts_with("llvm.lifetime") {
                                    continue;
                                }

                                // Skip LLVM debug intrinsics
                                if function.upgrade().unwrap().identifier.starts_with("llvm.dbg") {
                                    continue;
                                }
                            }

                            // XXX: Hacky workaround for compiler barrieres
                            //
                            // Currently, no optimizations are implemented which alter the order of
                            // instructions. Thus, all compiler barrieres can be ignored!
                            if let LLVMOperand::Constant(llvm_constant) = &instruction.func {
                                if let llvm_ir_parser::bitcode::constant::Constant::Inlineasm { asm_string, constraints_string, ..  } = &*llvm_constant.as_ref() {
                                    if asm_string == "" {
                                        if constraints_string == "~{memory},~{dirflag},~{fpsr},~{flags}" {
                                            log::warn!("Ignoring compiler barrier: {}", instruction.func);
                                            continue;
                                        }
                                    }
                                }
                            }

                            // Parse operands
                            let (dst, dst_tmp) = match instruction.dst_operand.as_ref(){
                                Some(dst) => {
                                    let dst = self.resolve_operand(dst.clone(), &mut lir_function);
                                    let tmp = match &dst {
                                        LirOperand::VirtualRegister(virt_reg) => {
                                            LirOperand::VirtualRegister(lir_function.allocate_virtual_register(virt_reg.size))
                                        }
                                        LirOperand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                                            let tmp_a = lir_function.allocate_virtual_register(virt_reg_a.size);
                                            let tmp_b = lir_function.allocate_virtual_register(virt_reg_b.size);
                                            LirOperand::VirtualRegisterPair(tmp_a, tmp_b)
                                        }
                                        _ => panic!(),
                                    };
                                    (Some(dst), Some(tmp))
                                }
                                None => (None, None),
                            };
                            let mut parameters = Vec::new();
                            // TODO: Move parameters accoring to calling convention to registers
                            for parameter in instruction.parameters.iter() {
                                match parameter {
                                    LLVMOperand::Function(func) => {
                                        // Generate immediate mov instruction
                                        let src = self.resolve_operand(LLVMOperand::Function(func.clone()), &mut lir_function);
                                        let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(arch::WORD_SIZE as u32));
                                        let mut lea = LirInstruction::Lea(LirLea::new(src, dst.clone(), None, None, None));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            lea
                                        );
                                        lea.set_debug_loc(location.clone());
                                        lir_function.append_instruction(lea);
                                        parameters.push(dst);
                                    }
                                    LLVMOperand::Constant(constant) => {
                                        let src = self.resolve_constant(constant.clone(), &mut lir_function);
                                        let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(constant.size() as u32));

                                        // Generate immediate mov instruction
                                        let mut mov = LirInstruction::Mov(LirMov::new(src.clone(), dst.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        parameters.push(dst);
                                    }
                                    LLVMOperand::GlobalVariable(_) | LLVMOperand::LocalVariable(_) => {
                                        let parameter = self.resolve_operand(parameter.clone(), &mut lir_function);
                                        let parameter = match parameter {
                                            LirOperand::LocalVariable(_) => {
                                                let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(arch::WORD_SIZE as u32));
                                                let src = parameter;

                                                // Generate immediate mov instruction
                                                let mut lea = LirInstruction::Lea(LirLea::new(src, dst.clone(), None, None, None));
                                                log::trace!(
                                                    "Lowered '{}' to '{}' (as preparation)",
                                                    instruction,
                                                    lea
                                                );
                                                lea.set_debug_loc(location.clone());
                                                lir_function.append_instruction(lea);
                                                dst
                                            }
                                            LirOperand::VirtualRegister(_) => {
                                                let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(parameter.try_size().unwrap() as u32));
                                                let src = parameter;

                                                // Generate immediate mov instruction
                                                let mut mov = LirInstruction::Mov(LirMov::new(src, dst.clone()));
                                                log::trace!(
                                                    "Lowered '{}' to '{}' (as preparation)",
                                                    instruction,
                                                    mov
                                                );
                                                mov.set_debug_loc(location.clone());
                                                lir_function.append_instruction(mov);
                                                dst
                                            }
                                            LirOperand::GlobalVariable(_) => todo!(),
                                            LirOperand::Function(_) => todo!(),
                                            LirOperand::Immediate(_) => todo!(),
                                            LirOperand::VirtualRegisterIndirect(_) => todo!(),
                                            _ => panic!(),
                                        };
                                        parameters.push(parameter);
                                    }
                                    LLVMOperand::Metadata(_) => todo!(),
                                }
                            }
                            let target = match &instruction.func {
                                LLVMOperand::Function(func) => self.resolve_static_function(func.upgrade().unwrap()),
                                _ => self.resolve_operand(instruction.func.clone(), &mut lir_function),
                            };

                            // Generate call instruction
                            let mut call = LirInstruction::Call(LirCall::new(parameters.into_iter(), target, dst_tmp.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                call
                            );

                            call.set_debug_loc(location.clone());
                            lir_function.append_instruction(call);

                            // Generate immediate mov instruction
                            match (dst, dst_tmp) {
                                (Some(LirOperand::VirtualRegister(dst)), Some(LirOperand::VirtualRegister(dst_tmp))) => {
                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegister(dst_tmp), LirOperand::VirtualRegister(dst)));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }

                                (Some(LirOperand::VirtualRegisterPair(dst_a, dst_b)), Some(LirOperand::VirtualRegisterPair(dst_tmp_a, dst_tmp_b))) => {
                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegister(dst_tmp_a), LirOperand::VirtualRegister(dst_a)));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);

                                    let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegister(dst_tmp_b), LirOperand::VirtualRegister(dst_b)));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }
                                (None, None) => { /* Nothing to do here! */ }
                                _ => panic!(),
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::ICmp(instruction) => {
                            let left_src = self.resolve_operand(instruction.left_src_operand.clone(), &mut lir_function);
                            let right_src = self.resolve_operand(instruction.right_src_operand.clone(), &mut lir_function);
                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);


                            let predicate = match instruction.kind {
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpEq => LirPredicate::Eq,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpNe => LirPredicate::Ne,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUgt => LirPredicate::UGt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUge => LirPredicate::UGe,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUlt => LirPredicate::ULt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUle => LirPredicate::ULe,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSgt => LirPredicate::SGt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSge => LirPredicate::SGe,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSlt => LirPredicate::SLt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSle => LirPredicate::SLe,
                                _ => panic!(),
                            };

                            // Generate cmp instruction
                            let mut cmp = LirInstruction::Cmp(LirCmp::new(left_src, right_src, Some(dst), predicate));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                cmp
                            );

                            cmp.set_debug_loc(location.clone());
                            lir_function.append_instruction(cmp);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Br(instruction) => {
                            if let Some(basic_block_id) = instruction.dst_label {
                                let label = basic_block_id_to_label.get(&basic_block_id).unwrap().clone();

                                // Generate jmp instruction
                                let mut jmp = LirInstruction::Jmp(LirJmp::new_unconditional(LirOperand::Label(label)));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );

                                jmp.set_debug_loc(location.clone());
                                lir_function.append_instruction(jmp);
                                continue;
                            } else if let (Some(condition), Some(true_basic_block_id), Some(false_basic_block_id)) = (instruction.condition.clone(), instruction.if_true_dst_label, instruction.if_false_dst_label) {
                                let true_label = basic_block_id_to_label.get_mut(&true_basic_block_id).unwrap().clone();
                                let false_label = basic_block_id_to_label.get_mut(&false_basic_block_id).unwrap().clone();
                                let condition = match self.resolve_operand(condition, &mut lir_function) {
                                    LirOperand::Immediate(immediate) => {
                                        let non_zero = match immediate {
                                            LirImmediate::Imm8(immediate) => immediate != 0,
                                            LirImmediate::Imm16(immediate) => immediate != 0,
                                            LirImmediate::Imm32(immediate) => immediate != 0,
                                            LirImmediate::Imm64(immediate) => immediate != 0,
                                        };

                                        if non_zero {
                                            // Generate jmp instruction
                                            let mut jmp = LirInstruction::Jmp(LirJmp::new_unconditional(LirOperand::Label(true_label)));
                                            log::trace!(
                                                "Lowered '{}' to '{}'",
                                                instruction,
                                                jmp
                                            );
                                            jmp.set_debug_loc(location.clone());
                                            lir_function.append_instruction(jmp);
                                        } else {
                                            // Generate jmp instruction
                                            let mut jmp = LirInstruction::Jmp(LirJmp::new_unconditional(LirOperand::Label(true_label)));
                                            log::trace!(
                                                "Lowered '{}' to '{}'",
                                                instruction,
                                                jmp
                                            );
                                            jmp.set_debug_loc(location.clone());
                                            lir_function.append_instruction(jmp);
                                        };
                                        continue;
                                    }
                                    LirOperand::Null(_) => todo!(),
                                    condition => condition,
                                };

                                // Generate first jmp instruction
                                let mut jmp = LirInstruction::Jmp(LirJmp::new_conditional(LirOperand::Label(true_label), Some(condition), LirPredicate::True));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );
                                jmp.set_debug_loc(location.clone());
                                lir_function.append_instruction(jmp);

                                // Generate second jmp instruction
                                let mut jmp = LirInstruction::Jmp(LirJmp::new_unconditional(LirOperand::Label(false_label)));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );
                                jmp.set_debug_loc(location.clone());
                                lir_function.append_instruction(jmp);
                                continue;
                            }

                            panic!("Expected unconditional/conditional jump, got {}", instruction);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::BinOp(instruction) => {
                            if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv {
                                let quotient = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                let remainder = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone(), &mut lir_function);
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone(), &mut lir_function);

                                // XXX: Generate immediate mov instruction (to satisfy register
                                // contraints of x86)
                                let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(dividend.try_size().unwrap() as _));
                                let mut mov = LirInstruction::Mov(LirMov::new(dividend, tmp.clone()));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                let mut sdiv = LirInstruction::SDiv(LirSDiv::new(tmp, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    sdiv
                                );
                                sdiv.set_debug_loc(location.clone());
                                lir_function.append_instruction(sdiv);
                                continue;

                            } else if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv {
                                let quotient = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                let remainder = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone(), &mut lir_function);
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone(), &mut lir_function);

                                // XXX: Generate immediate mov instruction (to satisfy register
                                // contraints of x86)
                                let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(dividend.try_size().unwrap() as _));
                                let mut mov = LirInstruction::Mov(LirMov::new(dividend, tmp.clone()));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                let mut udiv = LirInstruction::UDiv(LirUDiv::new(tmp, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    udiv
                                );
                                udiv.set_debug_loc(location.clone());
                                lir_function.append_instruction(udiv);
                                continue;
                            } else if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem {
                                let quotient = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let remainder = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone(), &mut lir_function);
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone(), &mut lir_function);

                                // XXX: Generate immediate mov instruction (to satisfy register
                                // contraints of x86)
                                let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(dividend.try_size().unwrap() as _));
                                let mut mov = LirInstruction::Mov(LirMov::new(dividend, tmp.clone()));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                let mut sdiv = LirInstruction::SDiv(LirSDiv::new(tmp, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    sdiv
                                );
                                sdiv.set_debug_loc(location.clone());
                                lir_function.append_instruction(sdiv);
                                continue;
                            } else if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem {
                                let quotient = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let remainder = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone(), &mut lir_function);
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone(), &mut lir_function);

                                // XXX: Generate immediate mov instruction (to satisfy register
                                // contraints of x86)
                                let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(dividend.try_size().unwrap() as _));
                                let mut mov = LirInstruction::Mov(LirMov::new(dividend, tmp.clone()));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                let mut udiv = LirInstruction::UDiv(LirUDiv::new(tmp, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    udiv
                                );
                                udiv.set_debug_loc(location.clone());
                                lir_function.append_instruction(udiv);
                                continue;
                            }

                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                            let src = self.resolve_operand(instruction.left_src_operand.clone(), &mut lir_function);

                            // Generate immediate mov instruction
                            let mut mov = LirInstruction::Mov(LirMov::new(src, dst.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}' (as preparation)",
                                instruction,
                                mov
                            );
                            mov.set_debug_loc(location.clone());
                            lir_function.append_instruction(mov);

                            let src = self.resolve_operand(instruction.right_src_operand.clone(), &mut lir_function);

                            match instruction.opcode {
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => {
                                    // Generate add instruction
                                    let mut add = LirInstruction::Add(LirAdd::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        add
                                    );
                                    add.set_debug_loc(location.clone());
                                    lir_function.append_instruction(add);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
                                    // Generate add instruction
                                    let mut sub = LirInstruction::Sub(LirSub::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        sub
                                    );
                                    sub.set_debug_loc(location.clone());
                                    lir_function.append_instruction(sub);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Mul => {
                                    // Generate add instruction
                                    let mut mul = LirInstruction::Mul(LirMul::new(src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        mul
                                    );
                                    mul.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mul);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv => panic!("Udiv requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv => panic!("Sdiv requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem => panic!("Urem requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem => panic!("Urem requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Shl => {
                                    // Generate shift instruction
                                    let mut shift = LirInstruction::Shift(LirShift::new(shift::Mode::Logical, shift::Direction::Left, src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        shift
                                    );
                                    shift.set_debug_loc(location.clone());
                                    lir_function.append_instruction(shift);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Lshr => {
                                    // Generate shift instruction
                                    let mut shift = LirInstruction::Shift(LirShift::new(shift::Mode::Logical, shift::Direction::Right, src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        shift
                                    );
                                    shift.set_debug_loc(location.clone());
                                    lir_function.append_instruction(shift);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Ashr => {
                                    // Generate shift instruction
                                    let mut shift = LirInstruction::Shift(LirShift::new(shift::Mode::Arithmtic, shift::Direction::Right, src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        shift
                                    );
                                    shift.set_debug_loc(location.clone());
                                    lir_function.append_instruction(shift);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::And => {
                                    // Generate and instruction
                                    let mut and = LirInstruction::And(LirAnd::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        and
                                    );
                                    and.set_debug_loc(location.clone());
                                    lir_function.append_instruction(and);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Or => {
                                    // Generate and instruction
                                    let mut and = LirInstruction::Or(LirOr::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        and
                                    );
                                    and.set_debug_loc(location.clone());
                                    lir_function.append_instruction(and);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Xor => {
                                    // Generate and instruction
                                    let mut and = LirInstruction::Xor(Xor::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        and
                                    );
                                    and.set_debug_loc(location.clone());
                                    lir_function.append_instruction(and);
                                }
                            }

                            if matches!(instruction.dst_operand.typed().as_ref(), LLVMType::Integer { width } if *width == 1) {
                                let mut and = LirInstruction::And(LirAnd::new(LirOperand::Immediate(LirImmediate::Imm8(1)), dst));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as postprocessing)",
                                    instruction,
                                    and
                                );
                                and.set_debug_loc(location.clone());
                                lir_function.append_instruction(and);
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::CastOp(instruction) => {
                            match instruction.opcode {
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::Trunc => {
                                    let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);

                                    let tmp = LirOperand::LocalVariable(lir_function.allocate_symbol(instruction.src_operand.typed().size() as u32, instruction.src_operand.typed().alignment() as u32));

                                    // Generate mov instructions
                                    let mut mov0 = LirInstruction::Mov(LirMov::new(src.clone(), tmp.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov0
                                    );
                                    mov0.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov0);

                                    let mut mov1 = LirInstruction::Mov(LirMov::new(tmp.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        mov1
                                    );
                                    mov1.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov1);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::ZExt => {
                                    let src_size = instruction.src_operand.typed().size();
                                    let src_alignment = instruction.src_operand.alignment();
                                    let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);

                                    let dst_size = instruction.dst_operand.typed().size();
                                    let dst_alignment = instruction.dst_operand.alignment();
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);

                                    // XXX: `i1` is always represented as `i8`, thus, `zext i1 x,
                                    // i8 y` will effectively result in `zext i8 x, i8 y` aka. a
                                    // normal `mov` instruction.
                                    if src_size == dst_size {
                                        let mut mov = LirInstruction::Mov(LirMov::new(src, dst ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        continue;
                                    }

                                    if src_size < 4 {

                                        let mut mov = LirInstruction::MovZx(LirMovZx::new(src, dst ));

                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                    } else {
                                        let size = usize::max(src_size, dst_size);
                                        let alignment = usize::max(src_alignment, dst_alignment);
                                        let tmp = LirOperand::LocalVariable(lir_function.allocate_symbol(size as u32, alignment as u32));

                                        // XXX:Optimize me to omit additional memory access
                                        let zero = match dst_size {
                                            1 => LirOperand::Immediate(LirImmediate::Imm8(0)),
                                            2 => LirOperand::Immediate(LirImmediate::Imm16(0)),
                                            4 => LirOperand::Immediate(LirImmediate::Imm32(0)),
                                            8 => LirOperand::Immediate(LirImmediate::Imm64(0)),
                                            _ => panic!(),
                                        };
                                        let mut mov = LirInstruction::Mov(LirMov::new(zero, tmp.clone() ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        let mut mov = LirInstruction::Mov(LirMov::new(src, tmp.clone() ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        let mut mov = LirInstruction::Mov(LirMov::new(tmp, dst ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                    }
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::SExt => {
                                    let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);

                                    let mut mov = LirInstruction::MovSx(LirMovSx::new(src, dst ));

                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        mov
                                    );

                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::FpToUi => {
                                    panic!("Unsupported floating-pointer instruction!");
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::FpToSi => {
                                    panic!("Unsupported floating-pointer instruction!");
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::UiToFp => {
                                    panic!("Unsupported floating-pointer instruction!");
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::SiToFp => {
                                    panic!("Unsupported floating-pointer instruction!");
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::FpTrunc => {
                                    panic!("Unsupported floating-pointer instruction!");
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::FpExt => {
                                    panic!("Unsupported floating-pointer instruction!");
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::PtrToInt => {
                                    let src_size = instruction.src_operand.typed().size();
                                    let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);

                                    let dst_size = instruction.dst_operand.typed().size();
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);

                                    if src_size != dst_size {
                                        panic!();
                                    }

                                    let mut lowered = match src {
                                        LirOperand::LocalVariable(_) | LirOperand::GlobalVariable(_) | LirOperand::Function(_) => {
                                            LirInstruction::Lea(LirLea::new(src, dst, None, None, None))
                                        }
                                        LirOperand::Immediate(_) | LirOperand::VirtualRegister(_) | LirOperand::PhysicalRegister(_) => {
                                            LirInstruction::Mov(LirMov::new(src, dst ))
                                        }
                                        _ => panic!(),
                                    };
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        lowered
                                    );
                                    lowered.set_debug_loc(location.clone());
                                    lir_function.append_instruction(lowered);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::IntToPtr => {
                                    let src_size = instruction.src_operand.typed().size();
                                    let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);

                                    let dst_size = instruction.dst_operand.typed().size();
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);

                                    if src_size != dst_size {
                                        panic!();
                                    }

                                    let mut lowered = match src {
                                        LirOperand::LocalVariable(_) | LirOperand::GlobalVariable(_) | LirOperand::Function(_) => {
                                            LirInstruction::Lea(LirLea::new(src, dst, None, None, None))
                                        }
                                        LirOperand::Immediate(_) | LirOperand::VirtualRegister(_) | LirOperand::PhysicalRegister(_) => {
                                            LirInstruction::Mov(LirMov::new(src, dst ))
                                        }
                                        _ => panic!(),
                                    };
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        lowered
                                    );
                                    lowered.set_debug_loc(location.clone());
                                    lir_function.append_instruction(lowered);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::BitCast => todo!(),
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::AddrspaceCast => todo!(),
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Gep(instruction) => {
                            let base_ty = instruction.base_ty.clone();
                            let offset = &instruction.offsets[..];
                            let src = instruction.src_operand.clone();
                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                            self.resolve_gep(&mut lir_function, base_ty, src, Some(dst), offset);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Phi(instruction) => {
                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                            let mut srcs = Vec::with_capacity(instruction.src_operands.len());
                            for (basic_block_id, src_operand) in instruction.src_operands.iter() {
                                let label = *basic_block_id_to_label.get(basic_block_id).unwrap();
                                // XXX: Handle global variables, such as
                                //   %313 = phi ptr [ @.str.5, %310 ], [ @.str.6, %311 ]
                                // correctly.
                                let src = if let LLVMOperand::GlobalVariable(global_var) = src_operand {
                                    self.resolve_static_global_variable(global_var.clone())
                                } else {
                                    self.resolve_operand(src_operand.clone(), &mut lir_function)
                                };
                                srcs.push((label, src));
                            }

                            // Generate phi instruction
                            let phi = LirPhi::new(srcs.into_iter(), dst);
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                phi
                            );

                            lir_function.curr_basic_block_mut().add_phi(phi);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Switch(instruction) => {
                            log::warn!("Unoptimized switch instruction");
                            let left_src = self.resolve_operand(instruction.condition.clone(), &mut lir_function);

                            let right_srcs: Vec<_> = instruction.values.iter().map(|operand| self.resolve_operand(operand.clone(), &mut lir_function)).zip(instruction.labels.iter()).collect();
                            for (right_src, basic_block_id) in right_srcs {
                                let dst = LirOperand::VirtualRegister(lir_function
                                    .allocate_virtual_register(arch::WORD_SIZE as u32));

                                // Generate cmp instruction
                                let mut cmp = LirInstruction::Cmp(LirCmp::new(left_src.clone(), right_src.clone(), Some(dst.clone()), LirPredicate::Eq));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    cmp
                                );

                                cmp.set_debug_loc(location.clone());
                                lir_function.append_instruction(cmp);

                                // Generate jmp instruction
                                let label = basic_block_id_to_label.get(&basic_block_id).unwrap().clone();
                                let mut jmp = LirInstruction::Jmp(LirJmp::new_conditional(LirOperand::Label(label), Some(dst), LirPredicate::Eq ));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );

                                jmp.set_debug_loc(location.clone());
                                lir_function.append_instruction(jmp);
                            }

                            // Generate jmp instruction
                            let label = basic_block_id_to_label.get(&instruction.default_label).unwrap().clone();
                            let mut jmp = LirInstruction::Jmp(LirJmp::new_unconditional(LirOperand::Label(label)));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                jmp
                            );

                            jmp.set_debug_loc(location.clone());
                            lir_function.append_instruction(jmp);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Unreachable(_) => {
                            LirInstruction::Unreachable(LirUnreachable::new()).set_debug_loc(location.clone());
                            lir_function.append_instruction(LirInstruction::Unreachable(LirUnreachable::new()));
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Select(select) => {
                            let dst = self.resolve_operand(select.dst_operand.clone(), &mut lir_function);
                            let condition = self.resolve_operand(select.condition.clone(), &mut lir_function);

                            let true_src = match self.resolve_operand(select.true_operand.clone(), &mut lir_function) {
                                LirOperand::Immediate(imm) => {
                                    let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(select.true_operand.typed().size() as u32));
                                    let src = LirOperand::Immediate(imm);
                                    let mut mov = LirInstruction::Mov(LirMov::new(src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        select,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                    dst
                                }
                                operand => operand,
                            };
                            let false_src = match self.resolve_operand(select.false_operand.clone(), &mut lir_function) {
                                LirOperand::Immediate(imm) => {
                                    let dst = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(select.false_operand.typed().size() as u32));
                                    let src = LirOperand::Immediate(imm);
                                    let mut mov = LirInstruction::Mov(LirMov::new(src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        select,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                    dst
                                }
                                operand => operand,
                            };

                            let mut cmov = LirInstruction::CMov(LirCMov::new(condition.clone(), LirPredicate::True, true_src.clone(), dst.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                select,
                                cmov
                            );
                            cmov.set_debug_loc(location.clone());
                            lir_function.append_instruction(cmov);

                            let mut cmov = LirInstruction::CMov(LirCMov::new(condition.clone(), LirPredicate::False, false_src, dst.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                select,
                                cmov
                            );
                            cmov.set_debug_loc(location.clone());
                            lir_function.append_instruction(cmov);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::ExtractValue(instruction) => {
                            let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);
                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                            let indices = &instruction.indices[..];

                            // XXX: Handle special case: src is register pair
                            if let LirOperand::VirtualRegisterPair(src_a, src_b) = src {
                                assert!(indices.len() == 1);

                                match indices[0] {
                                    0 => {
                                        let mov = LirInstruction::Mov(LirMov::new(
                                            LirOperand::VirtualRegister(src_a),
                                            dst
                                        ));
                                        lir_function
                                            .curr_basic_block_mut()
                                            .append_instruction(mov);
                                    }
                                    1 => {
                                        let mov = LirInstruction::Mov(LirMov::new(
                                            LirOperand::VirtualRegister(src_b),
                                            dst
                                        ));
                                        lir_function
                                            .curr_basic_block_mut()
                                            .append_instruction(mov);
                                    }
                                    _ => panic!(),
                                };

                                continue;
                            }

                            todo!();
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::CompareExchange(instruction) => {
                            let src = match self.resolve_operand(instruction.src_operand.clone(), &mut lir_function) {
                                LirOperand::VirtualRegister(operand) => {
                                    let virtual_reg_indirect= LirVirtualRegisterIndirect {
                                        virt_reg: operand,
                                        size: instruction.next_value.typed().size() as u32,
                                    };
                                    LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                }
                                _ => todo!(),
                            };
                            let expected = self.resolve_operand(instruction.expected_value.clone(), &mut lir_function);
                            let desired = self.resolve_operand(instruction.next_value.clone(), &mut lir_function);
                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                            // XXX: Hacky way to simplify ordering constraints
                            let failure_ordering = Self::reslove_ordering(instruction.failure_ordering);
                            let success_ordering = Self::reslove_ordering(instruction.success_ordering);
                            let ordering = match success_ordering == failure_ordering {
                                true => success_ordering,
                                false => LirOrdering::SeqentialConsistency,
                            };

                            // XXX: Generate immediate mov instruction (to satisfy register
                            // contraints of x86)
                            let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(expected.try_size().unwrap() as _));
                            let mut mov = LirInstruction::Mov(LirMov::new(expected, tmp.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}' (as preparation)",
                                instruction,
                                mov
                            );
                            mov.set_debug_loc(location.clone());
                            lir_function.append_instruction(mov);

                            let desired = match desired {
                                LirOperand::Immediate(..) => {
                                    // XXX: Generate immediate mov instruction (to satisfy register
                                    // contraints of x86)
                                    let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(desired.try_size().unwrap() as _));
                                    let mut mov = LirInstruction::Mov(LirMov::new(desired, tmp.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                    tmp
                                }
                                LirOperand::VirtualRegister(..) => desired,
                                _ => panic!(),
                            };

                            let mut cmpxchg = LirInstruction::AtomicCompareExchange(AtomicCompareExchange::new(dst, src, tmp, desired, ordering));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                cmpxchg
                            );
                            cmpxchg.set_debug_loc(location.clone());
                            lir_function.append_instruction(cmpxchg);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicRMW(instruction) => {
                            match instruction.opcode {
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Xchg => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                    let src = match self.resolve_operand(instruction.src_operand.clone(), &mut lir_function) {
                                        LirOperand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect= LirVirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone(), &mut lir_function);

                                    // Generate immediate mov instruction
                                    let mut mov = LirInstruction::Mov(LirMov::new(next_value.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                    let next_value = dst.clone();

                                    let mut exchange = LirInstruction::AtomicExchange(LirAtomicExchange::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange
                                    );
                                    exchange.set_debug_loc(location.clone());
                                    lir_function.append_instruction(exchange);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Add => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                    let src = match self.resolve_operand(instruction.src_operand.clone(), &mut lir_function) {
                                        LirOperand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone(), &mut lir_function);

                                    // Generate immediate mov instruction
                                    let mut mov = LirInstruction::Mov(LirMov::new(next_value.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                    let next_value = dst.clone();

                                    let mut exchange_add = LirInstruction::AtomicExchangeAdd(LirAtomicExchangeAdd::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange_add
                                    );
                                    exchange_add.set_debug_loc(location.clone());
                                    lir_function.append_instruction(exchange_add);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Sub => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                    let src = match self.resolve_operand(instruction.src_operand.clone(), &mut lir_function) {
                                        LirOperand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone(), &mut lir_function);

                                    // Generate immediate mov instruction
                                    let mut mov = LirInstruction::Mov(LirMov::new(next_value.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    lir_function.append_instruction(mov);
                                    let next_value = dst.clone();

                                    let mut exchange_sub = LirInstruction::AtomicExchangeSub(LirAtomicExchangeSub::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange_sub
                                    );
                                    exchange_sub.set_debug_loc(location.clone());
                                    lir_function.append_instruction(exchange_sub);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::And => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Nand => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Or => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);
                                    let src = match self.resolve_operand(instruction.src_operand.clone(), &mut lir_function) {
                                        LirOperand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone(), &mut lir_function);

                                    let mut exchange_or = LirInstruction::AtomicExchangeOr(LirAtomicExchangeOr::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange_or
                                    );
                                    exchange_or.set_debug_loc(location.clone());
                                    lir_function.append_instruction(exchange_or);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Xor => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Max => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Min => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Umax => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Umin => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Fadd => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Fsub => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Fmax => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Fmin => todo!(),
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicLoad(instruction) => {
                            let ordering = Self::reslove_ordering(instruction.ordering);
                            let src = match self.resolve_operand(instruction.src_operand.clone(), &mut lir_function) {
                                LirOperand::VirtualRegister(virt_reg) => LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg, size: instruction.dst_operand.typed().size() as u32}),
                                src => src,
                            };
                            let dst = self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function);

                            let mut atomic_load = LirInstruction::AtomicLoad(AtomicLoad::new(src, dst, ordering));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                atomic_load
                            );

                            atomic_load.set_debug_loc(location.clone());
                            lir_function.append_instruction(atomic_load);

                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicStore(instruction) => {
                            let ordering = Self::reslove_ordering(instruction.ordering);
                            let src = self.resolve_operand(instruction.src_operand.clone(), &mut lir_function);
                            let dst = match self.resolve_operand(instruction.dst_operand.clone(), &mut lir_function) {
                                LirOperand::VirtualRegister(virt_reg) => LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg, size: instruction.src_operand.typed().size() as u32}),
                                dst => dst,
                            };

                            let mut atomic_store = LirInstruction::AtomicStore(LirAtomicStore::new(src, dst, ordering));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                atomic_store
                            );

                            atomic_store.set_debug_loc(location.clone());
                            lir_function.append_instruction(atomic_store);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicFence(instruction) => {
                            let ordering = Self::reslove_ordering(instruction.ordering);
                            let mut fence = LirInstruction::AtomicFence(LirAtomicFence::new(ordering));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                fence
                            );

                            fence.set_debug_loc(location.clone());
                            lir_function.append_instruction(fence);
                        }
                    }
                }
            }
            // Fix labels associated with PHI functions
            let mut updated_phis_per_basic_block = Vec::new();
            for curr_basic_block in lir_function.basic_blocks() {
                let curr_label = curr_basic_block.label();

                let mut updated_phis = Vec::new();
                for curr_phi in curr_basic_block.phi() {
                    let mut updated_srcs = Vec::new();
                    'next_src_pair: for (curr_src_label, curr_src_operand) in curr_phi.get_srcs() {
                        let mut drag_basic_blocks = lir_function.basic_blocks().peekable();
                        while let Some(drag_basic_block) = drag_basic_blocks.peek() {
                            if drag_basic_block.label() == curr_src_label {
                                break;
                            }

                            drag_basic_blocks.next();
                        }

                        for drag_basic_block in drag_basic_blocks {
                            let drag_label = drag_basic_block.label();
                            if let Some(LirInstruction::Jmp(jmp)) = drag_basic_block.terminator() {
                                if matches!(jmp.get_target(), LirOperand::Label(drag_target_label) if drag_target_label == curr_label)
                                {
                                    updated_srcs
                                        .push((drag_label.clone(), curr_src_operand.clone()));
                                    continue 'next_src_pair;
                                }
                            }
                        }
                        panic!("Unable to find predecessor for PHI function");
                    }
                    let updated_phi =
                        LirPhi::new(updated_srcs.into_iter(), curr_phi.get_dst().clone());
                    updated_phis.push(updated_phi);
                }
                updated_phis_per_basic_block.push(updated_phis);
            }
            for (basic_block, updated_phis) in lir_function
                .basic_blocks_mut()
                .zip(updated_phis_per_basic_block)
            {
                basic_block.resolve_phi();
                for updated_phi in updated_phis {
                    basic_block.add_phi(updated_phi);
                }
            }

            // Sanitize function
            lir_function.sanitize();

            // Update index of each instruction
            lir_function.update_position_numbers();

            // Add lowered function
            let unique = self.functions.insert(lir_function);
            assert!(unique);

            self.reset_state();
        }

        // Move results to JIT compiler
        while let Some(global_variable) = self.global_variables.pop() {
            jit.add_global_variable(global_variable, false);
        }
        while let Some(function) = self.functions.pop_first() {
            let is_target = function.identifier() == *target_function_identifier;
            jit.add_function(function, is_target);
        }
        self.debug_state.move_to(&mut jit.debug_state);

        Ok(new_target.unwrap())
    }
}
