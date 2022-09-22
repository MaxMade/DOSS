use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::attribute;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::codes;
use crate::error;

#[derive(Debug)]
pub enum Module {
    Version {
        value: usize,
    },
    Triple {
        value: String,
    },
    DataLayout {
        value: String,
    },
    SourceFilename {
        value: String,
    },
    GlobalVariable {
        value: global_variable::GlobalVariableRef,
    },
    Function {
        value: function::FunctionRef,
    },
    VSTOffset {
        value: usize,
    },
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Module::Version { value } => write!(f, "Version: {}", value),
            Module::Triple { value } => write!(f, "Triple: {}", value),
            Module::DataLayout { value } => write!(f, "Datalayout: {}", value),
            Module::SourceFilename { value } => write!(f, "Source Filename: {}", value),
            Module::GlobalVariable { value } => {
                write!(f, "Global Variable: {} =", value)?;
                write!(f, " {}", value.as_ref().borrow().ty)?;
                write!(f, ", align {}", value.as_ref().borrow().alignment)
            }
            Module::Function { value } => {
                let value = value.as_ref().borrow();
                let ret_ty = match value.ty.as_ref() {
                    ty::Type::Function { ret_ty, .. } => ret_ty.clone(),

                    _ => panic!("Type of function must be an actual function!"),
                };

                write!(f, "Function:")?;
                write!(f, " {}", ret_ty)?;
                write!(f, " {}", value)?;
                write!(f, "(")?;
                for (i, parameter) in value.parameters.iter().map(|e| e.as_ref()).enumerate() {
                    write!(f, "{}", parameter.ty)?;
                    if parameter.attributes.len() != 0 {
                        let attributes: Vec<String> =
                            parameter.attributes.iter().map(|e| e.to_string()).collect();
                        write!(f, " {}", attributes.join(", "))?;
                    }
                    write!(f, " {}", parameter)?;
                    if i != value.parameters.len() - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, ")")?;

                for attr in value.attributes.iter() {
                    write!(f, " ")?;
                    write!(f, "{}", attr)?;
                }

                Ok(())
            }
            Module::VSTOffset { value } => {
                write!(f, "VSTOffset: {}", value)
            }
        }
    }
}

impl
    TryFrom<(
        record::Record,
        &Vec<ty::TypeRef>,
        &Vec<Vec<attribute::AttributeGroupRef>>,
    )> for Module
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::Record,
            &Vec<ty::TypeRef>,
            &Vec<Vec<attribute::AttributeGroupRef>>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;
        let attributes = value.2;
        match record {
            record::Record::AbbreviatedRecord(record) => {
                Self::try_from((record, types, attributes))
            }
            record::Record::UnabbreviatedRecord(record) => {
                Self::try_from((record, types, attributes))
            }
        }
    }
}

