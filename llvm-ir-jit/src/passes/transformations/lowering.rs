//! Lower LLVM IR to low-level internal intermediate representation.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use llvm_ir_parser::bitcode::instructions::instruction::BinaryInstruction;
use llvm_ir_parser::bitcode::instructions::instruction::HasDestinationOperand;

use crate::arch::arch;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::debug::location::Location as DebugLocation;
use crate::debug::state::Seed as DebugInfoSeed;
use crate::debug::state::State as DebugInfo;

use crate::lowered::add::Add as LirAdd;
use crate::lowered::and::And as LirAnd;
use crate::lowered::atomics::CompareExchange as LirAtomicCompareExchange;
use crate::lowered::atomics::Exchange as LirAtomicExchange;
use crate::lowered::atomics::ExchangeAdd as LirAtomicExchangeAdd;
use crate::lowered::atomics::ExchangeAnd as LirAtomicExchangeAnd;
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
use crate::lowered::xor::Xor as LirXor;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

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
pub struct LoweringPass {}

struct State {
    debug_info: Option<DebugInfo>,
    local_var_to_operand: BTreeMap<LLVMLocalVariableRef, LirOperand>,
}

impl State {
    const fn new(seed: DebugInfoSeed) -> Self {
        Self {
            debug_info: Some(DebugInfo::new(seed)),
            local_var_to_operand: BTreeMap::new(),
        }
    }
}

impl LoweringPass {
    /// Create a new `Lowering` pass.
    pub fn new() -> Self {
        Self {}
    }

