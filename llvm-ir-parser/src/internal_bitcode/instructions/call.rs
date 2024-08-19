//! (Internal) Call instruction.

use crate::internal_bitcode::blocks::constant;
use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::parser::codes::opcode;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Call instruction.
///
/// The `call` instruction represents a simple function call.
///
/// # Syntax
/// ```llvm
/// <result> = [tail | musttail | notail ] call [fast-math flags] [cconv] [ret attrs] [addrspace(<num>)]
///            <ty>|<fnty> <fnptrval>(<function args>) [fn attrs] [ operand bundles ]
/// ```
/// See [`call` Instruction](https://llvm.org/docs/LangRef.html#call-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Called function type
    pub ty: ty::TypeInternalRef,
    /// Invoked function
    pub func: operand::OperandInternalRef,
    /// Destination operand.
    pub dst_operand: Option<operand::OperandInternalRef>,
    /// Parameters.
    pub parameters: Vec<operand::OperandInternalRef>,
    /// Variadic Flag.
    pub variadic: bool,
    /// Call marker.
    pub call_markers: Vec<opcode::CallMarkersFlag>,
    // Fast-Math marker.
    // fm_marker: opcode::FastMathMap,
    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Call {
    /// Create new `call` instruction.
    pub fn new(
        ty: ty::TypeInternalRef,
        func: operand::OperandInternalRef,
        dst_operand: Option<operand::OperandInternalRef>,
        parameters: Vec<operand::OperandInternalRef>,
        variadic: bool,
        call_markers: Vec<opcode::CallMarkersFlag>,
    ) -> Self {
        Self {
            pc: 0,
            ty,
            func,
            dst_operand,
            parameters,
            variadic,
            call_markers,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Call {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Call {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Call {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Call {
    fn is_binary(&self) -> bool {
        false
    }

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl TerminatorInstruction for Call {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Call {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Call {
    fn has_result(&self) -> bool {
        self.dst_operand.is_some()
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.as_ref().unwrap().clone()
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(dst_operand) = &self.dst_operand {
            write!(f, "{} = call", dst_operand)?;
        } else {
            write!(f, "call")?;
        }

        if let Some(dst_operand) = &self.dst_operand {
            write!(f, " {}", dst_operand.as_ref().internal_typed())?;
        } else {
            write!(f, " void")?;
        }

        write!(f, " {}", self.func)?;

        write!(f, "(")?;

        let parameter_list: Vec<String> =
            self.parameters
                .iter()
                .map(|e| match &*e.as_ref() {
                    operand::Operand::Constant(entry) => alloc::fmt::format(core::format_args!(
                        "{} {}",
                        entry.as_ref().internal_typed(),
                        entry
                    )),
                    operand::Operand::Function(entry) => alloc::fmt::format(core::format_args!(
                        "{} {}",
                        entry.as_ref().internal_typed(),
                        entry
                    )),
                    operand::Operand::GlobalVariable(entry) => alloc::fmt::format(
                        core::format_args!("{} {}", entry.as_ref().internal_typed(), entry),
                    ),
                    operand::Operand::LocalVariable(entry) => alloc::fmt::format(
                        core::format_args!("{} {}", entry.as_ref().internal_typed(), entry),
                    ),
                    operand::Operand::__UNINITIALIZED => {
                        panic!("Unable to display __UNINITIALIZED operand of call instruction!");
                    }
                })
                .collect();
        write!(f, "{}", parameter_list.join(", "))?;

        write!(f, ")")?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Call> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `call` record within `FUNCTION` block
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    /// * [InvalidRecordOperandType](crate::error::ParserError::InvalidRecordOperandType)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Call>, error::ParserError> {
        /* TODO: Unknown record operand */
        let value = match record.operands.get(0) {
            Some(value) => *value,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process unknown record operand type of call: {}",
                    error
                );
                return Err(error);
            }
        };
        log::warn!(
            "Unknown first record operand of call instruction: {}",
            value
        );

        /* Parse call_markers */
        let call_markers = match record.operands.get(1) {
            Some(call_markers) => *call_markers,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process destination operand type of call: {}",
                    error
                );
                return Err(error);
            }
        };
        let call_markers = match opcode::CallMarkersFlag::try_from(call_markers) {
            Ok(call_markers) => call_markers,
            Err(error) => {
                log::error!("Unable to process call marker of call: {}", error);
                return Err(error);
            }
        };

        /* Parse function type */
        let func_type = match record.operands.get(2) {
            Some(func_type) => *func_type,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process function type of call: {}", error);
                return Err(error);
            }
        };
        let func_type = match self.get_type(func_type) {
            Some(func_type) => reference::InternalReference::new(ty::Type::Pointer {
                ty: func_type.clone(),
                addr_space: 0,
            }),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to process function type of call: {}", error);
                return Err(error);
            }
        };

        let func_type = match &*func_type.as_ref() {
            ty::Type::Pointer { ty, .. } => ty.clone(),
            _ => {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Unable to process function type of call: {}", error);
                return Err(error);
            }
        };

        let (variadic, ret_ty, param_tys): (bool, ty::TypeInternalRef, Vec<ty::TypeInternalRef>) =
            match &*func_type.as_ref() {
                ty::Type::Function {
                    variadic,
                    ret_ty,
                    param_tys,
                } => (
                    *variadic,
                    ret_ty.clone(),
                    param_tys.iter().cloned().collect(),
                ),
                _ => {
                    let error = error::ParserError::NonCompatibleType;
                    log::error!("Unable to process function type of call: {}", error);
                    return Err(error);
                }
            };

        /* Get surrounding function */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!("Unable to find invoking function of call: {}", error);
                return Err(error);
            }
        };

        /* Parse function operand */
        let func_operand = match record.operands.get(3) {
            Some(func_operand) => *func_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process function identifier of call: {}", error);
                return Err(error);
            }
        };
        let func_operand = match self.get_or_create_operand_rev(func_operand.try_into().unwrap()) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!("Unable to process function identifier of call: {}", error);
                return Err(error);
            }
        };

        /* XXX: Currently functions involving metadata are *not* supported. Skipping... */
        if param_tys.iter().any(|p| p.as_ref().eq(&ty::Type::Metadata)) {
            log::warn!("Skipping LLVM internal function!");

            /* Allocate destination variable (if necessary) */
            let dst_operand = match &*ret_ty.as_ref() {
                ty::Type::Void => None,
                ty::Type::Float
                | ty::Type::Double
                | ty::Type::Integer { .. }
                | ty::Type::Pointer { .. }
                | ty::Type::OpaquePointer { .. }
                | ty::Type::Array { .. }
                | ty::Type::Struct { .. } => {
                    let local_variable =
                        match function.as_mut().alloc_local_variable(ret_ty.clone()) {
                            Ok(local_variable) => local_variable,
                            Err(error) => {
                                log::error!(
                                    "Unable to allocate (destination) local variable of call: {}",
                                    error
                                );
                                return Err(error);
                            }
                        };

                    let dst_operand = operand::Operand::LocalVariable(local_variable.clone());
                    let dst_operand = self.add_operand(dst_operand);
                    Some(dst_operand)
                }
                _ => {
                    let error = error::ParserError::NonCompatibleType;
                    log::error!("Unable to process destination type of call: {}", error);
                    return Err(error);
                }
            };

            let call = instruction::Instruction::Call(Call {
                pc: self.allocate_pc(),
                ty: func_type,
                func: func_operand,
                dst_operand,
                parameters: vec![],
                variadic,
                call_markers,
                debug_info: None,
            });
            log::info!("{}", call);
            let call = instruction::InstructionInternalRef::new(call);
            function.as_mut().instructions.push(call.clone());
            self.instructions.push(call);

            return Ok(PhantomData::default());
        }

        /* Parse remaining parameters */
        let mut parameter_operands = Vec::new();
        for parameter_operand in &record.operands[4..] {
            let parameter_operand =
                match self.get_or_create_operand_rev((*parameter_operand).try_into().unwrap()) {
                    Some(constant) => constant,
                    None => {
                        let error = error::ParserError::UnknownOperand;
                        log::error!("Unable to process parameters of call: {}", error);
                        return Err(error);
                    }
                };

            parameter_operands.push(parameter_operand);
        }

        /* Sanity check of parameters */
        if !variadic && parameter_operands.len() != param_tys.len() {
            let error = error::ParserError::InvalidRecordOperandNumber;
            log::error!("Unable to parse all function parameter of call: {}", error);
            return Err(error);
        }

        /* XXX: LLVM might generate function calls with explicit type casts as part of its
         * parameter list, such as:
         * `call void @llvm.memcpy.p0i8.p0i8.i64(i8* align 16 ..., i8* align 16 bitcast ..., i64 ..., i1 ...)`
         * For more details, see tests_inputs/main_return_array_0/test.ll.
         *
         * For convenience, the bitcode parser will introduce an fresh local variable for this
         * expression.
         */
        for (parameter_operand, parameter_ty) in parameter_operands.iter_mut().zip(param_tys.iter())
        {
            if let operand::Operand::Constant(constant) = &*parameter_operand.clone().as_ref() {
                if let constant::Constant::CeCast { .. } = &*constant.clone().as_ref() {
                    let cast_instruction =
                        match self.convert_implicit_cast(constant.clone(), parameter_ty.clone()) {
                            Ok(cast_instruction) => cast_instruction,
                            Err(error) => {
                                log::error!(
                                "Unable to convert constant cast to explicit cast instruction: {}",
                                error
                            );
                                return Err(error);
                            }
                        };

                    match &*cast_instruction.as_ref() {
                        instruction::Instruction::CastOp(cast_instruction) => {
                            /* Update parameter */
                            *parameter_operand = cast_instruction.dst_operand.clone();
                        }
                        _ => panic!("Result of Bitcode::convert_implicit_cast must be CastOp"),
                    };
                }
            }
        }

        /* XXX: LLVM might generate function calls with explicit getelementptr operantions as part
         * of its parameter list.
         *
         * For convenience, the bitcode parser will introduce an fresh local variable for this
         * expression.
         */
        for parameter_operand in parameter_operands.iter_mut() {
            if let operand::Operand::Constant(constant) = &*parameter_operand.clone().as_ref() {
                if let constant::Constant::CeInboundsGep { .. } = &*constant.clone().as_ref() {
                    let gep_instruction = match self.convert_implicit_gep(constant.clone()) {
                        Ok(gep_instruction) => gep_instruction,
                        Err(error) => {
                            log::error!(
                                    "Unable to convert constant inbounds getelementptr to explicit getelementptr instruction: {}",
                                    error
                                );
                            return Err(error);
                        }
                    };

                    match &*gep_instruction.as_ref() {
                        instruction::Instruction::Gep(gep_instruction) => {
                            /* Update parameter */
                            *parameter_operand = gep_instruction.dst_operand.clone();
                        }
                        _ => {
                            panic!("Result of Bitcode::convert_implicit_gep must be getelementptr")
                        }
                    };
                }
            }
        }

        for (parameter_operand, parameter_ty) in parameter_operands.iter_mut().zip(param_tys.iter())
        {
            /* Perform sanity check */
            if parameter_operand.as_ref().internal_typed() != *parameter_ty {
                let error = error::ParserError::NonCompatibleType;
                log::error!(
                    "Declared and provided parameter type do not match: {} ({} and {})",
                    error,
                    parameter_operand.as_ref().internal_typed(),
                    parameter_ty
                );
                return Err(error);
            }
        }

        /* Allocate destination variable (if necessary) */
        let dst_operand = match &*ret_ty.as_ref() {
            ty::Type::Void => None,
            ty::Type::Float
            | ty::Type::Double
            | ty::Type::Integer { .. }
            | ty::Type::Pointer { .. }
            | ty::Type::OpaquePointer { .. }
            | ty::Type::Array { .. }
            | ty::Type::Struct { .. } => {
                let local_variable = match function.as_mut().alloc_local_variable(ret_ty.clone()) {
                    Ok(local_variable) => local_variable,
                    Err(error) => {
                        log::error!(
                            "Unable to allocate (destination) local variable of call: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let dst_operand = operand::Operand::LocalVariable(local_variable.clone());
                let dst_operand = self.add_operand(dst_operand);
                Some(dst_operand)
            }
            _ => {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Unable to process destination type of call: {}", error);
                return Err(error);
            }
        };

        let call = instruction::Instruction::Call(Call {
            pc: self.allocate_pc(),
            ty: func_type,
            func: func_operand,
            dst_operand,
            parameters: parameter_operands,
            variadic,
            call_markers,
            debug_info: None,
        });
        log::info!("{}", call);

        let call = instruction::InstructionInternalRef::new(call);
        self.instructions.push(call.clone());
        function.as_mut().add_instruction(call);

        return Ok(PhantomData::default());
    }
}
