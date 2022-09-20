use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::record;
use crate::codes;
use crate::error;

#[derive(Debug)]
pub enum Module {
    Version { value: usize },
    Triple { value: String },
    DataLayout { value: String },
    SourceFilename { value: String },
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Module::Version { value } => write!(f, "Version: {}", value),
            Module::Triple { value } => write!(f, "Triple: {}", value),
            Module::DataLayout { value } => write!(f, "Datalayout: {}", value),
            Module::SourceFilename { value } => write!(f, "Source Filename: {}", value),
        }
    }
}

impl TryFrom<record::Record> for Module {
    type Error = error::JitError;

    fn try_from(value: record::Record) -> Result<Self, Self::Error> {
        match value {
            record::Record::AbbreviatedRecord(record) => Self::try_from(record),
            record::Record::UnabbreviatedRecord(record) => Self::try_from(record),
        }
    }
}

impl TryFrom<record::AbbreviatedRecord> for Module {
    type Error = error::JitError;

    fn try_from(value: record::AbbreviatedRecord) -> Result<Self, Self::Error> {
        let code = match value.values.get(0) {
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
            codes::module_code::ModuleCode::Function => todo!("TODO: Implement Function"),
            codes::module_code::ModuleCode::Gcname => todo!("TODO: Implement Gcname"),
            codes::module_code::ModuleCode::Comdat => todo!("TODO: Implement Comdat"),
            codes::module_code::ModuleCode::VSTOffset => todo!("TODO: Implement VSTOffset"),
            codes::module_code::ModuleCode::Alias => todo!("TODO: Implement Alias"),
            codes::module_code::ModuleCode::SourceFilename => {
                let array = match value.values.get(1) {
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

impl TryFrom<record::UnabbreviatedRecord> for Module {
    type Error = error::JitError;

    fn try_from(value: record::UnabbreviatedRecord) -> Result<Self, Self::Error> {
        /* Parse record code */
        let code = match codes::module_code::ModuleCode::try_from(value.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::module_code::ModuleCode::Version => {
                let version = match value.operands.get(0) {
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
                for character in value.operands.iter() {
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
                for character in value.operands.iter() {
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
            codes::module_code::ModuleCode::GlobalVar => todo!("TODO: Implement GlobalVar"),
            codes::module_code::ModuleCode::Function => todo!("TODO: Implement Function"),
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
