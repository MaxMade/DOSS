use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::record;
use crate::codes;
use crate::error;

#[derive(Debug)]
pub enum Module {
    Version { value: usize },
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Module::Version { value } => write!(f, "Version: {}", value),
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
        todo!("TODO: Implement Identification::try_from({})", value)
    }
}

impl TryFrom<record::UnabbreviatedRecord> for Module {
    type Error = error::JitError;

    fn try_from(value: record::UnabbreviatedRecord) -> Result<Self, Self::Error> {
        /* Sanity check: unabbreviated record must have single operand */
        if value.operands.len() != 1 {
            let error = error::JitError::InvalidRecordOperandNumber;
            log::error!("Unable to parse {} as module entry: {}", value, error);
            return Err(error);
        }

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
                return Ok(Self::Version {
                    value: value.operands[0],
                });
            }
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
                todo!("TODO: Implement SourceFilename")
            }
            codes::module_code::ModuleCode::Hash => todo!("TODO: Implement Hash"),
            codes::module_code::ModuleCode::IFunc => todo!("TODO: Implement IFunc"),
        }
    }
}