    fn validate_asm_contrains(contrains: &str) -> bool {
        const VALID_CONTRAINS: [&'static str; 4] = ["=r,", "~{dirflag}", "~{fpsr}", "~{flags}"];
        for constrain in contrains.split(";") {
            if !VALID_CONTRAINS.contains(&constrain) {
                return false;
            }
        }

        true
    }

    /// Resolve a opearnd
    fn resolve_operand(
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
        operand: LLVMOperand,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        match operand {
            LLVMOperand::Constant(constant) => {
                Self::resolve_constant(state, compiler, compiler_state, constant, lir_function)
            }
            LLVMOperand::Function(function) => Self::resolve_function(
                state,
                compiler,
                compiler_state,
                function.upgrade().unwrap(),
                lir_function,
            ),
            LLVMOperand::GlobalVariable(global_var) => Self::resolve_global_variable(
                state,
                compiler,
                compiler_state,
                global_var,
                lir_function,
            ),
            LLVMOperand::LocalVariable(local_var) => Self::resolve_local_variable(
                state,
                compiler,
                compiler_state,
                local_var,
                lir_function,
            ),
            LLVMOperand::Metadata(_) => todo!(),
        }
    }

    fn resolve_static_operand(compiler: &Compiler, operand: LLVMOperand) -> LirOperand {
        match operand {
            LLVMOperand::Constant(constant) => match constant.as_ref() {
                LLVMConstant::Null { ty } => {
                    Self::resolve_static_constant_null(compiler, ty.clone())
                }
                LLVMConstant::Undef { ty } => {
                    Self::resolve_static_constant_null(compiler, ty.clone())
                }
                LLVMConstant::Poison { ty } => {
                    Self::resolve_static_constant_null(compiler, ty.clone())
                }
                LLVMConstant::Integer { ty, value } => {
                    Self::resolve_static_constant_immediate(compiler, ty.clone(), *value)
                }
                LLVMConstant::String { value, .. } => {
                    Self::resolve_static_constant_string(compiler, value.clone())
                }
                LLVMConstant::Aggregate { ty, values } => {
                    Self::resolve_static_constant_aggregate(compiler, ty.clone(), &values[..])
                }
                LLVMConstant::Data { values, .. } => {
                    Self::resovle_static_constant_data(compiler, &values[..])
                }
                LLVMConstant::CeBinop { .. } => panic!("No support for constant operation"),
                LLVMConstant::CeCast { .. } => panic!("No support for constant operation"),
                LLVMConstant::CeGep { .. } => panic!("No support for constant operation"),
                LLVMConstant::CeInboundsGep { .. } => panic!("No support for constant operation"),
                LLVMConstant::Float { .. } => panic!("No support for floating-point values"),
                LLVMConstant::Inlineasm { .. } => panic!("No support for inline assembly"),
            },
            LLVMOperand::Function(function) => {
                Self::resolve_static_function(compiler, function.upgrade().unwrap())
            }
            LLVMOperand::GlobalVariable(global_var) => {
                Self::resolve_static_global_variable(compiler, global_var.clone())
            }
            LLVMOperand::LocalVariable(_) => panic!(),
            LLVMOperand::Metadata(_) => todo!(),
        }
    }

    fn resolve_function(
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
        llvm_function: LLVMFunctionRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        let _ = state;
        let _ = compiler_state;

        let function_symbol = Self::resolve_static_function(compiler, llvm_function);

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

    fn resolve_static_function(compiler: &Compiler, function: LLVMFunctionRef) -> LirOperand {
        let symbol = compiler
            .symbols
            .get_by_identifier(&function.identifier)
            .unwrap();
        LirOperand::Symbol(symbol)
    }

    fn resolve_global_variable(
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
        global_var: LLVMGlobalVariableRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        let _ = state;
        let _ = compiler_state;
        let global_variable = Self::resolve_static_global_variable(compiler, global_var);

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

    fn resolve_static_global_variable(
        compiler: &Compiler,
        global_var: LLVMGlobalVariableRef,
    ) -> LirOperand {
        let symbol = compiler
            .symbols
            .get_by_identifier(&global_var.identifier)
            .unwrap();
        LirOperand::Symbol(symbol)
    }

    /// Resolve a local variable.
    fn resolve_local_variable(
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
        local_var: LLVMLocalVariableRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        let _ = compiler;
        let _ = compiler_state;

        if let Some(virt_reg) = state.local_var_to_operand.get(&local_var) {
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

                state
                    .local_var_to_operand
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

        state
            .local_var_to_operand
            .insert(local_var.clone(), operand.clone());
        operand
    }

    fn resolve_static_constant_null(compiler: &Compiler, ty: LLVMTypeRef) -> LirOperand {
        let _ = compiler;

        match ty.as_ref().size() {
            1 => LirOperand::Immediate(LirImmediate::Imm8(0)),
            2 => LirOperand::Immediate(LirImmediate::Imm16(0)),
            4 => LirOperand::Immediate(LirImmediate::Imm32(0)),
            8 => LirOperand::Immediate(LirImmediate::Imm64(0)),
            size => LirOperand::Null(size),
        }
    }

    fn resolve_constant_immediate(
        _state: &mut State,
        compiler: &Compiler,
        ty: LLVMTypeRef,
        value: isize,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        let _ = compiler;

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

    fn resolve_static_constant_immediate(
        compiler: &Compiler,
        ty: LLVMTypeRef,
        value: isize,
    ) -> LirOperand {
        let _ = compiler;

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
        compiler: &Compiler,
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
                        Self::resolve_static_constant_null(compiler, ty.clone())
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Undef { ty } => {
                        Self::resolve_static_constant_null(compiler, ty.clone())
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                        Self::resolve_static_constant_immediate(compiler, ty.clone(), *value)
                    }
                    llvm_ir_parser::bitcode::constant::Constant::String { value, .. } => {
                        Self::resolve_static_constant_string(compiler, value.clone())
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Aggregate { ty, values } => {
                        Self::resolve_static_constant_aggregate(compiler, ty.clone(), &values[..])
                    }
                    llvm_ir_parser::bitcode::constant::Constant::Data { ty, values } => {
                        Self::resolve_static_constant_aggregate(compiler, ty.clone(), &values[..])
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

                        let src = Self::resolve_static_operand(compiler, offset.src().clone());
                        let symbol = match src {
                            LirOperand::Symbol(symbol) => symbol,
                            _ => panic!("Unable to resolve source operand of CeGep: {}", src),
                        };
                        let displacement = isize::try_from(offset.displacement()).unwrap();
                        LirOperand::SymbolWithOffset(symbol, displacement)
                    }
                    _ => todo!("{:?}", constant),
                },
                LLVMOperand::Function(function) => {
                    Self::resolve_static_function(compiler, function.upgrade().unwrap())
                }
                LLVMOperand::GlobalVariable(global_var) => {
                    Self::resolve_static_global_variable(compiler, global_var.clone())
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

    fn resovle_static_constant_data(compiler: &Compiler, values: &[LLVMOperand]) -> LirOperand {
        let operands = values
            .iter()
            .map(|value| match value {
                LLVMOperand::Constant(constant) => {
                    Self::resolve_static_constant(compiler, constant.clone())
                }
                LLVMOperand::Function(function) => {
                    Self::resolve_static_function(compiler, function.upgrade().unwrap())
                }
                LLVMOperand::GlobalVariable(global_var) => {
                    Self::resolve_static_global_variable(compiler, global_var.clone())
                }
                LLVMOperand::LocalVariable(_) => todo!(),
                LLVMOperand::Metadata(_) => todo!(),
            })
            .collect();
        LirOperand::Blob(operands)
    }

    fn resolve_static_constant_string(compiler: &Compiler, value: Vec<u8>) -> LirOperand {
        let _ = compiler;

        LirOperand::String(value.clone())
    }

    fn resolve_constant(
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
        constant: LLVMConstantRef,
        lir_function: &mut LirFunction,
    ) -> LirOperand {
        match &*constant.as_ref() {
            llvm_ir_parser::bitcode::constant::Constant::Null { ty } => {
                Self::resolve_static_constant_null(compiler, ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Undef { ty } => {
                Self::resolve_static_constant_null(compiler, ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Poison { ty } => {
                Self::resolve_static_constant_null(compiler, ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                Self::resolve_constant_immediate(state, compiler, ty.clone(), *value, lir_function)
            }
            llvm_ir_parser::bitcode::constant::Constant::Float { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Aggregate { ty, values } => {
                Self::resolve_static_constant_aggregate(compiler, ty.clone(), &values[..])
            }
            llvm_ir_parser::bitcode::constant::Constant::String { value, .. } => {
                Self::resolve_static_constant_string(compiler, value.clone())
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
                let left_src_operand = Self::resolve_operand(
                    state,
                    compiler,
                    compiler_state,
                    left_src_operand.clone(),
                    lir_function,
                );
                let right_src_operand = Self::resolve_operand(
                    state,
                    compiler,
                    compiler_state,
                    right_src_operand.clone(),
                    lir_function,
                );
                match opcode {
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => todo!(),
                    llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
                        let sub = LirInstruction::Sub(LirSub::new(
                            left_src_operand,
                            right_src_operand,
                            dst_operand.clone(),
                        ));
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
                let operand = Self::resolve_operand(
                    state,
                    compiler,
                    compiler_state,
                    operand.clone(),
                    lir_function,
                );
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
            } => Self::resolve_gep(
                state,
                compiler,
                compiler_state,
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
            } => Self::resolve_gep(
                state,
                compiler,
                compiler_state,
                lir_function,
                base_ty.clone(),
                src_operand.clone(),
                None,
                &offsets[..],
            ),
            llvm_ir_parser::bitcode::constant::Constant::Data { values, .. } => {
                let blob = values
                    .iter()
                    .map(|value| {
                        Self::resolve_operand(
                            state,
                            compiler,
                            compiler_state,
                            value.clone(),
                            lir_function,
                        )
                    })
                    .collect();
                LirOperand::Blob(blob)
            }
            llvm_ir_parser::bitcode::constant::Constant::Inlineasm {
                asm_string,
                constraints_string,
                ..
            } => {
                if Self::validate_asm_contrains(constraints_string) {
                    todo!("Unsupported constrain list: {}", constraints_string);
                }

                LirOperand::InlineAssembly(asm_string.clone())
            }
        }
    }

    fn resolve_static_constant(compiler: &Compiler, constant: LLVMConstantRef) -> LirOperand {
        match &*constant.as_ref() {
            llvm_ir_parser::bitcode::constant::Constant::Null { ty } => {
                Self::resolve_static_constant_null(compiler, ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Undef { ty } => {
                Self::resolve_static_constant_null(compiler, ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Poison { ty } => {
                Self::resolve_static_constant_null(compiler, ty.clone())
            }
            llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                Self::resolve_static_constant_immediate(compiler, ty.clone(), *value)
            }
            llvm_ir_parser::bitcode::constant::Constant::Aggregate { ty, values } => {
                Self::resolve_static_constant_aggregate(compiler, ty.clone(), &values[..])
            }
            llvm_ir_parser::bitcode::constant::Constant::String { value, .. } => {
                Self::resolve_static_constant_string(compiler, value.clone())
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
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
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
        let mut src = Self::resolve_operand(
            state,
            compiler,
            compiler_state,
            src_operand.clone(),
            lir_function,
        );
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
                                    next_index = Some(Self::resolve_operand(
                                        state,
                                        compiler,
                                        compiler_state,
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
                                        shift.clone(),
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mov);

                                    // Step 2: offset = shift * local_var
                                    let offset = LirOperand::VirtualRegister(
                                        lir_function
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mul = LirInstruction::Mul(LirMul::new(
                                        shift,
                                        Self::resolve_local_variable(
                                            state,
                                            compiler,
                                            compiler_state,
                                            local_var.clone(),
                                            lir_function,
                                        ),
                                        offset.clone(),
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mul);

                                    // Step 3: dst = src + offset
                                    let dst = LirOperand::VirtualRegister(
                                        lir_function.allocate_virtual_register(8u32),
                                    );
                                    let lea = LirLea::new(
                                        src.clone(),
                                        dst.clone(),
                                        Some(offset),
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
                            // Implement array accesses either as scaled index
                            // or using addition/multiplications
                            let element_size = next_ty.size();
                            match element_size {
                                1 | 2 | 4 | 8 => {
                                    // Try to calculate scaled index
                                    next_scale = Some(LirImmediate::from(next_ty.size()));
                                    next_index = Some(Self::resolve_operand(
                                        state,
                                        compiler,
                                        compiler_state,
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
                                        shift.clone(),
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mov);

                                    // Step 2: offset = shift * local_var
                                    let offset = LirOperand::VirtualRegister(
                                        lir_function
                                            .allocate_virtual_register(local_var.size() as u32),
                                    );
                                    let mul = LirInstruction::Mul(LirMul::new(
                                        shift,
                                        Self::resolve_local_variable(
                                            state,
                                            compiler,
                                            compiler_state,
                                            local_var.clone(),
                                            lir_function,
                                        ),
                                        offset.clone(),
                                    ));
                                    lir_function.curr_basic_block_mut().append_instruction(mul);

                                    // Step 3: dst = src + offset
                                    let dst = LirOperand::VirtualRegister(
                                        lir_function.allocate_virtual_register(8u32),
                                    );
                                    let lea = LirLea::new(
                                        src.clone(),
                                        dst.clone(),
                                        Some(offset),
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
        state: &mut State,
        compiler: &Compiler,
        compiler_state: &CompilerState,
        metadata: LLVMMetadataRef,
    ) -> DebugLocation {
        let _ = compiler_state;

        if let LLVMMetadata::DebugLocation {
            line,
            column,
            scope,
            ..
        } = &*metadata.as_ref()
        {
            let scope = compiler.bitcode.get_metadata_by_id(*scope);
            if let LLVMMetadata::Subprogram { file, .. } = &*scope.as_ref() {
                let file = compiler.bitcode.get_metadata_by_id(file.unwrap());
                if let LLVMMetadata::File {
                    file, directory, ..
                } = &*file.as_ref()
                {
                    match (
                        directory.as_ref().map(|dir| &*dir.as_ref()),
                        &*file.as_ref(),
                    ) {
                        (None, LLVMMetadata::String { string: file }) => {
                            return state.debug_info.as_mut().unwrap().create_location(
                                file.clone(),
                                *line,
                                *column,
                            );
                        }
                        (
                            Some(LLVMMetadata::String { string: directory }),
                            LLVMMetadata::String { string: file },
                        ) => {
                            let file = alloc::format!("{}/{}", directory, file);
                            return state
                                .debug_info
                                .as_mut()
                                .unwrap()
                                .create_location(file, *line, *column);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                }
            }

            if let LLVMMetadata::LexicalBlock { file, .. } = &*scope.as_ref() {
                let file = compiler.bitcode.get_metadata_by_id(file.unwrap());
                if let LLVMMetadata::File {
                    file, directory, ..
                } = &*file.as_ref()
                {
                    match (
                        directory.as_ref().map(|dir| &*dir.as_ref()),
                        &*file.as_ref(),
                    ) {
                        (None, LLVMMetadata::String { string: file }) => {
                            return state.debug_info.as_mut().unwrap().create_location(
                                file.clone(),
                                *line,
                                *column,
                            );
                        }
                        (
                            Some(LLVMMetadata::String { string: directory }),
                            LLVMMetadata::String { string: file },
                        ) => {
                            let file = alloc::format!("{}/{}", directory, file);
                            return state
                                .debug_info
                                .as_mut()
                                .unwrap()
                                .create_location(file, *line, *column);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                }
            }
        }

        if let LLVMMetadata::Subprogram { scope, line, .. } = &*metadata.as_ref() {
            let scope = compiler.bitcode.get_metadata_by_id(*scope);
            if let LLVMMetadata::File {
                file, directory, ..
            } = &*scope.as_ref()
            {
                match (
                    directory.as_ref().map(|dir| &*dir.as_ref()),
                    &*file.as_ref(),
                ) {
                    (None, LLVMMetadata::String { string: file }) => {
                        return state.debug_info.as_mut().unwrap().create_location(
                            file.clone(),
                            *line,
                            0,
                        );
                    }
                    (
                        Some(LLVMMetadata::String { string: directory }),
                        LLVMMetadata::String { string: file },
                    ) => {
                        let file = alloc::format!("{}/{}", directory, file);
                        return state
                            .debug_info
                            .as_mut()
                            .unwrap()
                            .create_location(file, *line, 0);
                    }
                    _ => { /* Nothing to do here! */ }
                }
            }
        }

        panic!("Unsupported location metadata: {}", metadata);
    }

    /// Lower given [`LLVMGlobalVariableRef`].
    pub fn lower_global_variable(
        compiler: &Compiler,
        global_var: LLVMGlobalVariableRef,
    ) -> LirGlobalVariable {
        let identifier = global_var.identifier.clone();
        let symbol = compiler.symbols.get_by_identifier(&identifier).unwrap();
        let ty = global_var.explicit_ty.clone();
        let size = ty.size().try_into().unwrap();
        let alignment = ty.alignment().try_into().unwrap();
        let initializer = match &global_var.initializer {
            Some(initializer) => Self::resolve_static_operand(compiler, initializer.clone()),
            None => LirOperand::Null(global_var.typed().size()),
        };
        let initializer = Box::new(initializer);
        let constant = global_var.constant;
        let global = global_var.linkage == LLVMLinkageCode::External;
        let external = global_var.initializer.is_none();

        LirGlobalVariable::new(
            identifier,
            symbol,
            size,
            alignment,
            initializer,
            constant,
            global,
            external,
        )
    }
}

impl Pass for LoweringPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lowering]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, state: &mut CompilerState) {
        state.invalidate_lowered_function();
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::Lowering,
            symbol.identifier()
        );

        let mut state = State::new(compiler.debug_info_seed.clone());

        //
        // Step 1: Lower function
        //

        // Create empty lowered function.
        let llvm_function = compiler
            .bitcode
            .declared_functions
            .iter()
            .find(|function| function.identifier == symbol.identifier())
            .unwrap();
        let mut lir_function = LirFunction::new(symbol);

        // Update debugging location
        if let Some(metadata) = &llvm_function.metadata {
            let metadata = compiler.bitcode.get_metadata_by_id(*metadata);
            let debug_location =
                Self::resolve_metadata_location(&mut state, compiler, compiler_state, metadata);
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

        // In case of prototype: skip lowering of instructions
        if lir_function.external() {
            compiler_state.set_lowered_function(lir_function);
            return Ok(target);
        }

        // Allocate a virtual register for each parameter
        for parameter in llvm_function.parameters.iter() {
            let param_virt_reg = match Self::resolve_local_variable(
                &mut state,
                compiler,
                compiler_state,
                parameter.clone(),
                &mut lir_function,
            ) {
                LirOperand::VirtualRegister(virt_reg) => virt_reg,
                _ => panic!(),
            };
            lir_function.add_virt_parameter_register(param_virt_reg.clone());
        }

        //
        // Step 2: Lower instructions
        //
        for basic_block in llvm_function.basic_blocks.iter() {
            // Get label of basic block
            let label = *basic_block_id_to_label.get(&basic_block.get_id()).unwrap();

            // Create a new basic block
            lir_function.create_basic_block(label);

            for instruction in basic_block.instructions.iter() {
                let location = match instruction.get_debug_info() {
                    Some(debug_info) => Some(Self::resolve_metadata_location(
                        &mut state,
                        compiler,
                        compiler_state,
                        debug_info.clone(),
                    )),
                    None => None,
                };

                match &*instruction.as_ref() {
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Alloca(instruction) => {
                        let size = instruction.ty.as_ref().size() as u32;
                        let alignment = instruction.alignment as u32;

                        let operand = LirOperand::LocalVariable(lir_function.allocate_local_variable(size, alignment));
                        match &instruction.dst_operand {
                            LLVMOperand::LocalVariable(local_var) => {
                                state.local_var_to_operand.insert(local_var.clone(), operand.clone());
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
                        let src = Self::resolve_operand(&mut state, compiler, compiler_state, store.src_operand.clone(), &mut lir_function);
                        let dst = match Self::resolve_operand(&mut state, compiler, compiler_state, store.dst_operand.clone(), &mut lir_function) {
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Ret(ret) => {
                        let mut instruction = match &ret.operand {
                            Some(operand) => {
                                let operand = Self::resolve_operand(&mut state, compiler, compiler_state, operand.clone(), &mut lir_function);
                                LirInstruction::Ret(LirRet::new(Some(operand)))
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Load(load) => {
                        let src = match Self::resolve_operand(&mut state, compiler, compiler_state, load.src_operand.clone(), &mut lir_function) {
                            LirOperand::VirtualRegister(virt_reg) => LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg, size: load.dst_operand.typed().size() as u32}),
                            src => src,
                        };
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, load.dst_operand.clone(), &mut lir_function);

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
                            // (LirOperand::LocalVariable(src), LirOperand::VirtualRegisterPair(dst_a, dst_b)) => {
                            //     let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                            //     let mut lea = LirInstruction::Lea(LirLea::new(LirOperand::LocalVariable(src.clone()), LirOperand::VirtualRegister(tmp.clone()), None, None, Some(LirImmediate::Imm8(0))));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}' (as preparation)",
                            //         instruction,
                            //         lea
                            //     );
                            //     lea.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(lea);

                            //     let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: tmp, size: dst_a.size() as u32}), LirOperand::VirtualRegister(dst_a.clone())));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}'",
                            //         load,
                            //         mov
                            //     );
                            //     mov.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(mov);

                            //     let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                            //     let mut lea = LirInstruction::Lea(LirLea::new(LirOperand::LocalVariable(src), LirOperand::VirtualRegister(tmp.clone()), None, None, Some(LirImmediate::Imm8(dst_a.size() as u8))));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}' (as preparation)",
                            //         instruction,
                            //         lea
                            //     );
                            //     lea.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(lea);

                            //     let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: tmp, size: dst_b.size() as u32}), LirOperand::VirtualRegister(dst_b.clone())));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}'",
                            //         load,
                            //         mov
                            //     );
                            //     mov.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(mov);
                            // }
                            // (LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: src, size}), LirOperand::VirtualRegisterPair(dst_a, dst_b)) => {
                            //     assert!(size as usize == dst_a.size() + dst_b.size());
                            //     let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: src.clone(), size: dst_a.size() as u32}), LirOperand::VirtualRegister(dst_a.clone())));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}'",
                            //         load,
                            //         mov
                            //     );
                            //     mov.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(mov);

                            //     let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                            //     let mut lea = LirInstruction::Lea(LirLea::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: src, size}), LirOperand::VirtualRegister(tmp.clone()), None, None, Some(LirImmediate::Imm8(dst_a.size() as u8))));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}' (as preparation)",
                            //         instruction,
                            //         lea
                            //     );
                            //     lea.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(lea);

                            //     let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect{virt_reg: tmp, size: dst_b.size() as u32}), LirOperand::VirtualRegister(dst_b.clone())));
                            //     log::trace!(
                            //         "Lowered '{}' to '{}'",
                            //         load,
                            //         mov
                            //     );
                            //     mov.set_debug_loc(location.clone());
                            //     lir_function.append_instruction(mov);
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
                            }                           // }
                            (LirOperand::VirtualRegisterIndirect(src), LirOperand::VirtualRegisterPair(dst_a, dst_b)) => {
                                let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg: src.virt_reg.clone(), size: dst_a.size() as _}), LirOperand::VirtualRegister(dst_a.clone())));
                                log::trace!(
                                    "Lowered '{}' to '{}' (part 1)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                let tmp = lir_function.allocate_virtual_register(arch::WORD_SIZE as u32);
                                let mut lea = LirInstruction::Add(LirAdd::new(LirOperand::VirtualRegister(src.virt_reg), LirOperand::Immediate(LirImmediate::Imm8(dst_a.size() as _)), LirOperand::VirtualRegister(tmp.clone())));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    lea
                                );
                                lea.set_debug_loc(location.clone());
                                lir_function.append_instruction(lea);

                                let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg: tmp, size: dst_b.size() as _}), LirOperand::VirtualRegister(dst_b.clone())));
                                log::trace!(
                                    "Lowered '{}' to '{}' (part 2)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);
                            }
                            (src, dst) => panic!("Unexpected source/destination combination for MOV: {}/{} ({})", src, dst, instruction),
                        }
                    }

                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::ICmp(instruction) => {
                        let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.left_src_operand.clone(), &mut lir_function);
                        let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.right_src_operand.clone(), &mut lir_function);
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);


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
                            let condition = match Self::resolve_operand(&mut state, compiler, compiler_state, condition, &mut lir_function) {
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
                            let mut jmp = LirInstruction::Jmp(LirJmp::new_conditional(LirOperand::Label(false_label), Some(condition), LirPredicate::False));
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                jmp
                            );
                            jmp.set_debug_loc(location.clone());
                            lir_function.append_instruction(jmp);

                            // Generate second jmp instruction
                            let mut jmp = LirInstruction::Jmp(LirJmp::new_unconditional(LirOperand::Label(true_label)));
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

                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Gep(instruction) => {
                        let base_ty = instruction.base_ty.clone();
                        let offset = &instruction.offsets[..];
                        let src = instruction.src_operand.clone();
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                        Self::resolve_gep(&mut state, compiler, compiler_state, &mut lir_function, base_ty, src, Some(dst), offset);
                    }
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Phi(instruction) => {
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                        let mut srcs = Vec::with_capacity(instruction.src_operands.len());
                        for (basic_block_id, src_operand) in instruction.src_operands.iter() {
                            let label = *basic_block_id_to_label.get(basic_block_id).unwrap();
                            // XXX: Handle global variables, such as
                            //   %313 = phi ptr [ @.str.5, %310 ], [ @.str.6, %311 ]
                            // correctly.
                            let src = if let LLVMOperand::GlobalVariable(global_var) = src_operand {
                                Self::resolve_static_global_variable(compiler, global_var.clone())
                            } else if let LLVMOperand::Constant(constant) = src_operand {
                                Self::resolve_static_constant(compiler, constant.clone())
                            } else {
                                Self::resolve_operand(&mut state, compiler, compiler_state, src_operand.clone(), &mut lir_function)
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::CastOp(instruction) => {
                        match instruction.opcode {
                            llvm_ir_parser::parser::codes::opcode::CastOpcode::Trunc => {
                                let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);

                                let tmp = LirOperand::LocalVariable(lir_function.allocate_local_variable(instruction.src_operand.typed().size() as u32, instruction.src_operand.typed().alignment() as u32));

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
                                let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);

                                let dst_size = instruction.dst_operand.typed().size();
                                let dst_alignment = instruction.dst_operand.alignment();
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);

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
                                    let tmp = LirOperand::LocalVariable(lir_function.allocate_local_variable(size as u32, alignment as u32));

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
                                let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);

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
                                let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);

                                let dst_size = instruction.dst_operand.typed().size();
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);

                                if src_size != dst_size {
                                    panic!();
                                }

                                let mut lowered = match src {
                                    LirOperand::LocalVariable(_) | LirOperand::Symbol(_) => {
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
                                let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);

                                let dst_size = instruction.dst_operand.typed().size();
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);

                                if src_size != dst_size {
                                    panic!();
                                }

                                let mut lowered = match src {
                                    LirOperand::LocalVariable(_) | LirOperand::Symbol(_) => {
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
                        let dst = match instruction.dst_operand.as_ref(){
                            Some(dst) => Some(Self::resolve_operand(&mut state, compiler, compiler_state, dst.clone(), &mut lir_function)),
                            None => None,
                        };
                        let mut parameters = Vec::new();

                        for parameter in instruction.parameters.iter().take(arch::NUM_PARAM_REGS) {
                            match parameter {
                                LLVMOperand::Function(func) => {
                                    // Generate immediate mov instruction
                                    let src = Self::resolve_operand(&mut state, compiler, compiler_state, LLVMOperand::Function(func.clone()), &mut lir_function);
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
                                    let src = Self::resolve_constant(&mut state, compiler, compiler_state, constant.clone(), &mut lir_function);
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
                                    let parameter = Self::resolve_operand(&mut state, compiler, compiler_state, parameter.clone(), &mut lir_function);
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
                                            parameter
                                        }
                                        LirOperand::Symbol(_) => todo!(),
                                        LirOperand::Immediate(_) => todo!(),
                                        LirOperand::VirtualRegisterIndirect(_) => todo!(),
                                        _ => panic!(),
                                    };
                                    parameters.push(parameter);
                                }
                                LLVMOperand::Metadata(_) => todo!(),
                            }
                        }
                        for parameter in instruction.parameters.iter().skip(arch::NUM_PARAM_REGS) {
                            let parameter = match parameter {
                                LLVMOperand::Constant(constant) => Self::resolve_static_constant(compiler, constant.clone()),
                                LLVMOperand::Function(_) | LLVMOperand::GlobalVariable(_) | LLVMOperand::LocalVariable(_) => {
                                    let parameter = Self::resolve_operand(&mut state, compiler, compiler_state, parameter.clone(), &mut lir_function);
                                    match parameter {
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
                                            parameter
                                        }
                                        LirOperand::Symbol(_) => todo!(),
                                        LirOperand::Immediate(_) => todo!(),
                                        LirOperand::VirtualRegisterIndirect(_) => todo!(),
                                        _ => panic!(),
                                    }
                                }
                                LLVMOperand::Metadata(_) => todo!(),
                            };
                            parameters.push(parameter);
                        }

                        let target = match &instruction.func {
                            LLVMOperand::Function(func) => Self::resolve_static_function(compiler, func.upgrade().unwrap()),
                            _ => Self::resolve_operand(&mut state, compiler, compiler_state, instruction.func.clone(), &mut lir_function),
                        };

                        let call = LirCall::new(parameters.into_iter(), target, dst);

                        // Generate call instruction
                        let mut call = LirInstruction::Call(call);
                        log::trace!(
                            "Lowered '{}' to '{}'",
                            instruction,
                            call
                        );

                        call.set_debug_loc(location.clone());
                        lir_function.append_instruction(call);
                    }
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Select(select) => {
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, select.dst_operand.clone(), &mut lir_function);
                        let condition = Self::resolve_operand(&mut state, compiler, compiler_state, select.condition.clone(), &mut lir_function);

                        let true_src = match Self::resolve_operand(&mut state, compiler, compiler_state, select.true_operand.clone(), &mut lir_function) {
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
                        let false_src = match Self::resolve_operand(&mut state, compiler, compiler_state, select.false_operand.clone(), &mut lir_function) {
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Switch(instruction) => {
                        let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.condition.clone(), &mut lir_function);

                        let right_srcs: Vec<_> = instruction.values.iter().map(|operand| Self::resolve_operand(&mut state, compiler, compiler_state, operand.clone(), &mut lir_function)).zip(instruction.labels.iter()).collect();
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::BinOp(instruction) => {
                        let (dst, fixup) = match instruction.dst_operand.typed().as_ref() {
                            LLVMType::Integer { width } if *width == 1 => {
                                let fixup = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_destination_operand(), &mut lir_function);
                                let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(1));
                                (tmp, fixup)
                            }
                            _ => {
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_destination_operand(), &mut lir_function);
                                let fixup = dst.clone();
                                (dst, fixup)
                            }
                        };

                        let mut bin_op = match instruction.opcode {
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Add => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Add(LirAdd::new(left_src, right_src, dst.clone()))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sub => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Sub(LirSub::new(left_src, right_src, dst.clone()))

                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Mul => {
                                let left_src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function) {
                                    operand @ LirOperand::Immediate(immediate) => {
                                        // XXX: Generate immediate mov instruction (to satisfy register
                                        // constraint of x86)
                                        let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(immediate.size() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(operand, tmp.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        tmp
                                    }
                                    left_src @ LirOperand::VirtualRegister(_) => left_src,
                                    _ => todo!(),
                                };
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Mul(LirMul::new(left_src, right_src, dst.clone()))

                            },
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Udiv => {
                                let divisor = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let dividend = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function) {
                                    operand @ LirOperand::VirtualRegister(_) => operand,
                                    operand @ LirOperand::Immediate(_) => {
                                        // Generate immediate mov instruction (to satisfy register constraints of x86)
                                        let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(operand.try_size().unwrap() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(operand, tmp.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        tmp
                                    }
                                    _ => todo!(),
                                };
                                let quotient = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_destination_operand(), &mut lir_function);

                                LirInstruction::UDiv(LirUDiv::division(dividend, divisor, quotient))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Sdiv => {
                                let divisor = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let dividend = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function) {
                                    operand @ LirOperand::VirtualRegister(_) => operand,
                                    operand @ LirOperand::Immediate(_) => {
                                        // Generate immediate mov instruction (to satisfy register constraints of x86)
                                        let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(operand.try_size().unwrap() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(operand, tmp.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        tmp
                                    }
                                    _ => todo!(),
                                };
                                let quotient = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_destination_operand(), &mut lir_function);

                                LirInstruction::SDiv(LirSDiv::division(dividend, divisor, quotient))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Urem => {
                                let divisor = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let dividend = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function) {
                                    operand @ LirOperand::VirtualRegister(_) => operand,
                                    operand @ LirOperand::Immediate(_) => {
                                        // Generate immediate mov instruction (to satisfy register constraints of x86)
                                        let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(operand.try_size().unwrap() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(operand, tmp.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        tmp
                                    }
                                    _ => todo!(),
                                };
                                let remainder = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_destination_operand(), &mut lir_function);

                                LirInstruction::UDiv(LirUDiv::remainder(dividend, divisor, remainder))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Srem => {
                                let divisor = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let dividend = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function) {
                                    operand @ LirOperand::VirtualRegister(_) => operand,
                                    operand @ LirOperand::Immediate(_) => {
                                        // Generate immediate mov instruction (to satisfy register constraints of x86)
                                        let tmp = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(operand.try_size().unwrap() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(operand, tmp.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);

                                        tmp
                                    }
                                    _ => todo!(),
                                };
                                let remainder = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_destination_operand(), &mut lir_function);

                                LirInstruction::SDiv(LirSDiv::remainder(dividend, divisor, remainder))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Shl => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Shift(LirShift::new(shift::Mode::Arithmtic, shift::Direction::Left, left_src, right_src, dst.clone()))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Lshr => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Shift(LirShift::new(shift::Mode::Logical, shift::Direction::Right, left_src, right_src, dst.clone()))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Ashr => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Shift(LirShift::new(shift::Mode::Arithmtic, shift::Direction::Right, left_src, right_src, dst.clone()))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::And => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::And(LirAnd::new(left_src, right_src, dst.clone()))

                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Or => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Or(LirOr::new(left_src, right_src, dst.clone()))
                            }
                            llvm_ir_parser::parser::codes::opcode::BinaryOpcode::Xor => {
                                let left_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_left_operand(), &mut lir_function);
                                let right_src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.get_right_operand(), &mut lir_function);

                                LirInstruction::Xor(LirXor::new(left_src, right_src, dst.clone()))

                            }
                        };

                        log::trace!(
                            "Lowered '{}' to '{}'",
                            instruction,
                            bin_op
                        );
                        bin_op.set_debug_loc(location.clone());
                        lir_function.append_instruction(bin_op);

                        if dst != fixup {
                            let mut and = LirInstruction::And(LirAnd::new(dst, LirOperand::Immediate(LirImmediate::Imm8(1)), fixup));
                            log::trace!(
                                "Lowered '{}' to '{}' (as postprocessing)",
                                instruction,
                                and
                            );
                            and.set_debug_loc(location.clone());
                            lir_function.append_instruction(and);
                        }
                    }
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Unreachable(_) => {
                        LirInstruction::Unreachable(LirUnreachable::new()).set_debug_loc(location.clone());
                        lir_function.append_instruction(LirInstruction::Unreachable(LirUnreachable::new()));
                    }llvm_ir_parser::bitcode::instructions::instruction::Instruction::ExtractValue(instruction) => {
                        let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicRMW(instruction) => {
                        match instruction.opcode {
                            llvm_ir_parser::parser::codes::opcode::RMWOperation::Xchg => {
                                // Resolve source, next value, destination and ordering
                                let ordering = Self::reslove_ordering(instruction.ordering);
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                                let src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function) {
                                    LirOperand::VirtualRegister(operand) => {
                                        let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                            virt_reg: operand,
                                            size: instruction.next_value.typed().size() as u32,
                                        };
                                        LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                    }
                                    _ => todo!(),
                                };

                                let next_value = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.next_value.clone(), &mut lir_function) {
                                    LirOperand::Immediate(immediate) => {
                                        let next_value = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(immediate.size() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::Immediate(immediate), next_value.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        next_value
                                    }
                                    operand => operand,
                                };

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
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                                let src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function) {
                                    LirOperand::VirtualRegister(operand) => {
                                        let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                            virt_reg: operand,
                                            size: instruction.next_value.typed().size() as u32,
                                        };
                                        LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                    }
                                    _ => todo!(),
                                };

                                let next_value = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.next_value.clone(), &mut lir_function) {
                                    LirOperand::Immediate(immediate) => {
                                        let next_value = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(immediate.size() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::Immediate(immediate), next_value.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        next_value
                                    }
                                    operand => operand,
                                };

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
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                                let src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function) {
                                    LirOperand::VirtualRegister(operand) => {
                                        let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                            virt_reg: operand,
                                            size: instruction.next_value.typed().size() as u32,
                                        };
                                        LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                    }
                                    _ => todo!(),
                                };

                                let next_value = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.next_value.clone(), &mut lir_function) {
                                    LirOperand::Immediate(immediate) => {
                                        let next_value = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(immediate.size() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::Immediate(immediate), next_value.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        next_value
                                    }
                                    operand => operand,
                                };

                                let mut exchange_add = LirInstruction::AtomicExchangeSub(LirAtomicExchangeSub::new(src, next_value, dst, ordering));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    exchange_add
                                );
                                exchange_add.set_debug_loc(location.clone());
                                lir_function.append_instruction(exchange_add);
                            }
                            llvm_ir_parser::parser::codes::opcode::RMWOperation::And => {
                                // Resolve source, next value, destination and ordering
                                let ordering = Self::reslove_ordering(instruction.ordering);
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                                let src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function) {
                                    LirOperand::VirtualRegister(operand) => {
                                        let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                            virt_reg: operand,
                                            size: instruction.next_value.typed().size() as u32,
                                        };
                                        LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                    }
                                    _ => todo!(),
                                };

                                let next_value = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.next_value.clone(), &mut lir_function) {
                                    LirOperand::Immediate(immediate) => {
                                        let next_value = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(immediate.size() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::Immediate(immediate), next_value.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        next_value
                                    }
                                    operand => operand,
                                };

                                let mut exchange_and = LirInstruction::AtomicExchangeAnd(LirAtomicExchangeAnd::new(src, next_value, dst, ordering));
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    exchange_and
                                );
                                exchange_and.set_debug_loc(location.clone());
                                lir_function.append_instruction(exchange_and);
                            }
                            llvm_ir_parser::parser::codes::opcode::RMWOperation::Nand => todo!(),
                            llvm_ir_parser::parser::codes::opcode::RMWOperation::Or => {
                                // Resolve source, next value, destination and ordering
                                let ordering = Self::reslove_ordering(instruction.ordering);
                                let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);
                                let src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function) {
                                    LirOperand::VirtualRegister(operand) => {
                                        let virtual_reg_indirect = LirVirtualRegisterIndirect {
                                            virt_reg: operand,
                                            size: instruction.next_value.typed().size() as u32,
                                        };
                                        LirOperand::VirtualRegisterIndirect(virtual_reg_indirect)
                                    }
                                    _ => todo!(),
                                };

                                let next_value = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.next_value.clone(), &mut lir_function) {
                                    LirOperand::Immediate(immediate) => {
                                        let next_value = LirOperand::VirtualRegister(lir_function.allocate_virtual_register(immediate.size() as _));
                                        let mut mov = LirInstruction::Mov(LirMov::new(LirOperand::Immediate(immediate), next_value.clone()));
                                        log::trace!(
                                            "Lowered '{}' to '{}' (as preparation)",
                                            instruction,
                                            mov
                                        );
                                        mov.set_debug_loc(location.clone());
                                        lir_function.append_instruction(mov);
                                        next_value
                                    }
                                    operand => operand,
                                };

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
                        let src = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function) {
                            LirOperand::VirtualRegister(virt_reg) => LirOperand::VirtualRegisterIndirect(LirVirtualRegisterIndirect { virt_reg, size: instruction.dst_operand.typed().size() as u32}),
                            src => src,
                        };
                        let dst = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function);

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
                        let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);
                        let dst = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function) {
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
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::CompareExchange(instruction) => {
                        let success_ordering = Self::reslove_ordering(instruction.success_ordering);
                        let failure_ordering = Self::reslove_ordering(instruction.failure_ordering);

                        let ordering = match (success_ordering, failure_ordering) {
                            (LirOrdering::Relaxed, LirOrdering::Relaxed) => LirOrdering::Relaxed,
                            (LirOrdering::Relaxed, LirOrdering::Acquire) => todo!(),
                            (LirOrdering::Relaxed, LirOrdering::Release) => todo!(),
                            (LirOrdering::Relaxed, LirOrdering::AcquireRelease) => todo!(),
                            (LirOrdering::Relaxed, LirOrdering::SeqentialConsistency) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::Acquire, LirOrdering::Relaxed) => LirOrdering::Acquire,
                            (LirOrdering::Acquire, LirOrdering::Acquire) => todo!(),
                            (LirOrdering::Acquire, LirOrdering::Release) => todo!(),
                            (LirOrdering::Acquire, LirOrdering::AcquireRelease) => todo!(),
                            (LirOrdering::Acquire, LirOrdering::SeqentialConsistency) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::Release, LirOrdering::Relaxed) => LirOrdering::Release,
                            (LirOrdering::Release, LirOrdering::Acquire) => todo!(),
                            (LirOrdering::Release, LirOrdering::Release) => todo!(),
                            (LirOrdering::Release, LirOrdering::AcquireRelease) => todo!(),
                            (LirOrdering::Release, LirOrdering::SeqentialConsistency) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::AcquireRelease, LirOrdering::Relaxed) => LirOrdering::AcquireRelease,
                            (LirOrdering::AcquireRelease, LirOrdering::Acquire) => todo!(),
                            (LirOrdering::AcquireRelease, LirOrdering::Release) => todo!(),
                            (LirOrdering::AcquireRelease, LirOrdering::AcquireRelease) => todo!(),
                            (LirOrdering::AcquireRelease, LirOrdering::SeqentialConsistency) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::SeqentialConsistency, LirOrdering::Relaxed) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::SeqentialConsistency, LirOrdering::Acquire) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::SeqentialConsistency, LirOrdering::Release) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::SeqentialConsistency, LirOrdering::AcquireRelease) => LirOrdering::SeqentialConsistency,
                            (LirOrdering::SeqentialConsistency, LirOrdering::SeqentialConsistency) => LirOrdering::SeqentialConsistency,
                        };

                        let src = Self::resolve_operand(&mut state, compiler, compiler_state, instruction.src_operand.clone(), &mut lir_function);
                        let (dst, success) = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.dst_operand.clone(), &mut lir_function) {
                            LirOperand::VirtualRegisterPair(dst, success) => {
                                let dst = LirOperand::VirtualRegister(dst);
                                let success = LirOperand::VirtualRegister(success);
                                (dst, success)
                            }
                            dst => panic!("Unexpected destination operand: {} ({})", dst, instruction),
                        };
                        let expected = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.expected_value.clone(), &mut lir_function) {
                            expected @ LirOperand::Immediate(_) => {
                                let tmp = LirOperand::VirtualRegister(
                                    lir_function.allocate_virtual_register(expected.try_size().unwrap() as u32),
                                );

                                let mut mov = LirInstruction::Mov(LirMov::new(expected, tmp.clone()));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                tmp
                            },
                            expected @ LirOperand::VirtualRegister(_) => expected,
                            expected => panic!("Unexpected expected operand: {} ({})", expected, instruction),
                        };
                        let desired = match Self::resolve_operand(&mut state, compiler, compiler_state, instruction.next_value.clone(), &mut lir_function) {
                            expected @ LirOperand::Immediate(_) => {
                                let tmp = LirOperand::VirtualRegister(
                                    lir_function.allocate_virtual_register(expected.try_size().unwrap() as u32),
                                );

                                let mut mov = LirInstruction::Mov(LirMov::new(expected, tmp.clone()));
                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    instruction,
                                    mov
                                );
                                mov.set_debug_loc(location.clone());
                                lir_function.append_instruction(mov);

                                tmp
                            },
                            expected @ LirOperand::VirtualRegister(_) => expected,
                            expected => panic!("Unexpected expected operand: {} ({})", expected, instruction),
                        };

                        let mut atomic_cmpxchg = LirInstruction::AtomicCompareExchange(LirAtomicCompareExchange::new(dst, src, expected, desired, success, ordering));

                        log::trace!(
                            "Lowered '{}' to '{}'",
                            instruction,
                            atomic_cmpxchg
                        );

                        atomic_cmpxchg.set_debug_loc(location.clone());
                        lir_function.append_instruction(atomic_cmpxchg);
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
                                updated_srcs.push((drag_label.clone(), curr_src_operand.clone()));
                                continue 'next_src_pair;
                            }
                        }
                    }
                    panic!("Unable to find predecessor for PHI function");
                }
                let updated_phi = LirPhi::new(updated_srcs.into_iter(), curr_phi.get_dst().clone());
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

        // Move debug information to function
        lir_function.update_debug_info(state.debug_info.take().unwrap());

        compiler_state.set_lowered_function(lir_function);

        Ok(target)
    }
}
