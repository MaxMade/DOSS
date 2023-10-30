//! getelementptr instruction.

use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Gep instruction.
///
/// The `getelementptr` instruction is used to get the address of a subelement of an aggregate data structure.
/// It performs address calculation only and does not access memory.
/// The instruction can also be used to calculate a vector of such addresses.
///
/// # Syntax
/// ```llvm
/// <result> = getelementptr <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
/// <result> = getelementptr inbounds <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
/// <result> = getelementptr <ty>, <N x ptr> <ptrval>, [inrange] <vector index type> <idx>
/// ```
///
/// See [`getelementptr` Instruction](https://llvm.org/docs/LangRef.html#getelementptr-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Gep {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Inbounds flag.
    pub in_bounds: bool,
    /// Underlying type.
    pub base_ty: ty::TypeInternalRef,
    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Offsets.
    pub offsets: Vec<operand::OperandInternalRef>,
}

impl Gep {
    /// Create new `getelementptr` instruction.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::blocks::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::blocks::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::gep::Gep;
    /// use llvm_ir_parser::bitcode::operand::{Operand,OperandRef};
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    /// let ty_ptr = TypeRef::new(Type::OpaquePointer { addr_space: 0 });
    /// let ty_struct = TypeRef::new(Type::Struct {
    ///     name: Some("struct.test".to_string()),
    ///     packed: false,
    ///     tys: vec![ty_i32.clone(), ty_i32.clone()]
    /// });
    ///
    /// /* Define source operand
    ///
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_src = LocalVariableRef::new(LocalVariable::new(0, ty_ptr.clone()).unwrap());
    /// let operand_src = OperandRef::new(Operand::LocalVariable(local_var_src));
    ///
    /// /* Define destination operand */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(1, ty_ptr.clone()).unwrap());
    /// let operand_dst = OperandRef::new(Operand::LocalVariable(local_var_dst));
    ///
    /// /* Define offsets */
    /// let const_offset_0 = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 0
    /// });
    /// let operand_offset_0 =
    ///     OperandRef::new(Operand::Constant(const_offset_0.clone()));
    ///
    /// let const_offset_1 = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 1
    /// });
    /// let operand_offset_1 =
    ///     OperandRef::new(Operand::Constant(const_offset_1.clone()));
    ///
    /// let gep = Gep::new(
    ///     true,
    ///     ty_struct,
    ///     operand_src,
    ///     operand_dst, vec![operand_offset_0, operand_offset_1]
    /// );
    ///
    /// assert!(
    ///     format!("{}", gep) ==
    ///         "%1 = getelementptr inbounds %struct.test, ptr %0, i32 0, i32 1"
    /// );
    /// ```
    pub fn new(
        in_bounds: bool,
        base_ty: ty::TypeInternalRef,
        src_operand: operand::OperandInternalRef,
        dst_operand: operand::OperandInternalRef,
        offsets: Vec<operand::OperandInternalRef>,
    ) -> Self {
        Self {
            pc: 0,
            in_bounds,
            base_ty,
            src_operand,
            dst_operand,
            offsets,
        }
    }
}

impl ProgramCounter for Gep {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl AtomicInstruction for Gep {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Gep {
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

impl TerminatorInstruction for Gep {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Gep {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for Gep {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for Gep {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = getelementptr", self.dst_operand)?;
        if self.in_bounds {
            write!(f, " inbounds")?;
        }

        /* XXX: Most of the time, the type of a global variable is interpreted as a pointer,
         * however here the actual type must be used. */
        match &*self.src_operand.as_ref() {
            operand::Operand::GlobalVariable(_) => {
                if let ty::Type::Pointer { ty, addr_space: _ } = &*self.base_ty.as_ref() {
                    write!(f, " {}", ty)?;
                } else {
                    write!(f, " {}", self.base_ty)?;
                }
            }
            _ => {
                write!(f, " {}", self.base_ty)?;
            }
        }
        write!(
            f,
            ", {} {}",
            self.src_operand.as_ref().internal_typed(),
            self.src_operand
        )?;

