use std::collections::VecDeque;
use crate::bitcode::r#type::Typed;
use std::fmt::Display;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::codes;
use crate::error;

/// Constant Information
#[derive(Debug, PartialEq)]
pub enum Constant {
    Settype {
        ty: ty::TypeRef,
    },
    Null {
        ty: ty::TypeRef,
    },
    // Undef,
    Integer {
        ty: ty::TypeRef,
        value: isize,
    },
    // WideInteger,
    Float {
        ty: ty::TypeRef,
        value: f64,
    },
    Aggregate {
        ty: ty::TypeRef,
        values: Vec<ConstantRef>,
    },
    // String,
    CString {
        ty: ty::TypeRef,
        value: String,
    },
    // CeBinop,
    CeCast {
        opcode: codes::opcode::CastOpcode,
        ty: ty::TypeRef,
        operand: operand::Operand,
    }, // CeGep,
       // CeSelect,
       // CeExtractElt,
       // CeInsertElt,
       // CeShuffleVec,
       // CeCmp,
       // CeShufVecEx,
       // CeInboundsGep,
       // Blockaddress,
       // Data,
       // CeGepWithInrangeIndex,
       // CeUnop,
       // Poison,
       // DSOLocalEquivalent,
       // NoCfiValue,
       // Inlineasm,
}

impl Eq for Constant {}

impl Display for Constant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Constant::Settype { ty } => write!(f, "Settype({})", ty),
            Constant::Integer { ty, value } => write!(f, "{} {}", ty, value),
            Constant::CString { ty, value } => write!(f, "{} \"{}\"", ty, value),
            Constant::Float { ty, value } => write!(f, "{} {}", ty, value),
            Constant::Aggregate { ty, values } => {
                let list: Vec<String> = values.iter().map(|e| e.to_string()).collect();
                write!(f, "{} {{{}}}", ty, list.join("; "))
            }
            Constant::Null { ty } => write!(f, "{} null", ty),
            Constant::CeCast {
                opcode,
                ty,
                operand,
            } => write!(f, "{} {} {}", opcode, ty, operand),
        }
    }
}

impl
    TryFrom<(
        record::Record,
        Option<ty::TypeRef>,
        &Vec<ty::TypeRef>,
        &VecDeque<operand::Operand>,
    )> for Constant
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::Record,
            Option<ty::TypeRef>,
            &Vec<ty::TypeRef>,
            &VecDeque<operand::Operand>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let ty = value.1;
        let tys = value.2;
        let ops = value.3;
        match record {
            record::Record::AbbreviatedRecord(record) => Self::try_from((record, ty, tys, ops)),
            record::Record::UnabbreviatedRecord(record) => Self::try_from((record, ty, tys, ops)),
        }
    }
}

impl
    TryFrom<(
        record::AbbreviatedRecord,
        Option<ty::TypeRef>,
        &Vec<ty::TypeRef>,
        &VecDeque<operand::Operand>,
    )> for Constant
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::AbbreviatedRecord,
            Option<ty::TypeRef>,
            &Vec<ty::TypeRef>,
            &VecDeque<operand::Operand>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let ty = value.1;
        let tys = value.2;
        let ops = value.3;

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

        match code {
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

                let ty = match tys.get(ty_idx) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse code of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Settype { ty })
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
                let ty = match ty {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                /* value is postive value */
                if value & 0b1 == 0 {
                    return Ok(Self::Integer {
                        ty,
                        value: isize::try_from(value >> 1).unwrap(),
                    });

                /* value is negative value */
                } else {
                    return Ok(Self::Integer {
                        ty,
                        value: -isize::try_from((!value) >> 1).unwrap(),
                    });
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

                    let operand = match ops.get(idx) {
                        Some(operand) => operand,
                        None => {
                            let error = error::JitError::UnknownOperand;
                            log::error!("Unable to read Aggregate of constant entry: {}", error);
                            return Err(error);
                        }
                    };

                    match operand {
                        operand::Operand::Constant(constant) => {
                            constants.push(constant.clone());
                        }
                        _ => {}
                    }
                }

                /* Get current type (from Settype entry) */
                let ty = match ty {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Aggregate of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Aggregate {
                    ty,
                    values: constants,
                })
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
                let ty = match ty {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::CString { ty, value: string })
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

                let ty = match tys.get(ty) {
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

                let operand = match ops.get(operand) {
                    Some(operand) => operand.clone(),
                    None => {
                        let error = error::JitError::UnknownOperand;
                        log::error!("Unable to read cast operand of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::CeCast {
                    opcode,
                    ty,
                    operand,
                })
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
        }
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        Option<ty::TypeRef>,
        &Vec<ty::TypeRef>,
        &VecDeque<operand::Operand>,
    )> for Constant
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::UnabbreviatedRecord,
            Option<ty::TypeRef>,
            &Vec<ty::TypeRef>,
            &VecDeque<operand::Operand>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let ty = value.1;
        let _tys = value.2;
        let _ops = value.3;

        let code = match codes::constant_code::ConstantCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::constant_code::ConstantCode::Settype => todo!(),
            codes::constant_code::ConstantCode::Null => {
                /* Get current type (from Settype entry) */
                let ty = match ty {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Null { ty })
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
                let ty = match ty {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse Integer of constant entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Float { ty, value })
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
            codes::constant_code::ConstantCode::CeInboundsGep => todo!(),
            codes::constant_code::ConstantCode::Blockaddress => todo!(),
            codes::constant_code::ConstantCode::Data => todo!(),
            codes::constant_code::ConstantCode::CeGepWithInrangeIndex => todo!(),
            codes::constant_code::ConstantCode::CeUnop => todo!(),
            codes::constant_code::ConstantCode::Poison => todo!(),
            codes::constant_code::ConstantCode::DSOLocalEquivalent => todo!(),
            codes::constant_code::ConstantCode::NoCfiValue => todo!(),
            codes::constant_code::ConstantCode::Inlineasm => todo!(),
        }
    }
}

impl Typed for Constant {
    fn typed(&self) -> ty::TypeRef {
        match self {
            Constant::Settype { ty, .. } => ty.clone(),
            Constant::Null { ty, .. } => ty.clone(),
            Constant::Integer { ty, .. } => ty.clone(),
            Constant::Float { ty, .. } => ty.clone(),
            Constant::Aggregate { ty, .. } => ty.clone(),
            Constant::CString { ty, .. } => ty.clone(),
            Constant::CeCast { ty, .. } => ty.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantRef(Rc<Constant>);

impl AsRef<Constant> for ConstantRef {
    fn as_ref(&self) -> &Constant {
        self.0.as_ref()
    }
}

impl Deref for ConstantRef {
    type Target = Constant;

    fn deref(&self) -> &Constant {
        self.0.deref()
    }
}

impl Display for ConstantRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl ConstantRef {
    pub fn new(ty: Constant) -> Self {
        Self(Rc::new(ty))
    }
}

impl Typed for ConstantRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().typed()
    }
}
