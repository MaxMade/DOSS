//! (Internal) Constant operand.

use crate::internal_bitcode::blocks::r#type::InternalTyped;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// Constant operand
///
/// The records of the `Constant` blocks enumerate the entries of the module constant table.
///
/// See [Constants](https://llvm.org/docs/LangRef.html#constants) and
/// [ConstantsCodes](https://llvm.org/doxygen/namespacellvm_1_1bitc.html#a2f7b2c9070dd196b7bad476149a7ece1).
#[derive(Debug, PartialEq, Clone)]
pub enum Constant {
    /// The `SETTYPE` record will determine the type for its following records (till the next
    /// `SETTYPE` is found).
    SetType {
        /// Underlying type.
        ty: ty::TypeInternalRef,
    },
    /// The `NULL` value.
    Null {
        /// Underlying type.
        ty: ty::TypeInternalRef,
    },
    /// The `UNDEFINED` value.
    Undef {
        /// Underlying type.
        ty: ty::TypeInternalRef,
    },
    /// The `UNDEFINED` value.
    Poison {
        /// Underlying type.
        ty: ty::TypeInternalRef,
    },
    /// A integer integer value.
    Integer {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying value.
        value: isize,
    },
    // WideInteger.
    /// A floating point value.
    Float {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying value.
        value: f64,
    },
    /// An `AGGREGATE` constant describes either an array or struct constant.
    Aggregate {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying values.
        values: Vec<operand::OperandInternalRef>,
    },
    /// A (C-style) string value.
    String {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying value.
        value: Vec<u8>,
    },
    /// Constant binary operation.
    CeBinop {
        /// Binary opcode.
        opcode: codes::opcode::BinaryOpcode,
        /// Underlying (left) value.
        left_src_operand: operand::OperandInternalRef,
        /// Underlying (right) value.
        right_src_operand: operand::OperandInternalRef,
    },
    /// The result of an `cast` operation.
    CeCast {
        /// Cast opcode.
        opcode: codes::opcode::CastOpcode,

        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying value.
        operand: operand::OperandInternalRef,
    },
    /// The result of an `getelementptr` operation.
    CeGep {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying type.
        base_ty: ty::TypeInternalRef,
        /// Underlying source operand.
        src_operand: operand::OperandInternalRef,
        /// List of offset operands.
        offsets: Vec<operand::OperandInternalRef>,
    },
    // CeSelect,
    // CeExtractElt,
    // CeInsertElt,
    // CeShuffleVec,
    // CeCmp,
    // CeShufVecEx,
    /// The result of an `getelementptr` operation.
    CeInboundsGep {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying type.
        base_ty: ty::TypeInternalRef,
        /// Underlying source operand.
        src_operand: operand::OperandInternalRef,
        /// List of offset operands.
        offsets: Vec<operand::OperandInternalRef>,
    },
    /// Blockaddress,
    Data {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Underlying values.
        values: Vec<operand::OperandInternalRef>,
    },
    // CeGepWithInrangeIndex,
    // CeUnop,
    // Poison,
    // DSOLocalEquivalent,
    // NoCfiValue,
    /// Inline assembler.
    Inlineasm {
        /// Underlying type.
        ty: ty::TypeInternalRef,
        /// Sideeffect marker.
        has_side_effects: bool,
        /// Require aligned stack.
        is_align_stack: bool,
        /// Assembler dialect.
        asm_dialect: &'static str,
        /// Inline assembler may unwind the stack.
        can_throw: bool,
        /// Actual inline assembler statement.
        asm_string: String,
        /// List of constraints.
        constraints_string: String,
    },
}