        write!(
            f,
            ", {}",
            self.offsets
                .iter()
                .map(|e| alloc::fmt::format(core::format_args!(
                    "{} {}",
                    e.as_ref().internal_typed(),
                    e
                )))
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}

impl<'a> ProcessRecord<Gep> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated `gep` record within `FUNCTION` block
    ///
    /// * `record`: Abbreviated record.
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Gep>, error::ParserError> {
        /* Get surrounding function */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse in_bounds flag */
        let in_bounds = match record.values.get(1) {
            Some(in_bounds) => in_bounds,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process inbounds flag of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        let in_bounds = match in_bounds {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value != 0,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value != 0,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to process inbounds flag of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse source type */
        let src_ty = match record.values.get(2) {
            Some(src_ty) => src_ty,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process target type of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        let src_ty = match src_ty {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to process target type of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        let src_ty = match self.get_type(src_ty) {
            Some(src_ty) => src_ty.clone(),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!(
                    "Unable to process target type of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse operands */
        let operands = match record.values.get(3) {
            Some(operands) => operands,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process n x operands of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };

        let (src_operand, offsets) = match operands {
            record::AbbreviatedRecordOperand::ArrayOperand { values } => {
                /* First entry is source operand */
                let src_operand = match values.get(0) {
                    Some(src_operand) => src_operand,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process source operand of getelementptr instruction: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let src_operand = match src_operand {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to process source operand of getelementptr instruction: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let src_operand =
                    match self.get_or_create_operand_rev(src_operand.try_into().unwrap()) {
                        Some(constant) => constant,
                        None => {
                            let error = error::ParserError::UnknownOperand;
                            log::error!(
                                "Unable to process source operand of getelementptr instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                /* Remaining entries are the offsets */
                let mut offsets = Vec::new();
                for i in 1..values.len() {
                    let offset = match values.get(i) {
                        Some(offset) => offset,
                        None => {
                            let error = error::ParserError::InvalidRecordOperandNumber;
                            log::error!(
                                "Unable to process offset of getelementptr instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    let offset = match offset {
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                        record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to process offset of getelementptr instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    let offset = match self.get_or_create_operand_rev(offset.try_into().unwrap()) {
                        Some(constant) => constant,
                        None => {
                            let error = error::ParserError::UnknownOperand;
                            log::error!(
                                "Unable to process offset of getelementptr instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    offsets.push(offset);
                }

                (src_operand, offsets)
            }

            _ => todo!(
                "TODO: Implement processing of n x operands for {}!",
                operands
            ),
        };

        /* Calculate destination type */
        let mut dst_ty = match &*src_operand.as_ref().internal_typed().as_ref() {
            ty::Type::OpaquePointer { addr_space } => ty::TypeInternalRef::new(ty::Type::Pointer {
                ty: src_ty.clone(),
                addr_space: *addr_space,
            }),
            _ => src_operand.as_ref().internal_typed(),
        };
        for offset in &offsets {
            match &*dst_ty.clone().as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => {
                    dst_ty = ty.clone();
                }
                ty::Type::Array { len: _, ty } => {
                    dst_ty = ty.clone();
                }
                ty::Type::Struct {
                    name: _,
                    packed: _,
                    tys,
                } => {
                    /* XXX: Offset of struct members must be known at compile-time! */
                    let offset = match &*offset.as_ref() {
                        operand::Operand::Constant(constant) => constant.clone(),
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to process offset of getelementptr instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    let offset = match &*offset.as_ref() {
                        crate::internal_bitcode::blocks::constant::Constant::Null { ty: _ } => 0,
                        crate::internal_bitcode::blocks::constant::Constant::Integer {
                            ty: _,
                            value,
                        } => *value as usize,
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to process offset of getelementptr instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    if offset >= tys.len() {
                        let error = error::ParserError::NonCompatibleType;
                        log::error!(
                            "Unable process offset of {} within member of type {} for getelementptr instruction: {}",
                            offset,
                            dst_ty,
                            error
                        );
                        return Err(error);
                    }

                    dst_ty = tys[offset].clone();
                }
                _ => {
                    let error = error::ParserError::NonCompatibleType;
                    log::error!(
                        "Unable process offset of {} within member of type {} for getelementptr instruction: {}",
                        offset,
                        dst_ty,
                        error
                    );
                    return Err(error);
                }
            }
        }
        let dst_ty = ty::Type::OpaquePointer { addr_space: 0 };
        let dst_ty = ty::TypeInternalRef::new(dst_ty);

        /* Allocate destination operand */
        let dst_operand = match function.as_mut().alloc_local_variable(dst_ty) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of getelementptr instruction: {}",
                    error
                );
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        let gep = instruction::Instruction::Gep(Gep {
            pc: self.allocate_pc(),
            in_bounds,
            base_ty: src_ty,
            src_operand,
            dst_operand,
            offsets,
        });
        log::info!("{}", gep);

        let gep = instruction::InstructionInternalRef::new(gep);
        self.instructions.push(gep.clone());
        function.as_mut().add_instruction(gep);

        return Ok(PhantomData::default());
    }
}
