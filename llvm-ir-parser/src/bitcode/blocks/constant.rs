use crate::bitcode::blocks::r#type::Typed;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::bitcode::reference;
use crate::codes;
use crate::error;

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
    SetType { ty: ty::TypeRef },
    /// The `NULL` value.
    Null { ty: ty::TypeRef },
    // Undef,
    /// A integer integer value.
    Integer { ty: ty::TypeRef, value: isize },
    // WideInteger.
    /// A floating point value.
    Float { ty: ty::TypeRef, value: f64 },
    /// An `AGGREGATE` constant describes either an array or struct constant.
    Aggregate {
        ty: ty::TypeRef,
        values: Vec<ConstantRef>,
    },
    // String.
    /// A C-style string value.
    CString { ty: ty::TypeRef, value: String },
    // CeBinop.
    /// The result of an `*cast` operation.
    CeCast {
        opcode: codes::opcode::CastOpcode,
        ty: ty::TypeRef,
        operand: operand::Operand,
    },
    // CeGep,
    // CeSelect,
    // CeExtractElt,
    // CeInsertElt,
    // CeShuffleVec,
    // CeCmp,
    // CeShufVecEx,
    CeInboundsGep {
        in_bounds: bool,
        ty: ty::TypeRef,
        src_operand: operand::Operand,
        offsets: Vec<operand::Operand>,
    },
    // Blockaddress,
    Data {
        ty: ty::TypeRef,
        values: Vec<operand::Operand>,
    }, // CeGepWithInrangeIndex,
       // CeUnop,
       // Poison,
       // DSOLocalEquivalent,
       // NoCfiValue,
       // Inlineasm,
}

impl Constant {
    /// Determine size of constant.
    ///
    /// # Panics
    /// In general, the `size()` function will panic if the one of the following `Constant`s is given:
    /// * `Constant::SetType`
    /// * `Constant::CeCast`
    /// Besides, the underlying call to Type::size() may panic as well.
    /// For more details, see [Type::size](crate::bitcode::blocks::type::Type::size)).
    pub fn size(&self) -> usize {
        match self {
            Constant::SetType { ty: _ } => panic!("Unable to determine size of {}", self),
            Constant::Null { ty } => ty.as_ref().size(),
            Constant::Integer { ty, .. } => ty.as_ref().size(),
            Constant::Float { ty, .. } => ty.as_ref().size(),
            Constant::Aggregate { ty, values: _ } => ty.as_ref().size(),
            Constant::CString { ty, value: _ } => ty.as_ref().size(),
            Constant::CeCast {
                opcode: _,
                ty,
                operand: _,
            } => ty.as_ref().size(),
            Constant::Data { ty, values: _ } => ty.as_ref().size(),
            Constant::CeInboundsGep {
                in_bounds: _,
                ty,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().size(),
        }
    }

    /// Determine alignment of constant.
    ///
    /// # Panics
    /// In general, the `alignmen()` function will panic if the one of the following `Constant`s is given:
    /// * `Constant::SetType`
    /// * `Constant::CeCast`
    /// Besides, the underlying call to Type::alignment() may panic as well.
    /// For more details, see [Type::size](crate::bitcode::blocks::type::Type::size)).
    #[allow(dead_code)]
    pub fn alignment(&self) -> usize {
        match self {
            Constant::SetType { ty: _ } => panic!("Unable to determine alignment of {}", self),
            Constant::Null { ty } => ty.as_ref().alignment(),
            Constant::Integer { ty, .. } => ty.as_ref().alignment(),
            Constant::Float { ty, .. } => ty.as_ref().alignment(),
            Constant::Aggregate { ty, values: _ } => ty.as_ref().alignment(),
            Constant::CString { ty, value: _ } => ty.as_ref().alignment(),
            Constant::CeCast {
                opcode: _,
                ty,
                operand: _,
            } => ty.as_ref().alignment(),
            Constant::Data { ty, values: _ } => ty.as_ref().alignment(),
            Constant::CeInboundsGep {
                in_bounds: _,
                ty,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().alignment(),
        }
    }
}

impl Eq for Constant {}

impl Display for Constant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Constant::Integer { ty: _, value } => write!(f, "{}", value),
            Constant::Float { ty: _, value } => write!(f, "{}", value),
            Constant::CString { ty: _, value } => write!(f, "c\"{}\\00\"", value),
            Constant::Aggregate { ty: _, values } => {
                let list: Vec<String> = values
                    .iter()
                    .map(|e| format!("{} {}", e.typed(), e.to_string()))
                    .collect();
                write!(f, "{{{}}}", list.join(", "))
            }
            Constant::Null { ty } => match *ty.as_ref() {
                ty::Type::Integer { .. } => {
                    write!(f, "0")
                }
                _ => {
                    write!(f, "null")
                }
            },
            Constant::CeCast {
                opcode,
                ty,
                operand,
            } => write!(f, "{} {} ({})", opcode, operand, ty),
            Constant::SetType { ty } => write!(f, "SetType({})", ty),
            Constant::Data { ty: _, values } => {
                write!(
                    f,
                    "[{}]",
                    values
                        .iter()
                        .map(|e| format!("{} {}", e.typed(), e.to_string()))
                        .collect::<Vec<String>>()
                        .join(", ")
                )
            }
            Constant::CeInboundsGep {
                in_bounds,
                ty,
                src_operand,
                offsets,
            } => {
                write!(f, "getelementptr")?;
                if *in_bounds {
                    write!(f, " inbounds")?;
                }
                write!(f, " ({}, {} {},", ty, src_operand.typed(), src_operand)?;

                write!(
                    f,
                    "{})",
                    offsets
                        .iter()
                        .map(|e| e.to_string())
                        .collect::<Vec<String>>()
                        .join(", ")
                )
            }
        }
    }
}

