//! Lower LLVM IR to low-level internal intermediate representation.

use core::marker::PhantomData;
use core::mem;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::debug::location::Location as DebugLocation;
use crate::debug::state::State as DebugState;
use crate::jit::JITCompiler;
use crate::lowered::add::Add;
use crate::lowered::and::And;
use crate::lowered::atomics::CompareExchange as AtomicCompareExchange;
use crate::lowered::atomics::Exchange as AtomicExchange;
use crate::lowered::atomics::ExchangeAdd as AtomicExchangeAdd;
use crate::lowered::atomics::ExchangeSub as AtomicExchangeSub;
use crate::lowered::atomics::Load as AtomicLoad;
use crate::lowered::atomics::Ordering;
use crate::lowered::atomics::Store as AtomicStore;
use crate::lowered::call::Call;
use crate::lowered::cmp::Cmp;
use crate::lowered::div::SDiv;
use crate::lowered::div::UDiv;
use crate::lowered::function::Function;
use crate::lowered::function::FunctionIndex;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::jmp::Jmp;
use crate::lowered::lea::Lea;
use crate::lowered::mov::CMov;
use crate::lowered::mov::Mov;
use crate::lowered::mov::MovSx;
use crate::lowered::mov::MovZx;
use crate::lowered::mul::Mul;
use crate::lowered::operand::GlobalVariable;
use crate::lowered::operand::Immediate;
use crate::lowered::operand::Operand;
use crate::lowered::operand::VirtualRegisterIndirect;
use crate::lowered::or::Or;
use crate::lowered::phi::Phi;
use crate::lowered::predicate::Predicate;
use crate::lowered::ret::Ret;
use crate::lowered::shift;
use crate::lowered::shift::Shift;
use crate::lowered::sub::Sub;
use crate::lowered::unreachable::Unreachable;
use crate::lowered::xor::Xor;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
use llvm_ir_parser::bitcode::constant::ConstantRef as LLVMConstantRef;
use llvm_ir_parser::bitcode::function::FunctionRef as LLVMFunctionRef;
use llvm_ir_parser::bitcode::global_variable::GlobalVariableRef as LLVMGlobalVariableRef;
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
    llvm_global_var_to_lir_global_variable: BTreeMap<LLVMGlobalVariableRef, GlobalVariable>,
    function_to_index: BTreeMap<LLVMFunctionRef, FunctionIndex>,
    local_var_to_operand: BTreeMap<LLVMLocalVariableRef, Operand>,
    functions: Vec<Function>,
    debug_state: DebugState,
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> LoweringPass<Alloc, Asm> {
    /// Create a new `Lowering` pass.
    pub fn new() -> Self {
        Self {
            llvm_global_var_to_lir_global_variable: BTreeMap::new(),
            function_to_index: BTreeMap::new(),
            local_var_to_operand: BTreeMap::new(),
            functions: Vec::new(),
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
    fn resolve_operand(&mut self, operand: LLVMOperand) -> Operand {
        match operand {
            LLVMOperand::Constant(constant) => self.resolve_constant(constant),
            LLVMOperand::Function(function) => self.resolve_function(function.upgrade().unwrap()),
            LLVMOperand::GlobalVariable(global_var) => self.resolve_global_variable(global_var),
            LLVMOperand::LocalVariable(local_var) => self.resolve_local_variable(local_var),
            LLVMOperand::Metadata(_) => todo!(),
        }
    }

    fn resolve_static_operand(&mut self, operand: LLVMOperand) -> Operand {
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

    fn resolve_function(&mut self, function: LLVMFunctionRef) -> Operand {
        let virt_reg = Operand::VirtualRegister(
            self.curr_function_mut()
                .allocate_virtual_register(arch::WORD_SIZE as u32),
        );

        let function_index = match self.function_to_index.get(&function) {
            Some(function_index) => *function_index,
            None => {
                let function_index = FunctionIndex::new(self.function_to_index.len());
                let previous = self
                    .function_to_index
                    .insert(function.clone(), function_index);
                assert!(previous.is_none());
                *self.function_to_index.get(&function).unwrap()
            }
        };
        let function_symbol = Operand::FunctionSymbol(function_index);

        let lea = Instruction::Lea(Lea::new(
            function_symbol,
            virt_reg.clone(),
            None,
            None,
            None,
        ));
        self.curr_function_mut().append_instruction(lea);
        virt_reg
    }

    fn resolve_static_function(&mut self, function: LLVMFunctionRef) -> Operand {
        let function_index = match self.function_to_index.get(&function) {
            Some(function_index) => *function_index,
            None => {
                let function_index = FunctionIndex::new(self.function_to_index.len());
                let previous = self
                    .function_to_index
                    .insert(function.clone(), function_index);
                assert!(previous.is_none());
                *self.function_to_index.get(&function).unwrap()
            }
        };
        Operand::FunctionSymbol(function_index)
    }

    fn resolve_global_variable(&mut self, global_var: LLVMGlobalVariableRef) -> Operand {
        let virt_reg = Operand::VirtualRegister(
            self.curr_function_mut()
                .allocate_virtual_register(arch::WORD_SIZE as u32),
        );

        let global_variable = match self.llvm_global_var_to_lir_global_variable.get(&global_var) {
            Some(global_variable) => {
                // Fast path: Global symbol already exists
                Operand::VariableSymbol(global_variable.clone())
            }
            None => {
                // Slow path: Cache global symbol
                let identifier = global_var.identifier.clone();
                let ty = global_var.explicit_ty.clone();
                let size = ty.size().try_into().unwrap();
                let alignment = ty.alignment().try_into().unwrap();
                let initializer = match &global_var.initializer {
                    Some(initializer) => self.resolve_static_operand(initializer.clone()),
                    None => Operand::Null(0),
                };
                let initializer = Box::new(initializer);

                // Create new global variable
                let constant = global_var.constant;
                let global = global_var.linkage == LLVMLinkageCode::External;
                let external = global_var.initializer.is_none();
                let global_variable = GlobalVariable::new(
                    identifier,
                    size,
                    alignment,
                    initializer,
                    constant,
                    global,
                    external,
                );

                self.llvm_global_var_to_lir_global_variable
                    .insert(global_var.clone(), global_variable.clone());
                Operand::VariableSymbol(global_variable)
            }
        };

        let lea = Instruction::Lea(Lea::new(
            global_variable,
            virt_reg.clone(),
            None,
            None,
            None,
        ));
        self.curr_function_mut().append_instruction(lea);
        virt_reg
    }

    fn resolve_static_global_variable(&mut self, global_var: LLVMGlobalVariableRef) -> Operand {
        match self.llvm_global_var_to_lir_global_variable.get(&global_var) {
            Some(global_variable) => {
                // Fast path: Global symbol already exists
                return Operand::VariableSymbol(global_variable.clone());
            }
            None => {
                let identifier = global_var.identifier.clone();
                let ty = global_var.explicit_ty.clone();
                let size = ty.size().try_into().unwrap();
                let alignment = ty.alignment().try_into().unwrap();
                let initializer = match &global_var.initializer {
                    Some(operand) => self.resolve_static_operand(operand.clone()),
                    None => Operand::Null(0),
                };
                let initializer = Box::new(initializer);
                let global = global_var.linkage == LLVMLinkageCode::External;
                let constant = global_var.constant;
                let external = global_var.initializer.is_none();
                let global_variable = GlobalVariable::new(
                    identifier,
                    size,
                    alignment,
                    initializer,
                    constant,
                    global,
                    external,
                );
                self.llvm_global_var_to_lir_global_variable
                    .insert(global_var.clone(), global_variable);
                let global_variable = self
                    .llvm_global_var_to_lir_global_variable
                    .get(&global_var)
                    .unwrap();
                return Operand::VariableSymbol(global_variable.clone());
            }
        }
    }

    /// Resolve a local variable.
    fn resolve_local_variable(&mut self, local_var: LLVMLocalVariableRef) -> Operand {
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

                let operand = Operand::VirtualRegisterPair(
                    self.curr_function_mut()
                        .allocate_virtual_register(first_size as u32),
                    self.curr_function_mut()
                        .allocate_virtual_register(second_size as u32),
                );

                self.local_var_to_operand
                    .insert(local_var.clone(), operand.clone());

                return operand;
            }
        }

        let size = local_var.typed().as_ref().size();
        let operand = match size {
            1 | 2 | 4 | 8 => Operand::VirtualRegister(
                self.curr_function_mut()
                    .allocate_virtual_register(size as u32),
            ),
            _ => panic!("Unsupported size of virtual register: {}", size),
        };

        self.local_var_to_operand
            .insert(local_var.clone(), operand.clone());
        operand
    }

    fn resolve_static_constant_null(&mut self, ty: LLVMTypeRef) -> Operand {
        match ty.as_ref().size() {
            1 => Operand::Immediate(Immediate::Imm8(0)),
            2 => Operand::Immediate(Immediate::Imm16(0)),
            4 => Operand::Immediate(Immediate::Imm32(0)),
            8 => Operand::Immediate(Immediate::Imm64(0)),
            size => Operand::Null(size),
        }
    }

    fn resolve_constant_immediate(&mut self, ty: LLVMTypeRef, value: isize) -> Operand {
        if let llvm_ir_parser::bitcode::r#type::Type::Integer { width } = ty.as_ref() {
            let width = *width;
            let immediate = match width {
                1 => Operand::Immediate(Immediate::Imm8(value as u8)),
                8 => Operand::Immediate(Immediate::Imm8(value as u8)),
                16 => Operand::Immediate(Immediate::Imm16(value as u16)),
                32 => Operand::Immediate(Immediate::Imm32(value as u32)),
                64 => Operand::Immediate(Immediate::Imm64(value as u64)),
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
                let tmp = Operand::VirtualRegister(
                    self.curr_function_mut()
                        .allocate_virtual_register(arch::WORD_SIZE as u32),
                );
                let mov = Instruction::Mov(Mov::new(immediate, tmp.clone()));
                self.curr_function_mut().append_instruction(mov);
                return tmp;
            }

            return immediate;
        }

        panic!();
    }

    fn resolve_static_constant_immediate(&mut self, ty: LLVMTypeRef, value: isize) -> Operand {
        if let llvm_ir_parser::bitcode::r#type::Type::Integer { width } = ty.as_ref() {
            match width {
                1 => return Operand::Immediate(Immediate::Imm8(value as u8)),
                8 => return Operand::Immediate(Immediate::Imm8(value as u8)),
                16 => return Operand::Immediate(Immediate::Imm16(value as u16)),
                32 => return Operand::Immediate(Immediate::Imm32(value as u32)),
                64 => return Operand::Immediate(Immediate::Imm64(value as u64)),
                _ => { /* Nothing to do here except from panicing */ }
            }
        }
        panic!();
    }

    fn resolve_static_constant_aggregate(
        &mut self,
        tys: LLVMTypeRef,
        values: &[LLVMOperand],
    ) -> Operand {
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
                    llvm_ir_parser::bitcode::constant::Constant::Float { .. } => {
                        panic!("No support for floating-point values")
                    }
                    _ => todo!("{}", value),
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
                            blob.push(Operand::Immediate(Immediate::Imm8(0)));
                            offset += 1;
                        }
                    };

                    // Add operand
                    blob.push(operand);
                    offset += size;

                    // Add padding (at end of struct)
                    if i == values.len() - 1 {
                        while offset < total_size {
                            blob.push(Operand::Immediate(Immediate::Imm8(0)));
                            offset += 1;
                        }
                    }
                }
                _ => panic!(),
            };
        }

        Operand::Blob(blob)
    }

    fn resovle_static_constant_data(&mut self, values: &[LLVMOperand]) -> Operand {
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
        Operand::Blob(operands)
    }

    fn resolve_static_constant_string(&mut self, value: String) -> Operand {
        Operand::String(value.clone())
    }

    fn resolve_constant(&mut self, constant: LLVMConstantRef) -> Operand {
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
                self.resolve_constant_immediate(ty.clone(), *value)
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
                let dst_operand = Operand::VirtualRegister(
                    self.curr_function_mut()
                        .allocate_virtual_register(usize::max(
                            left_src_operand.typed().size(),
                            right_src_operand.typed().size(),
                        ) as u32),
                );
                let left_src_operand = self.resolve_operand(left_src_operand.clone());
                let right_src_operand = self.resolve_operand(right_src_operand.clone());

                let mov = Instruction::Mov(Mov::new(left_src_operand, dst_operand.clone()));
                self.curr_function_mut().append_instruction(mov);
                let src_operand = right_src_operand;

                match opcode {
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
                        let sub = Instruction::Sub(Sub::new(src_operand, dst_operand.clone()));
                        self.curr_function_mut().append_instruction(sub);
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
                let operand = self.resolve_operand(operand.clone());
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
                        Operand::Immediate(_) => operand,
                        Operand::VirtualRegister(_) => operand,
                        _ => panic!(),
                    },
                    LLVMCastOpcode::IntToPtr => match operand {
                        Operand::Immediate(_) => operand,
                        Operand::VirtualRegister(_) => operand,
                        _ => panic!(),
                    },
                    LLVMCastOpcode::BitCast => todo!(),
                    LLVMCastOpcode::AddrspaceCast => todo!(),
                }
            }
            llvm_ir_parser::bitcode::constant::Constant::CeInboundsGep {
                base_ty,
                src_operand,
                offsets,
                ..
            } => self.resolve_gep(base_ty.clone(), src_operand.clone(), None, &offsets[..]),
            llvm_ir_parser::bitcode::constant::Constant::Data { values, .. } => {
                let blob = values
                    .iter()
                    .map(|value| self.resolve_operand(value.clone()))
                    .collect();
                Operand::Blob(blob)
            }
            llvm_ir_parser::bitcode::constant::Constant::Inlineasm { .. } => todo!(),
        }
    }

    fn resolve_static_constant(&mut self, constant: LLVMConstantRef) -> Operand {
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
        base_ty: LLVMTypeRef,
        src_operand: LLVMOperand,
        dst_operand: Option<Operand>,
        offsets: &[LLVMOperand],
    ) -> Operand {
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
        let mut src = self.resolve_operand(src_operand.clone());
        let mut index: Option<Operand> = None;
        let mut scale: Option<Immediate> = None;
        let mut displacement: Option<Immediate> = None;
        for (i, offset) in offsets.iter().enumerate() {
            let mut next_index: Option<Operand> = None;
            let mut next_scale: Option<Immediate> = None;
            let mut next_displacement: Option<Immediate> = None;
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
                                    next_index = Some(Operand::Immediate(
                                        Immediate::try_from(*value)
                                            .unwrap_or(Immediate::Imm64(*value as u64)),
                                    ));
                                    next_scale = Some(Immediate::from(next_ty.size()));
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
                                    next_scale = Some(Immediate::from(next_ty.size()));
                                    next_index = Some(self.resolve_operand(
                                        LLVMOperand::LocalVariable(local_var.clone()),
                                    ));
                                }
                                _ => {
                                    // Implement array access using addition/multiplication

                                    // Step 1: shift = element_size
                                    let shift = Operand::VirtualRegister(
                                        self.curr_function_mut()
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mov = Instruction::Mov(Mov::new(
                                        Operand::Immediate(Immediate::Imm32(element_size as u32)),
                                        shift,
                                    ));
                                    self.curr_function_mut()
                                        .curr_basic_block_mut()
                                        .append_instruction(mov);

                                    // Step 2: shift *= local_var
                                    let shift = Operand::VirtualRegister(
                                        self.curr_function_mut()
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mul = Instruction::Mul(Mul::new(
                                        self.resolve_local_variable(local_var.clone()),
                                        shift.clone(),
                                    ));
                                    self.curr_function_mut()
                                        .curr_basic_block_mut()
                                        .append_instruction(mul);

                                    // Step 3: dst = src + shift
                                    let dst = Operand::VirtualRegister(
                                        self.curr_function_mut().allocate_virtual_register(8u32),
                                    );
                                    let lea = Lea::new(
                                        src.clone(),
                                        dst.clone(),
                                        Some(shift),
                                        Some(Immediate::Imm8(1)),
                                        None,
                                    );
                                    log::trace!(
                                        "Lowered getelementptr instruction (based on {}) to '{}'",
                                        src_operand,
                                        lea
                                    );

                                    self.curr_function_mut()
                                        .curr_basic_block_mut()
                                        .append_instruction(Instruction::Lea(lea));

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
                                            next_scale = Some(Immediate::from(next_ty.size()));
                                            next_index = Some(Operand::Immediate(
                                                Immediate::try_from(*value)
                                                    .unwrap_or(Immediate::Imm64(*value as u64)),
                                            ));
                                        }
                                        _ => {
                                            // Try to calculate displacement
                                            let raw_next_displacement =
                                                index * isize::try_from(element_size).unwrap();
                                            next_displacement = Some(
                                                Immediate::try_from(raw_next_displacement)
                                                    .unwrap_or(Immediate::Imm64(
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
                                    next_scale = Some(Immediate::from(next_ty.size()));
                                    next_index = Some(self.resolve_operand(
                                        LLVMOperand::LocalVariable(local_var.clone()),
                                    ));
                                }
                                _ => {
                                    // Implement array access using addition/multiplication

                                    // Step 1: shift = element_size
                                    let shift = Operand::VirtualRegister(
                                        self.curr_function_mut()
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mov = Instruction::Mov(Mov::new(
                                        Operand::Immediate(Immediate::Imm32(element_size as u32)),
                                        shift,
                                    ));
                                    self.curr_function_mut()
                                        .curr_basic_block_mut()
                                        .append_instruction(mov);

                                    // Step 2: shift *= local_var
                                    let shift = Operand::VirtualRegister(
                                        self.curr_function_mut()
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mul = Instruction::Mul(Mul::new(
                                        self.resolve_local_variable(local_var.clone()),
                                        shift.clone(),
                                    ));
                                    self.curr_function_mut()
                                        .curr_basic_block_mut()
                                        .append_instruction(mul);

                                    // Step 3: dst = src + shift
                                    let dst = Operand::VirtualRegister(
                                        self.curr_function_mut().allocate_virtual_register(8u32),
                                    );
                                    let lea = Lea::new(
                                        src.clone(),
                                        dst.clone(),
                                        Some(shift),
                                        Some(Immediate::Imm8(1)),
                                        None,
                                    );
                                    log::trace!(
                                        "Lowered getelementptr instruction (based on {}) to '{}'",
                                        src_operand,
                                        lea
                                    );

                                    self.curr_function_mut()
                                        .curr_basic_block_mut()
                                        .append_instruction(Instruction::Lea(lea));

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
                                Immediate::Imm8(imm) => imm as usize,
                                Immediate::Imm16(imm) => imm as usize,
                                Immediate::Imm32(imm) => imm as usize,
                                Immediate::Imm64(imm) => imm as usize,
                            };
                            Some(Immediate::Imm64((displacement + curr_displacement) as u64))
                        }
                        None => Some(Immediate::Imm64(displacement as u64)),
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
                let dst = Operand::VirtualRegister(
                    self.curr_function_mut().allocate_virtual_register(8u32),
                );

                // Generate lea instruction
                let lea = Lea::new(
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

                self.curr_function_mut()
                    .curr_basic_block_mut()
                    .append_instruction(Instruction::Lea(lea));

                // Upddate src
                src = dst;
            }

            // Check if final `lea` instruction is necessary
            if i == num_offsets - 1 {
                let dst = match dst_operand {
                    Some(dst) => dst,
                    None => Operand::VirtualRegister(
                        self.curr_function_mut()
                            .allocate_virtual_register(arch::WORD_SIZE as u32),
                    ),
                };
                // Generate lea instruction
                let lea = Lea::new(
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

                self.curr_function_mut()
                    .curr_basic_block_mut()
                    .append_instruction(Instruction::Lea(lea));
                return dst;
            }

            // Update state
            index = next_index;
            scale = next_scale;
            displacement = next_displacement;
        }

        panic!("Unexpected getelementptr instructions without a single offset");
    }

    fn reslove_ordering(ordering: LLVMOrdering) -> Ordering {
        match ordering {
            LLVMOrdering::NotAtomic => todo!(),
            LLVMOrdering::Unordered => Ordering::Relaxed,
            LLVMOrdering::Monotonic => Ordering::Relaxed,
            LLVMOrdering::Acquire => Ordering::Acquire,
            LLVMOrdering::Release => Ordering::Release,
            LLVMOrdering::AcqRel => Ordering::AcquireRelease,
            LLVMOrdering::SeqCst => Ordering::SeqentialConsistency,
        }
    }

    fn resolve_metadata_location(
        &mut self,
        jit: &JITCompiler<Alloc, Asm>,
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

    fn curr_function_mut(&mut self) -> &mut Function {
        self.functions.last_mut().unwrap()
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
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        let _ = target;

        //
        // Step 1: Lower functions
        //
        log::debug!("Lower functions");
        for function in jit.bitcode.declared_functions.iter() {
            // Create empty lowered function.
            let identifier = function.as_ref().identifier.clone();
            let index = match self.resolve_static_function(function.clone()) {
                Operand::FunctionSymbol(function_index) => function_index,
                _ => panic!(),
            };
            let lowered_function = Function::new(identifier, index);
            self.functions.push(lowered_function);

            // Update visibility of function
            self.curr_function_mut()
                .mark_as_global(function.linkage != LLVMLinkageCode::Internal);

            // Update debugging location
            if let Some(metadata) = &function.metadata {
                let metadata = jit.bitcode.get_metadata_by_id(*metadata);
                let debug_location = self.resolve_metadata_location(jit, metadata);
                self.curr_function_mut().set_debug_loc(Some(debug_location));
            }

            // Mark function as variadic (if necessary)
            self.curr_function_mut().mark_as_variadic(function.variadic);

            // Allocate a label for each basic block
            let mut basic_block_id_to_label = BTreeMap::from_iter(
                function
                    .basic_blocks
                    .iter()
                    .map(|bb| (bb.get_id(), self.curr_function_mut().allocate_label())),
            );

            // In case of prototype: skip lowering of instructions
            if function.prototype {
                self.curr_function_mut().mark_as_external(true);
                continue;
            }

            // Allocate a virtual register for each parameter
            let label = self.curr_function_mut().allocate_label();
            self.curr_function_mut().create_basic_block(label);
            for (i, parameter) in function.parameters.iter().enumerate() {
                let param_virt_reg = self
                    .curr_function_mut()
                    .allocate_virtual_register(parameter.size() as u32);
                self.curr_function_mut()
                    .mark_as_virt_parameter_register(param_virt_reg.clone(), i);

                let src = Operand::VirtualRegister(param_virt_reg);
                let dst = self.resolve_local_variable(parameter.clone());

                let mov = Instruction::Mov(Mov::new(src, dst));
                log::trace!("Move parameter to destination: {}", mov);

                self.curr_function_mut().append_instruction(mov);
            }
            let label = Operand::Label(
                *basic_block_id_to_label
                    .get(&function.basic_blocks.first().unwrap().get_id())
                    .unwrap(),
            );
            let jmp = Instruction::Jmp(Jmp::new_unconditional(label));
            self.curr_function_mut().append_instruction(jmp);

            //
            // Step 2: Lower instructions
            //
            log::debug!("Lower instructions");
            for basic_block in function.basic_blocks.iter() {
                // Get label of basic block
                let label = *basic_block_id_to_label.get(&basic_block.get_id()).unwrap();

                // Create a new basic block
                self.curr_function_mut().create_basic_block(label);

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
                            let alignment = instruction.ty.as_ref().alignment() as u32;

                            let operand = Operand::LocalSymbol(self.curr_function_mut().allocate_symbol(size, alignment));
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
                            let src = self.resolve_operand(store.src_operand.clone());
                            let dst = match self.resolve_operand(store.dst_operand.clone()) {
                                Operand::VirtualRegister(virt_reg) => Operand::VirtualRegisterIndirect(VirtualRegisterIndirect { virt_reg, size: store.src_operand.typed().size() as u32}),
                                dst => dst,
                            };

                            let mut mov = Instruction::Mov(Mov::new(src, dst));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                store,
                                mov
                            );

                            mov.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(mov);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Load(load) => {
                            let src = match self.resolve_operand(load.src_operand.clone()) {
                                Operand::VirtualRegister(virt_reg) => Operand::VirtualRegisterIndirect(VirtualRegisterIndirect { virt_reg, size: load.dst_operand.typed().size() as u32}),
                                src => src,
                            };
                            let dst = self.resolve_operand(load.dst_operand.clone());

                            match (src, dst) {
                                (Operand::LocalSymbol(src), Operand::VirtualRegister(dst)) => {
                                    let mut mov = Instruction::Mov(Mov::new(Operand::LocalSymbol(src), Operand::VirtualRegister(dst)));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );

                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                }
                                (Operand::VirtualRegisterIndirect(src), Operand::VirtualRegister(dst)) => {
                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegisterIndirect(src), Operand::VirtualRegister(dst)));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );

                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                }
                                (Operand::LocalSymbol(src), Operand::VirtualRegisterPair(dst_a, dst_b)) => {
                                    let tmp = self.curr_function_mut().allocate_virtual_register(arch::WORD_SIZE as u32);
                                    let mut lea = Instruction::Lea(Lea::new(Operand::LocalSymbol(src.clone()), Operand::VirtualRegister(tmp.clone()), None, None, Some(Immediate::Imm8(0))));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        lea
                                    );
                                    lea.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(lea);

                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegisterIndirect(VirtualRegisterIndirect{virt_reg: tmp, size: dst_a.size() as u32}), Operand::VirtualRegister(dst_a.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);

                                    let tmp = self.curr_function_mut().allocate_virtual_register(arch::WORD_SIZE as u32);
                                    let mut lea = Instruction::Lea(Lea::new(Operand::LocalSymbol(src), Operand::VirtualRegister(tmp.clone()), None, None, Some(Immediate::Imm8(dst_a.size() as u8))));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        lea
                                    );
                                    lea.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(lea);

                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegisterIndirect(VirtualRegisterIndirect{virt_reg: tmp, size: dst_b.size() as u32}), Operand::VirtualRegister(dst_b.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                }
                                (Operand::VirtualRegisterIndirect(VirtualRegisterIndirect{virt_reg: src, size}), Operand::VirtualRegisterPair(dst_a, dst_b)) => {
                                    assert!(size as usize == dst_a.size() + dst_b.size());
                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegisterIndirect(VirtualRegisterIndirect{virt_reg: src.clone(), size: dst_a.size() as u32}), Operand::VirtualRegister(dst_a.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);

                                    let tmp = self.curr_function_mut().allocate_virtual_register(arch::WORD_SIZE as u32);
                                    let mut lea = Instruction::Lea(Lea::new(Operand::VirtualRegisterIndirect(VirtualRegisterIndirect{virt_reg: src, size}), Operand::VirtualRegister(tmp.clone()), None, None, Some(Immediate::Imm8(dst_a.size() as u8))));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        lea
                                    );
                                    lea.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(lea);

                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegisterIndirect(VirtualRegisterIndirect{virt_reg: tmp, size: dst_b.size() as u32}), Operand::VirtualRegister(dst_b.clone())));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        load,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                }
                                (src, dst) => panic!("Unexpected source/destination combination for MOV: {}/{} ({})", src, dst, instruction),
                            }
                        }

                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Ret(ret) => {
                            let operand = ret.operand.as_ref().map(|operand| self.resolve_operand(operand.clone()));
                            let mut instruction = Instruction::Ret(Ret::new(operand));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                ret,
                                instruction
                            );

                            instruction.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(instruction);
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

                            // Parse operands
                            let mut parameters = Vec::new();
                            for parameter in instruction.parameters.iter() {
                                match parameter {
                                    LLVMOperand::Function(func) => {
                                        // Generate immediate mov instruction
                                        let src = self.resolve_operand(LLVMOperand::Function(func.clone()));
                                        let dst = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(arch::WORD_SIZE as u32));
                                        let mut lea = Instruction::Lea(Lea::new(src, dst.clone(), None, None, None));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            lea
                                        );
                                        lea.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(lea);
                                        parameters.push(dst);
                                    }
                                    LLVMOperand::Constant(constant) => {
                                        let src = self.resolve_constant(constant.clone());
                                        let dst = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(constant.size() as u32));

                                        // Generate immediate mov instruction
                                        let mut mov = Instruction::Mov(Mov::new(src.clone(), dst.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(mov);
                                        parameters.push(dst);
                                    }
                                    LLVMOperand::GlobalVariable(_) | LLVMOperand::LocalVariable(_) => {
                                        let parameter = self.resolve_operand(parameter.clone());
                                        let parameter = match parameter {
                                            Operand::LocalSymbol(_) => {
                                                let dst = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(arch::WORD_SIZE as u32));
                                                let src = parameter;

                                                // Generate immediate mov instruction
                                                let mut lea = Instruction::Lea(Lea::new(src, dst.clone(), None, None, None));
                                                log::trace!(
                                                    "Lowered '{}' to '{}' (as preparation)",
                                                    instruction,
                                                    lea
                                                );
                                                lea.set_debug_loc(location.clone());
                                                self.curr_function_mut().append_instruction(lea);
                                                dst
                                            }
                                            Operand::VirtualRegister(_) => {
                                                let dst = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(parameter.try_size().unwrap() as u32));
                                                let src = parameter;

                                                // Generate immediate mov instruction
                                                let mut mov = Instruction::Mov(Mov::new(src, dst.clone()));
                                                log::trace!(
                                                    "Lowered '{}' to '{}' (as preparation)",
                                                    instruction,
                                                    mov
                                                );
                                                mov.set_debug_loc(location.clone());
                                                self.curr_function_mut().append_instruction(mov);
                                                dst
                                            }
                                            Operand::VariableSymbol(_) => todo!(),
                                            Operand::FunctionSymbol(_) => todo!(),
                                            Operand::Immediate(_) => todo!(),
                                            Operand::VirtualRegisterIndirect(_) => todo!(),
                                            _ => panic!(),
                                        };
                                        parameters.push(parameter);
                                    }
                                    LLVMOperand::Metadata(_) => todo!(),
                                }
                            }
                            let target = match &instruction.func {
                                LLVMOperand::Function(func) => self.resolve_static_function(func.upgrade().unwrap()),
                                _ => self.resolve_operand(instruction.func.clone()),
                            };

                            let (tmp, dst) = match &instruction.dst_operand {
                                Some(dst) => {
                                    let dst = self.resolve_operand(dst.clone());
                                    let tmp = match &dst {
                                        Operand::VirtualRegister(dst) => {
                                            let tmp = self.curr_function_mut().allocate_virtual_register(dst.size() as u32);
                                            Operand::VirtualRegister(tmp)
                                        }
                                        Operand::VirtualRegisterPair(dst_a, dst_b) => {
                                            let tmp_a = self.curr_function_mut().allocate_virtual_register(dst_a.size() as u32);
                                            let tmp_b = self.curr_function_mut().allocate_virtual_register(dst_b.size() as u32);
                                            Operand::VirtualRegisterPair(tmp_a, tmp_b)
                                        }
                                        _ => panic!(),
                                    };
                                    (Some(tmp), Some(dst))
                                }
                                None => (None, None)
                            };

                            // Generate call instruction
                            let mut call = Instruction::Call(Call::new(parameters.into_iter(), target, tmp.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                call
                            );

                            call.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(call);

                            // Generate immediate mov instruction
                            match (tmp, dst) {
                                (None, None) => { /* Nothing to do here! */ },
                                (Some(Operand::VirtualRegister(tmp)), Some(Operand::VirtualRegister(dst))) =>  {
                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegister(tmp), Operand::VirtualRegister(dst)));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                }
                                (Some(Operand::VirtualRegisterPair(tmp_a, tmp_b)), Some(Operand::VirtualRegisterPair(dst_a, dst_b))) =>  {
                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegister(tmp_a), Operand::VirtualRegister(dst_a)));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);

                                    let mut mov = Instruction::Mov(Mov::new(Operand::VirtualRegister(tmp_b), Operand::VirtualRegister(dst_b)));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                }
                                _ => panic!(),
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::ICmp(instruction) => {
                            let left_src = self.resolve_operand(instruction.left_src_operand.clone());
                            let right_src = self.resolve_operand(instruction.right_src_operand.clone());
                            let dst = self.resolve_operand(instruction.dst_operand.clone());


                            let predicate = match instruction.kind {
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpEq => Predicate::Eq,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpNe => Predicate::Ne,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUgt => Predicate::UGt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUge => Predicate::UGe,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUlt => Predicate::ULt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpUle => Predicate::ULe,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSgt => Predicate::SGt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSge => Predicate::SGe,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSlt => Predicate::SLt,
                                llvm_ir_parser::parser::codes::opcode::CmpPredicateCodes::ICmpSle => Predicate::SLe,
                                _ => panic!(),
                            };

                            // Generate cmp instruction
                            let mut cmp = Instruction::Cmp(Cmp::new(left_src, right_src, Some(dst), predicate));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                cmp
                            );

                            cmp.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(cmp);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Br(instruction) => {
                            if let Some(basic_block_id) = instruction.dst_label {
                                let label = basic_block_id_to_label.get(&basic_block_id).unwrap().clone();

                                // Generate jmp instruction
                                let mut jmp = Instruction::Jmp(Jmp::new_unconditional(Operand::Label(label)));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );

                                jmp.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(jmp);
                                continue;
                            } else if let (Some(condition), Some(true_basic_block_id), Some(false_basic_block_id)) = (instruction.condition.clone(), instruction.if_true_dst_label, instruction.if_false_dst_label) {
                                let condition = self.resolve_operand(condition);
                                let true_label = basic_block_id_to_label.get_mut(&true_basic_block_id).unwrap().clone();
                                let false_label = basic_block_id_to_label.get_mut(&false_basic_block_id).unwrap().clone();

                                // Generate first jmp instruction
                                let mut jmp = Instruction::Jmp(Jmp::new_conditional(Operand::Label(true_label), Some(condition), Predicate::True));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );
                                jmp.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(jmp);

                                // Generate second jmp instruction
                                let mut jmp = Instruction::Jmp(Jmp::new_unconditional(Operand::Label(false_label)));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );
                                jmp.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(jmp);
                                continue;
                            }

                            panic!("Expected unconditional/conditional jump, got {}", instruction);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::BinOp(instruction) => {
                            if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv {
                                let quotient = self.resolve_operand(instruction.dst_operand.clone());
                                let remainder = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone());
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone());

                                let mut sdiv = Instruction::SDiv(SDiv::new(dividend, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    sdiv
                                );
                                sdiv.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(sdiv);
                                continue;

                            } else if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv {
                                let quotient = self.resolve_operand(instruction.dst_operand.clone());
                                let remainder = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone());
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone());

                                let mut udiv = Instruction::UDiv(UDiv::new(dividend, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    udiv
                                );
                                udiv.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(udiv);
                                continue;
                            } else if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem {
                                let quotient = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let remainder = self.resolve_operand(instruction.dst_operand.clone());
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone());
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone());

                                let mut sdiv = Instruction::SDiv(SDiv::new(dividend, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    sdiv
                                );
                                sdiv.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(sdiv);
                                continue;
                            } else if instruction.opcode == llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem {
                                let quotient = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(instruction.dst_operand.typed().size() as u32));
                                let remainder = self.resolve_operand(instruction.dst_operand.clone());
                                let dividend = self.resolve_operand(instruction.left_src_operand.clone());
                                let divisor = self.resolve_operand(instruction.right_src_operand.clone());

                                let mut udiv = Instruction::UDiv(UDiv::new(dividend, divisor, quotient, remainder));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    udiv
                                );
                                udiv.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(udiv);
                                continue;
                            }

                            let dst = self.resolve_operand(instruction.dst_operand.clone());
                            let src = self.resolve_operand(instruction.left_src_operand.clone());

                            // Generate immediate mov instruction
                            let mut mov = Instruction::Mov(Mov::new(src, dst.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}' (as preparation)",
                                instruction,
                                mov
                            );
                            mov.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(mov);

                            let src = self.resolve_operand(instruction.right_src_operand.clone());

                            match instruction.opcode {
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => {
                                    // Generate add instruction
                                    let mut add = Instruction::Add(Add::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        add
                                    );
                                    add.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(add);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
                                    // Generate add instruction
                                    let mut sub = Instruction::Sub(Sub::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        sub
                                    );
                                    sub.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(sub);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Mul => {
                                    // Generate add instruction
                                    let mut mul = Instruction::Mul(Mul::new(src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        mul
                                    );
                                    mul.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mul);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv => panic!("Udiv requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv => panic!("Sdiv requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem => panic!("Urem requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem => panic!("Urem requires special handling due to being three-address instruction"),
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Shl => {
                                    // Generate shift instruction
                                    let mut shift = Instruction::Shift(Shift::new(shift::Mode::Logical, shift::Direction::Left, src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        shift
                                    );
                                    shift.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(shift);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Lshr => {
                                    // Generate shift instruction
                                    let mut shift = Instruction::Shift(Shift::new(shift::Mode::Logical, shift::Direction::Right, src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        shift
                                    );
                                    shift.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(shift);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Ashr => {
                                    // Generate shift instruction
                                    let mut shift = Instruction::Shift(Shift::new(shift::Mode::Arithmtic, shift::Direction::Right, src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        shift
                                    );
                                    shift.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(shift);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::And => {
                                    // Generate and instruction
                                    let mut and = Instruction::And(And::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        and
                                    );
                                    and.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(and);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Or => {
                                    // Generate and instruction
                                    let mut and = Instruction::Or(Or::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        and
                                    );
                                    and.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(and);
                                }
                                llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Xor => {
                                    // Generate and instruction
                                    let mut and = Instruction::Xor(Xor::new(src, dst.clone() ));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        and
                                    );
                                    and.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(and);
                                }
                            }

                            if matches!(instruction.dst_operand.typed().as_ref(), LLVMType::Integer { width } if *width == 1) {
                                let mut and = Instruction::And(And::new(Operand::Immediate(Immediate::Imm8(1)), dst));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as postprocessing)",
                                    instruction,
                                    and
                                );
                                and.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(and);
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::CastOp(instruction) => {
                            match instruction.opcode {
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::Trunc => {
                                    let src = self.resolve_operand(instruction.src_operand.clone());
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());

                                    let tmp = Operand::LocalSymbol(self.curr_function_mut().allocate_symbol(instruction.src_operand.typed().size() as u32, instruction.src_operand.typed().alignment() as u32));

                                    // Generate mov instructions
                                    let mut mov0 = Instruction::Mov(Mov::new(src.clone(), tmp.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov0
                                    );
                                    mov0.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov0);

                                    let mut mov1 = Instruction::Mov(Mov::new(tmp.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        mov1
                                    );
                                    mov1.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov1);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::ZExt => {
                                    let src_size = instruction.src_operand.typed().size();
                                    let src_alignment = instruction.src_operand.alignment();
                                    let src = self.resolve_operand(instruction.src_operand.clone());

                                    let dst_size = instruction.dst_operand.typed().size();
                                    let dst_alignment = instruction.dst_operand.alignment();
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());

                                    // XXX: `i1` is always represented as `i8`, thus, `zext i1 x,
                                    // i8 y` will effectively result in `zext i8 x, i8 y` aka. a
                                    // normal `mov` instruction.
                                    if src_size == dst_size {
                                        let mut mov = Instruction::Mov(Mov::new(src, dst ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(mov);
                                        continue;
                                    }

                                    if src_size < 4 {

                                        let mut mov = Instruction::MovZx(MovZx::new(src, dst ));

                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(mov);
                                    } else {
                                        let size = usize::max(src_size, dst_size);
                                        let alignment = usize::max(src_alignment, dst_alignment);
                                        let tmp = Operand::LocalSymbol(self.curr_function_mut().allocate_symbol(size as u32, alignment as u32));

                                        // XXX:Optimize me to omit additional memory access
                                        let zero = match dst_size {
                                            1 => Operand::Immediate(Immediate::Imm8(0)),
                                            2 => Operand::Immediate(Immediate::Imm16(0)),
                                            4 => Operand::Immediate(Immediate::Imm32(0)),
                                            8 => Operand::Immediate(Immediate::Imm64(0)),
                                            _ => panic!(),
                                        };
                                        let mut mov = Instruction::Mov(Mov::new(zero, tmp.clone() ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(mov);

                                        let mut mov = Instruction::Mov(Mov::new(src, tmp.clone() ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(mov);

                                        let mut mov = Instruction::Mov(Mov::new(tmp, dst ));
                                        log::trace!(
                                            "Lowered '{}' to '{}'",
                                            instruction,
                                            mov
                                        );

                                        mov.set_debug_loc(location.clone());
                                        self.curr_function_mut().append_instruction(mov);
                                    }
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::SExt => {
                                    let src = self.resolve_operand(instruction.src_operand.clone());
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());

                                    let mut mov = Instruction::MovSx(MovSx::new(src, dst ));

                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        mov
                                    );

                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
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
                                    let src = self.resolve_operand(instruction.src_operand.clone());

                                    let dst_size = instruction.dst_operand.typed().size();
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());

                                    if src_size != dst_size {
                                        panic!();
                                    }

                                    let mut lowered = match src {
                                        Operand::LocalSymbol(_) | Operand::VariableSymbol(_) | Operand::FunctionSymbol(_) => {
                                            Instruction::Lea(Lea::new(src, dst, None, None, None))
                                        }
                                        Operand::Immediate(_) | Operand::VirtualRegister(_) | Operand::PhysicalRegister(_) => {
                                            Instruction::Mov(Mov::new(src, dst ))
                                        }
                                        _ => panic!(),
                                    };
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        lowered
                                    );
                                    lowered.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(lowered);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::IntToPtr => {
                                    let src_size = instruction.src_operand.typed().size();
                                    let src = self.resolve_operand(instruction.src_operand.clone());

                                    let dst_size = instruction.dst_operand.typed().size();
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());

                                    if src_size != dst_size {
                                        panic!();
                                    }

                                    let mut lowered = match src {
                                        Operand::LocalSymbol(_) | Operand::VariableSymbol(_) | Operand::FunctionSymbol(_) => {
                                            Instruction::Lea(Lea::new(src, dst, None, None, None))
                                        }
                                        Operand::Immediate(_) | Operand::VirtualRegister(_) | Operand::PhysicalRegister(_) => {
                                            Instruction::Mov(Mov::new(src, dst ))
                                        }
                                        _ => panic!(),
                                    };
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        lowered
                                    );
                                    lowered.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(lowered);
                                }
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::BitCast => todo!(),
                                llvm_ir_parser::parser::codes::opcode::CastOpcode::AddrspaceCast => todo!(),
                            }
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Gep(instruction) => {
                            let base_ty = instruction.base_ty.clone();
                            let offset = &instruction.offsets[..];
                            let src = instruction.src_operand.clone();
                            let dst = self.resolve_operand(instruction.dst_operand.clone());
                            self.resolve_gep(base_ty, src, Some(dst), offset);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Phi(instruction) => {
                            let dst = self.resolve_operand(instruction.dst_operand.clone());
                            let mut srcs = Vec::with_capacity(instruction.src_operands.len());
                            for (basic_block_id, src_operand) in instruction.src_operands.iter() {
                                let label = *basic_block_id_to_label.get(basic_block_id).unwrap();
                                let src = self.resolve_operand(src_operand.clone());
                                srcs.push((label, src));
                            }

                            // Generate phi instruction
                            let phi = Phi::new(srcs.into_iter(), dst);
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                phi
                            );

                            self.curr_function_mut().curr_basic_block_mut().add_phi(phi);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Switch(instruction) => {
                            log::warn!("Unoptimized switch instruction");
                            let left_src = self.resolve_operand(instruction.condition.clone());

                            let right_srcs: Vec<_> = instruction.values.iter().map(|operand| self.resolve_operand(operand.clone())).zip(instruction.labels.iter()).collect();
                            for (right_src, basic_block_id) in right_srcs {
                                let dst = Operand::VirtualRegister(self
                                    .curr_function_mut()
                                    .allocate_virtual_register(arch::WORD_SIZE as u32));

                                // Generate cmp instruction
                                let mut cmp = Instruction::Cmp(Cmp::new(left_src.clone(), right_src.clone(), Some(dst.clone()), Predicate::Eq));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    cmp
                                );

                                cmp.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(cmp);

                                // Generate jmp instruction
                                let label = basic_block_id_to_label.get(&basic_block_id).unwrap().clone();
                                let mut jmp = Instruction::Jmp(Jmp::new_conditional(Operand::Label(label), Some(dst), Predicate::Eq ));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );

                                jmp.set_debug_loc(location.clone());
                                self.curr_function_mut().append_instruction(jmp);
                            }

                            // Generate jmp instruction
                            let label = basic_block_id_to_label.get(&instruction.default_label).unwrap().clone();
                            let mut jmp = Instruction::Jmp(Jmp::new_unconditional(Operand::Label(label)));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                jmp
                            );

                            jmp.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(jmp);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Unreachable(_) => {
                            Instruction::Unreachable(Unreachable::new()).set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(Instruction::Unreachable(Unreachable::new()));
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Select(select) => {
                            let dst = self.resolve_operand(select.dst_operand.clone());
                            let condition = self.resolve_operand(select.condition.clone());

                            let true_src = match self.resolve_operand(select.true_operand.clone()) {
                                Operand::Immediate(imm) => {
                                    let dst = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(select.true_operand.typed().size() as u32));
                                    let src = Operand::Immediate(imm);
                                    let mut mov = Instruction::Mov(Mov::new(src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        select,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                    dst
                                }
                                operand => operand,
                            };
                            let false_src = match self.resolve_operand(select.false_operand.clone()) {
                                Operand::Immediate(imm) => {
                                    let dst = Operand::VirtualRegister(self.curr_function_mut().allocate_virtual_register(select.false_operand.typed().size() as u32));
                                    let src = Operand::Immediate(imm);
                                    let mut mov = Instruction::Mov(Mov::new(src, dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        select,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                    dst
                                }
                                operand => operand,
                            };

                            let mut cmov = Instruction::CMov(CMov::new(condition.clone(), Predicate::True, true_src.clone(), dst.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                select,
                                cmov
                            );
                            cmov.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(cmov);

                            let mut cmov = Instruction::CMov(CMov::new(condition.clone(), Predicate::False, false_src, dst.clone()));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                select,
                                cmov
                            );
                            cmov.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(cmov);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::ExtractValue(instruction) => {
                            let src = self.resolve_operand(instruction.src_operand.clone());
                            let dst = self.resolve_operand(instruction.dst_operand.clone());
                            let indices = &instruction.indices[..];

                            // XXX: Handle special case: src is register pair
                            if let Operand::VirtualRegisterPair(src_a, src_b) = src {
                                assert!(indices.len() == 1);

                                match indices[0] {
                                    0 => {
                                        let mov = Instruction::Mov(Mov::new(
                                            Operand::VirtualRegister(src_a),
                                            dst
                                        ));
                                        self.curr_function_mut()
                                            .curr_basic_block_mut()
                                            .append_instruction(mov);
                                    }
                                    1 => {
                                        let mov = Instruction::Mov(Mov::new(
                                            Operand::VirtualRegister(src_b),
                                            dst
                                        ));
                                        self.curr_function_mut()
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
                            let src = match self.resolve_operand(instruction.src_operand.clone()) {
                                Operand::VirtualRegister(operand) => {
                                    let virtual_reg_indirect= VirtualRegisterIndirect {
                                        virt_reg: operand,
                                        size: instruction.next_value.typed().size() as u32,
                                    };
                                    Operand::VirtualRegisterIndirect(virtual_reg_indirect)
                                }
                                _ => todo!(),
                            };
                            let expected = self.resolve_operand(instruction.expected_value.clone());
                            let desired = self.resolve_operand(instruction.next_value.clone());
                            let dst = self.resolve_operand(instruction.dst_operand.clone());
                            // XXX: Hacky way to simplify ordering constraints
                            let failure_ordering = Self::reslove_ordering(instruction.failure_ordering);
                            let success_ordering = Self::reslove_ordering(instruction.success_ordering);
                            let ordering = match success_ordering == failure_ordering {
                                true => success_ordering,
                                false => Ordering::SeqentialConsistency,
                            };

                            let mut cmpxchg = Instruction::AtomicCompareExchange(AtomicCompareExchange::new(dst, src, expected, desired, ordering));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                cmpxchg
                            );
                            cmpxchg.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(cmpxchg);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicRMW(instruction) => {
                            match instruction.opcode {
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Xchg => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());
                                    let src = match self.resolve_operand(instruction.src_operand.clone()) {
                                        Operand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect= VirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            Operand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone());

                                    // Generate immediate mov instruction
                                    let mut mov = Instruction::Mov(Mov::new(next_value.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                    let next_value = dst.clone();

                                    let mut exchange = Instruction::AtomicExchange(AtomicExchange::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange
                                    );
                                    exchange.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(exchange);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Add => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());
                                    let src = match self.resolve_operand(instruction.src_operand.clone()) {
                                        Operand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect = VirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            Operand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone());

                                    // Generate immediate mov instruction
                                    let mut mov = Instruction::Mov(Mov::new(next_value.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                    let next_value = dst.clone();

                                    let mut exchange_add = Instruction::AtomicExchangeAdd(AtomicExchangeAdd::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange_add
                                    );
                                    exchange_add.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(exchange_add);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Sub => {
                                    // Resolve source, next value, destination and ordering
                                    let ordering = Self::reslove_ordering(instruction.ordering);
                                    let dst = self.resolve_operand(instruction.dst_operand.clone());
                                    let src = match self.resolve_operand(instruction.src_operand.clone()) {
                                        Operand::VirtualRegister(operand) => {
                                            let virtual_reg_indirect = VirtualRegisterIndirect {
                                                virt_reg: operand,
                                                size: instruction.next_value.typed().size() as u32,
                                            };
                                            Operand::VirtualRegisterIndirect(virtual_reg_indirect)
                                        }
                                        _ => todo!(),
                                    };
                                    let next_value = self.resolve_operand(instruction.next_value.clone());

                                    // Generate immediate mov instruction
                                    let mut mov = Instruction::Mov(Mov::new(next_value.clone(), dst.clone()));
                                    log::trace!(
                                        "Lowered '{}' to '{}' (as preparation)",
                                        instruction,
                                        mov
                                    );
                                    mov.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(mov);
                                    let next_value = dst.clone();

                                    let mut exchange_sub = Instruction::AtomicExchangeSub(AtomicExchangeSub::new(src, next_value, dst, ordering));
                                    log::trace!(
                                        "Lowered '{}' to '{}'",
                                        instruction,
                                        exchange_sub
                                    );
                                    exchange_sub.set_debug_loc(location.clone());
                                    self.curr_function_mut().append_instruction(exchange_sub);
                                }
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::And => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Nand => todo!(),
                                llvm_ir_parser::parser::codes::opcode::RMWOperation::Or => todo!(),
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
                            let src = match self.resolve_operand(instruction.src_operand.clone()) {
                                Operand::VirtualRegister(virt_reg) => Operand::VirtualRegisterIndirect(VirtualRegisterIndirect { virt_reg, size: instruction.dst_operand.typed().size() as u32}),
                                src => src,
                            };
                            let dst = self.resolve_operand(instruction.dst_operand.clone());

                            let mut atomic_load = Instruction::AtomicLoad(AtomicLoad::new(src, dst, ordering));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                atomic_load
                            );

                            atomic_load.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(atomic_load);

                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicStore(instruction) => {
                            let ordering = Self::reslove_ordering(instruction.ordering);
                            let src = self.resolve_operand(instruction.src_operand.clone());
                            let dst = match self.resolve_operand(instruction.dst_operand.clone()) {
                                Operand::VirtualRegister(virt_reg) => Operand::VirtualRegisterIndirect(VirtualRegisterIndirect { virt_reg, size: instruction.src_operand.typed().size() as u32}),
                                dst => dst,
                            };

                            let mut atomic_store = Instruction::AtomicStore(AtomicStore::new(src, dst, ordering));

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                atomic_store
                            );

                            atomic_store.set_debug_loc(location.clone());
                            self.curr_function_mut().append_instruction(atomic_store);
                        }
                    }
                }
            }

            // Sanitize function
            self.curr_function_mut().sanitize();

            // Update index of each instruction
            self.curr_function_mut().update_position_numbers();
            self.reset_state();
        }

        //
        // Step 2: Lower global variables to global symbols
        //
        log::debug!("Lower global variable to global symbols");
        for global_var in jit.bitcode.global_variables.iter() {
            if !self
                .llvm_global_var_to_lir_global_variable
                .contains_key(global_var)
            {
                // Create new global variable
                let identifier = global_var.identifier.clone();
                let ty = global_var.explicit_ty.clone();
                let size = ty.size().try_into().unwrap();
                let alignment = ty.alignment().try_into().unwrap();
                let initializer = match &global_var.initializer {
                    Some(initializer) => self.resolve_static_operand(initializer.clone()),
                    None => Operand::Null(global_var.typed().size()),
                };
                let initializer = Box::new(initializer);
                let constant = global_var.constant;
                let global = global_var.linkage == LLVMLinkageCode::External;
                let external = global_var.initializer.is_none();
                let global_variable = GlobalVariable::new(
                    identifier,
                    size,
                    alignment,
                    initializer,
                    constant,
                    global,
                    external,
                );

                self.llvm_global_var_to_lir_global_variable
                    .insert(global_var.clone(), global_variable.clone());
            }
        }

        while let Some(function) = self.functions.pop() {
            jit.add_function(function);
        }

        while let Some((_, global_variable)) =
            self.llvm_global_var_to_lir_global_variable.pop_first()
        {
            jit.add_global_variable(global_variable);
        }

        mem::swap(&mut jit.debug_state, &mut self.debug_state);

        Ok(target)
    }
}
