use std::convert::TryFrom;
use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::codes;
use crate::error;

#[derive(Debug)]
pub enum Module {}

impl ProcessRecord<Module> for bitcode::Bitcode {
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Module>, error::JitError> {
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
                let _: PhantomData<function::Function> = match self.process_abbrev_record(record) {
                    Ok(function) => function,
                    Err(error) => {
                        log::error!("Unable to read function: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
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
                log::info!("VSTOffset: {}", vstoffset);

                self.vstoffset = Some(vstoffset);
                return Ok(PhantomData::default());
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
                log::info!("Source Filename: {}", src_filename);

                self.source_filename = Some(src_filename);
                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Hash => todo!("TODO: Implement Hash"),
            codes::module_code::ModuleCode::IFunc => todo!("TODO: Implement IFunc"),
        }
    }

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Module>, error::JitError> {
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
                log::info!("Version: {}", version);

                self.version = Some(version);
                return Ok(PhantomData::default());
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
                log::info!("Triple: {}", triple);

                self.triple = Some(triple);
                return Ok(PhantomData::default());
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
                log::info!("Datalayout: {}", data_layout);

                self.data_layout = Some(data_layout);
                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Asm => todo!("TODO: Implement Asm"),
            codes::module_code::ModuleCode::SectionName => todo!("TODO: Implement SectionName"),
            codes::module_code::ModuleCode::Deplib => todo!("TODO: Implement Deplib"),
            codes::module_code::ModuleCode::GlobalVar => {
                let _: PhantomData<global_variable::GlobalVariable> =
                    match self.process_unabbrev_record(record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to read global variable: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Function => {
                let _: PhantomData<function::Function> = match self.process_unabbrev_record(record)
                {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to read function: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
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