impl
    TryFrom<(
        record::AbbreviatedRecord,
        &Vec<ty::TypeRef>,
        &Vec<Vec<attribute::AttributeGroupRef>>,
    )> for Module
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::AbbreviatedRecord,
            &Vec<ty::TypeRef>,
            &Vec<Vec<attribute::AttributeGroupRef>>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;
        let attributes = value.2;

        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read code within module entry: {}", error);
                return Err(error);
            }
        };

        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to parse code within module entry: {}", error);
                return Err(error);
            }
        };

        /* Parse record code */
        let code = match codes::module_code::ModuleCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::module_code::ModuleCode::Version => todo!("TODO: Implement Version"),
            codes::module_code::ModuleCode::Triple => todo!("TODO: Implement Triple"),
            codes::module_code::ModuleCode::DataLayout => todo!("TODO: Implement DataLayout"),
            codes::module_code::ModuleCode::Asm => todo!("TODO: Implement Asm"),
            codes::module_code::ModuleCode::SectionName => todo!("TODO: Implement SectionName"),
            codes::module_code::ModuleCode::Deplib => todo!("TODO: Implement Deplib"),
            codes::module_code::ModuleCode::GlobalVar => todo!("TODO: Implement GlobalVar"),
            codes::module_code::ModuleCode::Function => {
                let function = match function::Function::try_from((record, types, attributes)) {
                    Ok(function) => function,
                    Err(error) => {
                        log::error!("Unable to read function: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Function {
                    value: function::FunctionRef::new(function),
                })
            }
            codes::module_code::ModuleCode::Gcname => todo!("TODO: Implement Gcname"),
            codes::module_code::ModuleCode::Comdat => todo!("TODO: Implement Comdat"),
            codes::module_code::ModuleCode::VSTOffset => {
                let vstoffset = match record.values.get(1) {
                    Some(vstoffset) => vstoffset,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read VSTOffset within module entry: {}", error);
                        return Err(error);
                    }
                };

                let vstoffset = match vstoffset {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to parse VSTOffset within module entry: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::VSTOffset { value: vstoffset })
            }
            codes::module_code::ModuleCode::Alias => todo!("TODO: Implement Alias"),
            codes::module_code::ModuleCode::SourceFilename => {
                let array = match record.values.get(1) {
                    Some(array) => array,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read source filename within module entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let array = match array {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse source filename within module entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let mut src_filename = String::new();
                for operand in array.iter() {
                    match operand {
                        record::AbbreviatedRecordOperand::Char6Operand { value } => {
                            src_filename.push(*value);
                        }
                        _ => {
                            let error = error::JitError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to proccess source filename in module entry: {}",
                                error
                            );
                            return Err(error);
                        }
                    }
                }

                Ok(Self::SourceFilename {
                    value: src_filename,
                })
            }
            codes::module_code::ModuleCode::Hash => todo!("TODO: Implement Hash"),
            codes::module_code::ModuleCode::IFunc => todo!("TODO: Implement IFunc"),
        }
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        &Vec<ty::TypeRef>,
        &Vec<Vec<attribute::AttributeGroupRef>>,
    )> for Module
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::UnabbreviatedRecord,
            &Vec<ty::TypeRef>,
            &Vec<Vec<attribute::AttributeGroupRef>>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;
        let attributes = value.2;

        /* Parse record code */
        let code = match codes::module_code::ModuleCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::module_code::ModuleCode::Version => {
                let version = match record.operands.get(0) {
                    Some(version) => *version,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read version in module entry: {}", error);
                        return Err(error);
                    }
                };

                return Ok(Self::Version { value: version });
            }

            codes::module_code::ModuleCode::Triple => {
                let mut triple = String::new();
                for character in record.operands.iter() {
                    if *character == 0 {
                        continue;
                    }

                    let character = char::from_u32(*character as u32).unwrap_or('�');
                    triple.push(character);
                }

                Ok(Self::Triple { value: triple })
            }
            codes::module_code::ModuleCode::DataLayout => {
                let mut data_layout = String::new();
                for character in record.operands.iter() {
                    if *character == 0 {
                        continue;
                    }

                    let character = char::from_u32(*character as u32).unwrap_or('�');
                    data_layout.push(character);
                }

                Ok(Self::DataLayout { value: data_layout })
            }
            codes::module_code::ModuleCode::Asm => todo!("TODO: Implement Asm"),
            codes::module_code::ModuleCode::SectionName => todo!("TODO: Implement SectionName"),
            codes::module_code::ModuleCode::Deplib => todo!("TODO: Implement Deplib"),
            codes::module_code::ModuleCode::GlobalVar => {
                let global_variable =
                    match global_variable::GlobalVariable::try_from((record, types)) {
                        Ok(variable) => variable,
                        Err(error) => {
                            log::error!("Unable to read global variable: {}", error);
                            return Err(error);
                        }
                    };

                Ok(Self::GlobalVariable {
                    value: global_variable::GlobalVariableRef::new(global_variable),
                })
            }
            codes::module_code::ModuleCode::Function => {
                let function = match function::Function::try_from((record, types, attributes)) {
                    Ok(function) => function,
                    Err(error) => {
                        log::error!("Unable to read function: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Function {
                    value: function::FunctionRef::new(function),
                })
            }
            codes::module_code::ModuleCode::Gcname => todo!("TODO: Implement Gcname"),
            codes::module_code::ModuleCode::Comdat => todo!("TODO: Implement Comdat"),
            codes::module_code::ModuleCode::VSTOffset => todo!("TODO: Implement VSTOffset"),
            codes::module_code::ModuleCode::Alias => todo!("TODO: Implement Alias"),
            codes::module_code::ModuleCode::SourceFilename => {
                todo!("TODO: Implement SourceFilename")
            }
            codes::module_code::ModuleCode::Hash => todo!("TODO: Implement Hash"),
            codes::module_code::ModuleCode::IFunc => todo!("TODO: Implement IFunc"),
        }
    }
}