impl ProcessRecord<Constant> for bitcode::Bitcode {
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
    ) -> Result<core::marker::PhantomData<Constant>, error::JitError> {
        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };
        let code = match codes::constant_code::ConstantCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };

        let constant = match code {
            codes::constant_code::ConstantCode::Settype => {
                /* Parse type */
                let ty_idx = match record.values.get(1) {
                    Some(ty_idx) => ty_idx,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse Settype of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let ty_idx = match ty_idx {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to parse Settype of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match self.get_type(ty_idx) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse code of constant entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("Set type: {}", ty);

                self.current_settype = Some(ty.clone());
                Constant::SetType { ty }
            }
            codes::constant_code::ConstantCode::Null => todo!(),
            codes::constant_code::ConstantCode::Undef => todo!(),
            codes::constant_code::ConstantCode::Integer => {
                let value = match record.values.get(1) {
                    Some(value) => value,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let value = match value {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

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
                        value: ((!(value >> 1)) + 1) as isize,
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
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read Aggregate of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let array = match array {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read Aggregate of constant entry: {}", error);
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
                            let error = error::JitError::InvalidRecordOperandType;
                            log::error!("Unable to read CString of constant entry: {}", error);
                            return Err(error);
                        }
                    };

                    let constant = match self.get_constant(idx) {
                        Some(constant) => constant,
                        None => {
                            let error = error::JitError::UnknownOperand;
                            log::error!("Unable to read Aggregate of constant entry: {}", error);
                            return Err(error);
                        }
                    };

                    constants.push(constant.clone());
                }

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Aggregate of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Constant::Aggregate {
                    ty,
                    values: constants,
                }
            }
            codes::constant_code::ConstantCode::String => todo!(),
            codes::constant_code::ConstantCode::CString => {
                /* Parse string */
                let array = match record.values.get(1) {
                    Some(array) => array,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read CString of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let array = match array {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read CString of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let mut string = String::new();
                for element in array.iter() {
                    match element {
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            string.push(char::from_u32(*value as u32).unwrap_or('�'));
                        }
                        record::AbbreviatedRecordOperand::Char6Operand { value } => {
                            string.push(*value);
                        }
                        _ => {
                            let error = error::JitError::InvalidRecordOperandType;
                            log::error!("Unable to read CString of constant entry: {}", error);
                            return Err(error);
                        }
                    };
                }

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Constant::CString { ty, value: string }
            }
            codes::constant_code::ConstantCode::CeBinop => todo!(),
            codes::constant_code::ConstantCode::CeCast => {
                /* Read opcode */
                let opcode = match record.values.get(1) {
                    Some(opcode) => opcode,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to process cast opcode of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let opcode = match opcode {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to process cast opcode of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let opcode = match codes::opcode::CastOpcode::try_from(opcode) {
                    Ok(opcode) => opcode,
                    Err(error) => {
                        log::error!("Unable to process cast opcode of constant entry: {}", error);
                        return Err(error);
                    }
                };

                /* Read target type */
                let ty = match record.values.get(2) {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read cast type of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match ty {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to process cast type of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match self.get_type(ty) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to process cast type of constant entry: {}", error);
                        return Err(error);
                    }
                };

                /* Read operand */
                let operand = match record.values.get(3) {
                    Some(operand) => operand,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read cast operand of constant entry: {}", error);
                        return Err(error);
                    }
                };

                let operand = match operand {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read cast operand of constant entry: {}", error);
                        return Err(error);
                    }
                };
                let operand = match self.operands.get(self.operands.len() - 1 - operand) {
                    Some(operand) => operand.clone(),
                    None => {
                        let error = error::JitError::UnknownOperand;
                        log::error!("Unable to read cast operand of constant entry: {}", error);
                        return Err(error);
                    }
                };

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
        log::info!("{}", constant);
        let constant = ConstantRef::new(constant);

        match *constant.clone().as_ref() {
            Constant::SetType { .. } => { /* Nothing to do here */ }
            _ => self
                .operands
                .push_front(operand::Operand::Constant(constant)),
        }

        return Ok(PhantomData::default());
    }

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Constant>, error::JitError> {
        let code = match codes::constant_code::ConstantCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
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
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Constant::Null { ty }
            }
            codes::constant_code::ConstantCode::Undef => todo!(),
            codes::constant_code::ConstantCode::Integer => todo!(),
            codes::constant_code::ConstantCode::WideInteger => todo!(),
            codes::constant_code::ConstantCode::Float => {
                /* Parse flaot */
                let value = match record.operands.get(0) {
                    Some(value) => *value,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse Float of constant entry: {}", error);
                        return Err(error);
                    }
                };
                let value = f64::from_bits(value as u64);

                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Constant::Float { ty, value }
            }
            codes::constant_code::ConstantCode::Aggregate => todo!(),
            codes::constant_code::ConstantCode::String => todo!(),
            codes::constant_code::ConstantCode::CString => todo!(),
            codes::constant_code::ConstantCode::CeBinop => todo!(),
            codes::constant_code::ConstantCode::CeCast => todo!(),
            codes::constant_code::ConstantCode::CeGep => todo!(),
            codes::constant_code::ConstantCode::CeSelect => todo!(),
            codes::constant_code::ConstantCode::CeExtractElt => todo!(),
            codes::constant_code::ConstantCode::CeInsertElt => todo!(),
            codes::constant_code::ConstantCode::CeShuffleVec => todo!(),
            codes::constant_code::ConstantCode::CeCmp => todo!(),
            codes::constant_code::ConstantCode::CeShufVecEx => todo!(),
            codes::constant_code::ConstantCode::CeInboundsGep => {
                /* Parse in_bounds flag */
                let in_bounds = match record.operands.get(0) {
                    Some(in_bounds) => *in_bounds != 0,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process inbounds flag of getelementptr constant: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                /* Parse source type */
                let src_ty = match record.operands.get(1) {
                    Some(src_ty) => *src_ty,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process target type of getelementptr constant: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let _src_ty = match self.get_type(src_ty) {
                    Some(src_ty) => src_ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!(
                            "Unable to process target type of getelementptr constant: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let src_operand = match record.operands.get(2) {
                    Some(src_operand) => *src_operand,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to process source operand of getelementptr constant: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let src_operand = match self.operands.get(self.operands.len() - 1 - src_operand) {
                    Some(src_operand) => src_operand.clone(),
                    None => {
                        let error = error::JitError::UnknownOperand;
                        log::error!(
                            "Unable to process source operand of getelementptr constant: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                /* Parse offsets */
                let mut offsets = Vec::new();
                for (i, operand) in record.operands[3..].iter().enumerate() {
                    /* XXX: Even entries are associated types */
                    if i % 2 == 0 {
                        continue;
                    }

                    let offset = match self.get_constant(*operand) {
                        Some(constant) => constant,
                        None => {
                            let error = error::JitError::UnknownOperand;
                            log::error!(
                                "Unable to process offset of getelementptr constant: {}",
                                error
                            );
                            return Err(error);
                        }
                    };
                    offsets.push(offset);
                }

                /* Calculate destination type */
                let mut dst_ty = src_operand.typed();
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
                            let offset = match &*offset.as_ref() {
                                crate::bitcode::blocks::constant::Constant::Null { ty: _ } => 0,
                                crate::bitcode::blocks::constant::Constant::Integer {
                                    ty: _,
                                    value,
                                } => *value as usize,
                                _ => {
                                    let error = error::JitError::InvalidRecordOperandType;
                                    log::error!(
                                        "Unable to process offset of getelementptr instruction: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            };

                            if offset >= tys.len() {
                                let error = error::JitError::NonCompatibleType;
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
                            let error = error::JitError::NonCompatibleType;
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
                let dst_ty = ty::Type::Pointer {
                    ty: dst_ty,
                    addr_space: 0,
                };
                let dst_ty = ty::TypeRef::new(dst_ty);

                Constant::CeInboundsGep {
                    in_bounds,
                    ty: dst_ty,
                    src_operand,
                    offsets: offsets
                        .iter()
                        .map(|e| operand::Operand::Constant(e.clone()))
                        .collect(),
                }
            }
            codes::constant_code::ConstantCode::Blockaddress => todo!(),
            codes::constant_code::ConstantCode::Data => {
                /* Get current type (from Settype entry) */
                let ty = match &self.current_settype {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Data of constant entry: {}", error);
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
                                            let error = error::JitError::InvalidRecordOperandNumber;
                                            log::error!("Unable to parse Data as Array of constant entry: {}", error);
                                            return Err(error);
                                        }
                                    };

                                    let value = Constant::Integer {
                                        ty: element_ty.clone(),
                                        value: *value as isize,
                                    };
                                    let value = ConstantRef::new(value);
                                    values.push(operand::Operand::Constant(value));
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
                        let error = error::JitError::NonCompatibleType;
                        log::error!("Unable to parse Data as Array of constant entry: {}", error);
                        return Err(error);
                    }
                };

                constant
            }
            codes::constant_code::ConstantCode::CeGepWithInrangeIndex => todo!(),
            codes::constant_code::ConstantCode::CeUnop => todo!(),
            codes::constant_code::ConstantCode::Poison => todo!(),
            codes::constant_code::ConstantCode::DSOLocalEquivalent => todo!(),
            codes::constant_code::ConstantCode::NoCfiValue => todo!(),
            codes::constant_code::ConstantCode::Inlineasm => todo!(),
        };
        log::info!("{}", constant);
        let constant = ConstantRef::new(constant);

        match *constant.clone().as_ref() {
            Constant::SetType { .. } => { /* Nothing to do here */ }
            _ => self
                .operands
                .push_front(operand::Operand::Constant(constant)),
        }

        return Ok(PhantomData::default());
    }

    fn process_record(
        &mut self,
        record: record::Record,
    ) -> Result<PhantomData<Constant>, error::JitError> {
        match record {
            record::Record::AbbreviatedRecord(record) => self.process_abbrev_record(record),
            record::Record::UnabbreviatedRecord(record) => self.process_unabbrev_record(record),
        }
    }
}

impl Typed for Constant {
    fn typed(&self) -> ty::TypeRef {
        match self {
            Constant::SetType { ty } => ty.clone(),
            Constant::Null { ty, .. } => ty.clone(),
            Constant::Integer { ty, .. } => ty.clone(),
            Constant::Float { ty, .. } => ty.clone(),
            Constant::Aggregate { ty, .. } => ty.clone(),
            Constant::CString { ty, .. } => ty.clone(),
            Constant::CeCast { ty, .. } => ty.clone(),
            Constant::Data { ty, .. } => ty.clone(),
            Constant::CeInboundsGep { ty, .. } => ty.clone(),
        }
    }
}

/// Shared (mutable) reference to constant.
pub type ConstantRef = reference::Reference<Constant>;

impl Typed for ConstantRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().typed()
    }
}
