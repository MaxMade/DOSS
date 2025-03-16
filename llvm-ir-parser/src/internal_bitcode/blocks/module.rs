//! Module block.

use alloc::string::String;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::blocks::asm;
use crate::internal_bitcode::blocks::comdat;
use crate::internal_bitcode::blocks::function;
use crate::internal_bitcode::blocks::global_variable;
use crate::internal_bitcode::blocks::section_name;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// `Module` marker
///
/// Process abbreviated record within `MODULE` block.
///
/// The `MODULE_BLOCK` block is the top-level block for LLVM bitcode files, and each module in a bitcode file must contain exactly one.
/// A bitcode file with multi-module bitcode is valid.
/// In general its records contain information about the module itself, including:
/// * `VERSION`: This record contains a single value indicating the format version. Versions 0, 1 and 2 are supported at this time. The difference between version 0 and 1 is in the encoding of instruction operands in each `FUNCTION_BLOCK`. * `TRIPLE`: This record contains a variable number of values representing the bytes of the target `triple` specification string.
/// * `DATALAYOUT`: This record contains a variable number of values representing the bytes of the target `datalayout` specification string.
/// * `ASM`: This record contains a variable number of values representing the bytes of the module `asm` strings (seperated by '\n').
/// * `DEPLIB`: This record contains a variable number of values representing the bytes of a single `dependent library name` string.
/// * `GLOBALVAR`: This record marks the declaration or definition of a `global variable`.
/// * `FUNCTION`: This record marks the declaration or definition of a `function`.
/// * `ALIAS`: This record marks the definition of a `alias`.
/// * `GCNAME`: This record contains a variable number of values representing the bytes of a `single garbage collector name` string.
/// * `SOURCEFILENAME`: This record contains a variable number of values representing the bytes of a `source filename` string.
///
/// * `record`: Abbreviated record
///
/// See [MODULE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#module-block-contents).
#[derive(Debug)]
pub enum Module {}

impl<'a> ProcessRecord<Module> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated record within `MODULE` block.
    ///
    /// * `record`: Abbreviated record
    ///
    /// See [MODULE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#module-block-contents).
    fn process_abbrev_record(
        &mut self,
        bitcode: &mut Bitcode,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Module>, error::ParserError> {
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read code within module entry: {}", error);
                return Err(error);
            }
        };

        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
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
            codes::module_code::ModuleCode::GlobalVar => {
                let _: PhantomData<global_variable::GlobalVariable> =
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(function) => function,
                        Err(error) => {
                            log::error!("Unable to read global variable: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Function => {
                let _: PhantomData<function::Function> =
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(function) => function,
                        Err(error) => {
                            log::error!("Unable to read function: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::GCName => todo!("TODO: Implement Gcname"),
            codes::module_code::ModuleCode::Comdat => todo!("TODO: Implement Comdat"),
            codes::module_code::ModuleCode::VSTOffset => {
                let vstoffset = match record.values.get(1) {
                    Some(vstoffset) => vstoffset,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read VSTOffset within module entry: {}", error);
                        return Err(error);
                    }
                };

                let vstoffset = match vstoffset {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse VSTOffset within module entry: {}", error);
                        return Err(error);
                    }
                };
                log::debug!("VSTOffset: {}", vstoffset);

                bitcode.vstoffset = Some(vstoffset);
                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Alias => todo!("TODO: Implement Alias"),
            codes::module_code::ModuleCode::SourceFilename => {
                let array = match record.values.get(1) {
                    Some(array) => array,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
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
                        let error = error::ParserError::InvalidRecordOperandType;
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
                        record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            src_filename
                                .push(char::from_u32((*value).try_into().unwrap()).unwrap_or('�'));
                        }
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value } => {
                            src_filename
                                .push(char::from_u32((*value).try_into().unwrap()).unwrap_or('�'));
                        }
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to proccess source filename in module entry: {}",
                                error
                            );
                            return Err(error);
                        }
                    }
                }
                log::debug!("Source Filename: {}", src_filename);

                bitcode.source_filename = Some(src_filename);
                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Hash => todo!("TODO: Implement Hash"),
            codes::module_code::ModuleCode::IFunc => todo!("TODO: Implement IFunc"),
        }
    }

    /// Process unabbreviated record within `MODULE` block.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// See [MODULE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#module-block-contents).
    fn process_unabbrev_record(
        &mut self,
        bitcode: &mut Bitcode,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Module>, error::ParserError> {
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
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read version in module entry: {}", error);
                        return Err(error);
                    }
                };
                log::debug!("Version: {}", version);

                bitcode.version = Some(version);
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
                log::debug!("Triple: {}", triple);

                bitcode.triple = Some(triple);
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
                log::debug!("Datalayout: {}", data_layout);

                bitcode.data_layout = Some(data_layout);
                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Asm => {
                let _: PhantomData<asm::Asm> = match self.process_unabbrev_record(bitcode, record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to read global variable: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::SectionName => {
                let _: PhantomData<section_name::SectionName> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to read global variable: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Deplib => todo!("TODO: Implement Deplib"),
            codes::module_code::ModuleCode::GlobalVar => {
                let _: PhantomData<global_variable::GlobalVariable> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to read global variable: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::Function => {
                let _: PhantomData<function::Function> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to read function: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
            codes::module_code::ModuleCode::GCName => todo!("TODO: Implement Gcname"),
            codes::module_code::ModuleCode::Comdat => {
                let _: PhantomData<comdat::Comdat> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to read function: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
            }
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