impl Constant {
    /// Determine size of constant.
    ///
    /// # Panics
    /// This function will panic if `Constant::__UNINITIALIZED` is passed.
    pub fn size(&self) -> usize {
        match self {
            Constant::SetType { ty: _ } => panic!("Unable to determine size of {}", self),
            Constant::Null { ty } => ty.as_ref().size(),
            Constant::Integer { ty, .. } => ty.as_ref().size(),
            Constant::Float { ty, .. } => ty.as_ref().size(),
            Constant::Aggregate { ty, values: _ } => ty.as_ref().size(),
            Constant::String { ty, value: _ } => ty.as_ref().size(),
            Constant::CeCast {
                opcode: _,
                ty,
                operand: _,
            } => ty.as_ref().size(),
            Constant::Data { ty, values: _ } => ty.as_ref().size(),
            Constant::CeGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().size(),
            Constant::CeInboundsGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().size(),
            Constant::Inlineasm {
                ty,
                has_side_effects: _,
                is_align_stack: _,
                asm_dialect: _,
                can_throw: _,
                asm_string: _,
                constraints_string: _,
            } => ty.as_ref().size(),
            Constant::Undef { ty } => ty.as_ref().size(),
            Constant::Poison { ty } => ty.as_ref().size(),
            Constant::CeBinop {
                left_src_operand, ..
            } => left_src_operand.as_ref().typed().as_ref().size(),
        }
    }

    /// Determine alignment of constant.
    ///
    /// # Panics
    /// In general, the `alignmen()` function will panic if the one of the following `Constant`s is given:
    /// * `Constant::SetType`
    /// * `Constant::CeCast`
    /// Besides, the underlying call to Type::alignment() may panic as well.
    /// For more details, see [Type::size](crate::internal_bitcode::blocks::type::Type::size)).
    pub fn alignment(&self) -> usize {
        match self {
            Constant::SetType { ty: _ } => panic!("Unable to determine alignment of {}", self),
            Constant::Null { ty } => ty.as_ref().alignment(),
            Constant::Integer { ty, .. } => ty.as_ref().alignment(),
            Constant::Float { ty, .. } => ty.as_ref().alignment(),
            Constant::Aggregate { ty, values: _ } => ty.as_ref().alignment(),
            Constant::String { ty, value: _ } => ty.as_ref().alignment(),
            Constant::CeCast {
                opcode: _,
                ty,
                operand: _,
            } => ty.as_ref().alignment(),
            Constant::Data { ty, values: _ } => ty.as_ref().alignment(),
            Constant::CeGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().alignment(),
            Constant::Inlineasm { ty, .. } => ty.as_ref().alignment(),
            Constant::CeInboundsGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().alignment(),
            Constant::Undef { ty } => ty.as_ref().alignment(),
            Constant::Poison { ty } => ty.as_ref().alignment(),
            Constant::CeBinop {
                left_src_operand, ..
            } => left_src_operand.as_ref().typed().as_ref().alignment(),
        }
    }
}

impl Eq for Constant {}

impl Display for Constant {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Constant::Integer { ty, value } => {
                let width = match &*ty.as_ref() {
                    ty::Type::Integer { width } => *width,
                    _ => panic!(),
                };

                if width == 1 {
                    if *value != 0 {
                        write!(f, "true")
                    } else {
                        write!(f, "false")
                    }
                } else {
                    write!(f, "{}", value)
                }
            }
            Constant::Float { value, .. } => write!(f, "{}", value),
            Constant::String { value, .. } => {
                write!(f, "c\"")?;
                for value in value.iter() {
                    if value.is_ascii() && *value != '\"' as u8 {
                        write!(f, "{}", *value as u8)?;
                    } else {
                        write!(f, "\\{:02x}", value)?;
                    }
                }

                write!(f, "\"")
            }
            Constant::Aggregate { ty, values } => match &*ty.as_ref() {
                ty::Type::Array { .. } => {
                    write!(f, "[")?;
                    let values_len = values.len();
                    for (i, value) in values.iter().enumerate() {
                        write!(f, "{} {}", value.typed(), value)?;
                        if i < values_len - 1 {
                            write!(f, ", ")?;
                        }
                    }
                    write!(f, "]")
                }
                ty::Type::Struct { .. } => {
                    write!(f, "{{")?;
                    let values_len = values.len();
                    for (i, value) in values.iter().enumerate() {
                        write!(f, "{} {}", value.typed(), value)?;
                        if i < values_len - 1 {
                            write!(f, ", ")?;
                        }
                    }
                    write!(f, "}}")
                }
                _ => panic!("Aggregate constant must be either a structure or an array!"),
            },
            Constant::Null { ty } => match *ty.as_ref() {
                ty::Type::Integer { .. } => {
                    write!(f, "0")
                }
                ty::Type::Array { .. } => write!(f, "zeroinitializer"),
                ty::Type::Struct { .. } => write!(f, "zeroinitializer"),
                _ => {
                    write!(f, "null")
                }
            },
            Constant::CeCast {
                opcode,
                ty,
                operand,
            } => write!(
                f,
                "{} ({} {} to {})",
                opcode,
                operand.as_ref().typed(),
                operand,
                ty
            ),
            Constant::SetType { ty } => write!(f, "SetType({})", ty),
            Constant::Data { ty: _, values } => {
                write!(f, "[")?;
                let values_len = values.len();
                for (i, value) in values.iter().enumerate() {
                    write!(f, "{} {}", value.typed(), value)?;
                    if i < values_len - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "]")
            }
            Constant::CeGep {
                ty: _,
                base_ty,
                src_operand,
                offsets,
            } => {
                write!(f, "getelementptr")?;
                write!(
                    f,
                    " ({}, {} {}, ",
                    base_ty,
                    src_operand.typed(),
                    src_operand
                )?;

                let offsets_len = offsets.len();
                for (i, offset) in offsets.iter().enumerate() {
                    write!(f, "{} {}", offset.typed(), offset)?;
                    if i < offsets_len - 1 {
                        write!(f, ", ")?;
                    }
                }

                write!(f, ")")
            }
            Constant::CeInboundsGep {
                ty: _,
                base_ty,
                src_operand,
                offsets,
            } => {
                write!(f, "getelementptr inbounds")?;
                write!(
                    f,
                    " ({}, {} {}, ",
                    base_ty,
                    src_operand.typed(),
                    src_operand
                )?;

                let offsets_len = offsets.len();
                for (i, offset) in offsets.iter().enumerate() {
                    write!(f, "{} {}", offset.typed(), offset)?;
                    if i < offsets_len - 1 {
                        write!(f, ", ")?;
                    }
                }

                write!(f, ")")
            }
            Constant::Inlineasm {
                ty: _,
                has_side_effects,
                is_align_stack: _,
                asm_dialect: _,
                can_throw: _,
                asm_string,
                constraints_string,
            } => {
                write!(f, "asm")?;
                if *has_side_effects {
                    write!(f, " sideeffect")?;
                }

                write!(
                    f,
                    " \"{}\", \"{}\"",
                    asm_string.trim(),
                    constraints_string.trim()
                )
            }
            Constant::Undef { ty: _ } => write!(f, "undef"),
            Constant::Poison { ty: _ } => write!(f, "poison"),
            Constant::CeBinop {
                opcode,
                left_src_operand,
                right_src_operand,
            } => {
                write!(
                    f,
                    "{} ({} {}, {}{})",
                    opcode,
                    left_src_operand.as_ref().typed(),
                    left_src_operand,
                    right_src_operand.as_ref().typed(),
                    right_src_operand
                )
            }
        }
    }
}

impl<'a> ProcessRecord<Constant> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated record within `Constants` block.
    ///
    /// The `Constants` blocks consists of records describing the entries of the constant table.
    /// Hereby, each entry (except from the `SETTYPE` record) will create a corresponding
    /// `Constant`.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Constant>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of constant entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to parse code of constant entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let code = match codes::constant_code::ConstantCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let constant = match code {
            codes::constant_code::ConstantCode::Settype => {
                /* Parse type */
                let ty_idx = match record.values.get(1) {
                    Some(ty_idx) => ty_idx,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse Settype of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty_idx = match ty_idx {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse Settype of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty = match self.get_type(&mut bitcode, ty_idx) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse code of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                log::debug!("Set type: {}", ty);

                self.current_settype = Some(ty.clone());
                Constant::SetType { ty }
            }
            codes::constant_code::ConstantCode::Null => todo!(),
            codes::constant_code::ConstantCode::Undef => todo!(),
            codes::constant_code::ConstantCode::Integer => {
                let value = match record.values.get(1) {
                    Some(value) => value,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let value = match value {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Get width */
                let width = match &*ty.as_ref() {
                    ty::Type::Integer { width } => *width,
                    _ => panic!(),
                };

                /* Handle boolean values appropiately */
                if width == 1 {
                    if value != 0 {
                        Constant::Integer { ty, value: 1 }
                    } else {
                        Constant::Integer { ty, value: 0 }
                    }
                } else {
                    /* value is postive value */
                    if value & 0b1 == 0 {
                        Constant::Integer {
                            ty,
                            value: (value >> 1) as isize,
                        }

                        /* value is negative value */
                    } else {
                        Constant::Integer {
                            ty,
                            value: -((value >> 1) as isize),
                        }
                    }
                }
            }
            codes::constant_code::ConstantCode::WideInteger => todo!(),
            codes::constant_code::ConstantCode::Float => todo!(),
            codes::constant_code::ConstantCode::Aggregate => {
                /* Get array */
                let array = match record.values.get(1) {
                    Some(array) => array,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read Aggregate of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let array = match array {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read Aggregate of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let mut constants = Vec::new();
                for element in array.iter() {
                    let idx = match element {
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            *value
                        }
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to read CString of constant entry: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    let constant = self.get_or_create_operand(idx);
                    constants.push(constant.clone());
                }

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse Aggregate of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Constant::Aggregate {
                    ty,
                    values: constants,
                }
            }
            codes::constant_code::ConstantCode::String
            | codes::constant_code::ConstantCode::CString => {
                /* Parse string */
                let array = match record.values.get(1) {
                    Some(array) => array,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read CString of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let array = match array {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read CString of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let mut string = Vec::new();
                for element in array.iter() {
                    match element {
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            string.push(*value as u8);
                        }
                        record::AbbreviatedRecordOperand::Char6Operand { value } => {
                            string.push(*value as u8);
                        }
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to read CString of constant entry: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };
                }

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Append null byte if necessary */
                let ty_len = match &*ty.as_ref() {
                    ty::Type::Array { len, .. } => *len,
                    _ => panic!(
                        "Did not expected {} as associated type of string constant",
                        ty
                    ),
                };
                while string.len() < ty_len {
                    string.push(0);
                }

                Constant::String { ty, value: string }
            }
            codes::constant_code::ConstantCode::CeBinop => todo!(),
            codes::constant_code::ConstantCode::CeCast => {
                /* Read opcode */
                let opcode = match record.values.get(1) {
                    Some(opcode) => opcode,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to process cast opcode of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let opcode = match opcode {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to process cast opcode of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let opcode = match codes::opcode::CastOpcode::try_from(opcode) {
                    Ok(opcode) => opcode,
                    Err(error) => {
                        log::error!("Unable to process cast opcode of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Read target type */
                let ty = match record.values.get(2) {
                    Some(ty) => ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read cast type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty = match ty {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to process cast type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* XXX: Ignore encoded type and use SetType instead. */
                let _ty = match self.get_type(&mut bitcode, ty) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to process cast type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to process cast type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Read operand */
                let operand = match record.values.get(3) {
                    Some(operand) => operand,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read cast operand of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let operand = match operand {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read cast operand of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let operand = self.get_or_create_operand(operand);

                Constant::CeCast {
                    opcode,
                    ty,
                    operand,
                }
            }
            codes::constant_code::ConstantCode::CeGep => todo!(),
            codes::constant_code::ConstantCode::CeSelect => todo!(),
            codes::constant_code::ConstantCode::CeExtractElt => todo!(),
            codes::constant_code::ConstantCode::CeInsertElt => todo!(),
            codes::constant_code::ConstantCode::CeShuffleVec => todo!(),
            codes::constant_code::ConstantCode::CeCmp => todo!(),
            codes::constant_code::ConstantCode::CeShufVecEx => todo!(),
            codes::constant_code::ConstantCode::CeInboundsGep => todo!(),
            codes::constant_code::ConstantCode::Blockaddress => todo!(),
            codes::constant_code::ConstantCode::Data => todo!(),
            codes::constant_code::ConstantCode::CeGepWithInrangeIndex => todo!(),
            codes::constant_code::ConstantCode::CeUnop => todo!(),
            codes::constant_code::ConstantCode::Poison => todo!(),
            codes::constant_code::ConstantCode::DSOLocalEquivalent => todo!(),
            codes::constant_code::ConstantCode::NoCfiValue => todo!(),
            codes::constant_code::ConstantCode::Inlineasm => todo!(),
        };
        log::debug!("{}", constant);
        let constant = ConstantInternalRef::new(constant);

        bitcode.constants.push(constant.clone());

        match *constant.clone().as_ref() {
            Constant::SetType { .. } => { /* Nothing to do here */ }
            _ => self.add_constant(constant),
        }

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Constant>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        let code = match codes::constant_code::ConstantCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let constant = match code {
            codes::constant_code::ConstantCode::Settype => todo!(),
            codes::constant_code::ConstantCode::Null => {
                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Constant::Null { ty }
            }
            codes::constant_code::ConstantCode::Undef => {
                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Constant::Undef { ty }
            }
            codes::constant_code::ConstantCode::Integer => todo!(),
            codes::constant_code::ConstantCode::WideInteger => todo!(),
            codes::constant_code::ConstantCode::Float => {
                /* Parse flaot */
                let value = match record.operands.get(0) {
                    Some(value) => *value,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse Float of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let value = f64::from_bits(value as u64);

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Constant::Float { ty, value }
            }
            codes::constant_code::ConstantCode::Aggregate => todo!(),
            codes::constant_code::ConstantCode::String => todo!(),
            codes::constant_code::ConstantCode::CString => {
                let mut string = Vec::new();
                for operand in record.operands.iter() {
                    string.push(*operand as u8);
                }

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Constant::String { ty, value: string }
            }
            codes::constant_code::ConstantCode::CeBinop => {
                /* Parse opcode */
                let opcode = match record.operands.get(0) {
                    Some(opcode) => *opcode,
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!(
                            "Unable to read opcode of constant binary operation: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let opcode = match codes::opcode::BinaryOpcode::try_from(opcode) {
                    Ok(opcode) => opcode,
                    Err(error) => {
                        log::error!(
                            "Unable to parse opcode of constant binary operation: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse left source operand */
                let left_src_operand = match record.operands.get(1) {
                    Some(left_src_operand) => *left_src_operand,
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!(
                            "Unable to read left source operand of constant binary operation: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let left_src_operand = self.get_or_create_operand(left_src_operand);

                /* Parse right source operand */
                let right_src_operand = match record.operands.get(1) {
                    Some(right_src_operand) => *right_src_operand,
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!(
                            "Unable to read right source operand of constant binary operation: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let right_src_operand = self.get_or_create_operand(right_src_operand);

                Constant::CeBinop {
                    opcode,
                    left_src_operand,
                    right_src_operand,
                }
            }
            codes::constant_code::ConstantCode::CeCast => todo!(),
            codes::constant_code::ConstantCode::CeSelect => todo!(),
            codes::constant_code::ConstantCode::CeExtractElt => todo!(),
            codes::constant_code::ConstantCode::CeInsertElt => todo!(),
            codes::constant_code::ConstantCode::CeShuffleVec => todo!(),
            codes::constant_code::ConstantCode::CeCmp => todo!(),
            codes::constant_code::ConstantCode::CeShufVecEx => todo!(),
            codes::constant_code::ConstantCode::CeGep
            | codes::constant_code::ConstantCode::CeInboundsGep => {
                /* Parse base type */
                let base_ty = match record.operands.get(0) {
                    Some(base_ty) => *base_ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process base type of getelementptr constant: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let base_ty = match self.get_type(&mut bitcode, base_ty) {
                    Some(base_ty) => base_ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!(
                            "Unable to process ase type of getelementptr constant: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse source type */
                let src_ty = match record.operands.get(1) {
                    Some(src_ty) => *src_ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process source type of getelementptr constant: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* TODO: Do we need the source type here? */
                let _src_ty = match self.get_type(&mut bitcode, src_ty) {
                    Some(src_ty) => src_ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!(
                            "Unable to process source type of getelementptr constant: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let src_operand = match record.operands.get(2) {
                    Some(src_operand) => *src_operand,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process source operand of getelementptr constant: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let src_operand = self.get_or_create_operand(src_operand);

                /* Parse offsets */
                let mut offsets = Vec::new();
                for (i, operand) in record.operands[3..].iter().enumerate() {
                    /* XXX: Even entries are associated types */
                    if i % 2 == 0 {
                        continue;
                    }

                    offsets.push(self.get_or_create_operand(*operand));
                }

                /* Calculate destination type */
                let dst_ty = match &self.current_settype {
                    Some(dst_ty) => dst_ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!(
                            "Unable to process destination type of getelementptr constant: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let dst_ty = match &*dst_ty.as_ref() {
                    ty::Type::OpaquePointer { addr_space: _ } => dst_ty.clone(),
                    _ => ty::TypeInternalRef::new(ty::Type::Pointer {
                        ty: dst_ty.clone(),
                        addr_space: 0,
                    }),
                };

                Constant::CeInboundsGep {
                    ty: dst_ty,
                    base_ty,
                    src_operand,
                    offsets,
                }
            }
            codes::constant_code::ConstantCode::Blockaddress => todo!(),
            codes::constant_code::ConstantCode::Data => {
                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse Data of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let mut values = Vec::new();
                let constant = match &*ty.as_ref() {
                    /* Parse as array */
                    ty::Type::Array {
                        len,
                        ty: element_ty,
                    } => {
                        match &*element_ty.as_ref() {
                            /* Parse as array of intergers */
                            ty::Type::Integer { width: _ } => {
                                for i in 0..*len {
                                    let value = match record.operands.get(i) {
                                        Some(value) => value,
                                        None => {
                                            let error =
                                                error::ParserError::InvalidRecordOperandNumber;
                                            log::error!("Unable to parse Data as Array of constant entry: {}", error);
                                            self.bitcode = Some(bitcode);
                                            return Err(error);
                                        }
                                    };

                                    let value = Constant::Integer {
                                        ty: element_ty.clone(),
                                        value: *value as isize,
                                    };
                                    let value = ConstantInternalRef::new(value);
                                    let value = operand::Operand::Constant(value);
                                    let value = operand::OperandInternalRef::new(value);
                                    values.push(value);
                                }

                                Constant::Data {
                                    ty: ty.clone(),
                                    values,
                                }
                            }
                            _ => todo!(
                                "TODO: Implement parsing of array members for constant entry!"
                            ),
                        }
                    }
                    _ => {
                        let error = error::ParserError::NonCompatibleType;
                        log::error!("Unable to parse Data as Array of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                constant
            }
            codes::constant_code::ConstantCode::CeGepWithInrangeIndex => todo!(),
            codes::constant_code::ConstantCode::CeUnop => todo!(),
            codes::constant_code::ConstantCode::Poison => {
                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse type of constant entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Constant::Poison { ty }
            }
            codes::constant_code::ConstantCode::DSOLocalEquivalent => todo!(),
            codes::constant_code::ConstantCode::NoCfiValue => todo!(),
            codes::constant_code::ConstantCode::Inlineasm => {
                /* Operand 0: Parse type */
                let ty = match record.operands.get(0) {
                    Some(ty) => *ty,
                    None => {
                        let error = error::ParserError::UnknownOperand;
                        log::error!("Unable to parse type of Inlineasm: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty = match self.get_type(&mut bitcode, ty) {
                    Some(ty) => ty,
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse type of Inlineasm: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse flags */
                let flags = match record.operands.get(1) {
                    Some(flags) => *flags,
                    None => {
                        let error = error::ParserError::UnknownOperand;
                        log::error!("Unable to parse flags of Inlineasm: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let has_side_effects = (flags & 0b0001) != 0;
                let is_align_stack = (flags & 0b0010) != 0;
                let asm_dialect = match (flags & 0b0100) == 0 {
                    true => "AT&T",
                    false => "Intel",
                };
                let can_throw = (flags & 0b1000) != 0;

                /* Operand 2: Size of assembler string */
                let asm_str_size = match record.operands.get(2) {
                    Some(asm_str_size) => *asm_str_size,
                    None => {
                        let error = error::ParserError::UnknownOperand;
                        log::error!(
                            "Unable to parse assembler string size of Inlineasm: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operands [3, 3 + asm_str_size]: Assembler String */
                let mut asm_str = String::new();
                for i in 3..3 + asm_str_size {
                    let character = match record.operands.get(i) {
                        Some(character) => *character,
                        None => {
                            let error = error::ParserError::UnknownOperand;
                            log::error!("Unable to parse character of assembler string within Inlineasm: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    let character = char::from_u32(character as u32).unwrap_or('�');

                    if character != '\0' {
                        asm_str.push(character);
                    }
                }

                /* Operand 3 + asm_str_size: Size of constraints string */
                let const_str_size = match record.operands.get(3 + asm_str_size) {
                    Some(const_str_size) => *const_str_size,
                    None => {
                        let error = error::ParserError::UnknownOperand;
                        log::error!(
                            "Unable to parse constraints string size of Inlineasm: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operands [4 + asm_str_size, 4 + asm_str_size + const_str_size]: Constraints String */
                let mut const_str = String::new();
                for i in 4 + asm_str_size..4 + asm_str_size + const_str_size {
                    let character = match record.operands.get(i) {
                        Some(character) => *character,
                        None => {
                            let error = error::ParserError::UnknownOperand;
                            log::error!("Unable to parse character of constraints string within Inlineasm: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    let character = char::from_u32(character as u32).unwrap_or('�');

                    if character != '\0' {
                        const_str.push(character);
                    }
                }

                Constant::Inlineasm {
                    ty,
                    has_side_effects,
                    is_align_stack,
                    asm_dialect,
                    can_throw,
                    asm_string: asm_str,
                    constraints_string: const_str,
                }
            }
        };

        log::debug!("{}", constant);
        let constant = ConstantInternalRef::new(constant);

        bitcode.constants.push(constant.clone());

        match *constant.clone().as_ref() {
            Constant::SetType { .. } => { /* Nothing to do here */ }
            _ => self.add_constant(constant),
        }

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }

    fn process_record(
        &mut self,
        record: record::Record,
    ) -> Result<PhantomData<Constant>, error::ParserError> {
        match record {
            record::Record::AbbreviatedRecord(record) => self.process_abbrev_record(record),
            record::Record::UnabbreviatedRecord(record) => self.process_unabbrev_record(record),
        }
    }
}

impl InternalTyped for Constant {
    fn typed(&self) -> ty::TypeInternalRef {
        match self {
            Constant::SetType { ty } => ty.clone(),
            Constant::Null { ty, .. } => ty.clone(),
            Constant::Integer { ty, .. } => ty.clone(),
            Constant::Float { ty, .. } => ty.clone(),
            Constant::Aggregate { ty, .. } => ty.clone(),
            Constant::String { ty, .. } => ty.clone(),
            Constant::CeCast { ty, .. } => ty.clone(),
            Constant::Data { ty, .. } => ty.clone(),
            Constant::CeGep { ty, .. } => ty.clone(),
            Constant::CeInboundsGep { ty, .. } => ty.clone(),
            Constant::Inlineasm { ty, .. } => ty.clone(),
            Constant::Undef { ty } => ty.clone(),
            Constant::Poison { ty } => ty.clone(),
            Constant::CeBinop {
                left_src_operand, ..
            } => left_src_operand.as_ref().typed(),
        }
    }
}

/// Shared (mutable) reference to constant.
pub type ConstantInternalRef = reference::InternalReference<Constant>;
