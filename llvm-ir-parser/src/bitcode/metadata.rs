use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::bitreader;
use crate::bitcode::constant;
use crate::bitcode::r#type::Typed;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::bitcode::reference;
use crate::codes;
use crate::error;

/// Metadata value
#[derive(Debug, PartialEq, Clone)]
pub enum Metadata {
    /// Single entry of metadata strings list.
    ///
    /// See [`MetadataLoader.cpp#L2140`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2140).
    String { string: String },

    /// Metadata value.
    ///
    /// See [MetaDataCodes](https://llvm.org/doxygen/namespacellvm_1_1bitc.html#a1439ec3246fdaf3a3b4fb4f4e2683c5c).
    Value { value: constant::ConstantRef },

    /// Metadata describing a compile unit.
    ///
    /// See [`MetadataLoader.cpp#L2140`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1631).
    CompileUnit,
}

impl Eq for Metadata {}

impl Display for Metadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Metadata::String { string } => write!(f, "\"{}\"", string),
            Metadata::Value { value } => write!(f, "{}", value),
            Metadata::CompileUnit => write!(f, "CompileUnit (unsupported!)"),
        }
    }
}

impl ProcessRecord<Metadata> for bitcode::Bitcode {
    /// Process unabbreviated record within `Metadata` block.
    ///
    /// * `record`: Unabbreviated record
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Metadata>, error::JitError> {
        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of metadata entry: {}", error);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to parse code of metadata entry: {}", error);
                return Err(error);
            }
        };
        let code = match codes::metadata_code::MetadataCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of metadata entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::metadata_code::MetadataCode::Value => todo!(),
            codes::metadata_code::MetadataCode::Node => todo!(),
            codes::metadata_code::MetadataCode::Name => todo!(),
            codes::metadata_code::MetadataCode::DistinctNode => todo!(),
            codes::metadata_code::MetadataCode::Kind => todo!(),
            codes::metadata_code::MetadataCode::Location => todo!(),
            codes::metadata_code::MetadataCode::NamedNode => todo!(),
            codes::metadata_code::MetadataCode::Attachment => todo!(),
            codes::metadata_code::MetadataCode::GenericDebug => todo!(),
            codes::metadata_code::MetadataCode::Subrange => todo!(),
            codes::metadata_code::MetadataCode::Enumerator => todo!(),
            codes::metadata_code::MetadataCode::BasicType => todo!(),
            codes::metadata_code::MetadataCode::File => todo!(),
            codes::metadata_code::MetadataCode::DerivedType => todo!(),
            codes::metadata_code::MetadataCode::CompositeType => todo!(),
            codes::metadata_code::MetadataCode::SubroutineType => todo!(),
            codes::metadata_code::MetadataCode::CompileUnit => todo!(),
            codes::metadata_code::MetadataCode::Subprogram => todo!(),
            codes::metadata_code::MetadataCode::LexicalBlock => todo!(),
            codes::metadata_code::MetadataCode::LexicalBlockFile => todo!(),
            codes::metadata_code::MetadataCode::Namespace => todo!(),
            codes::metadata_code::MetadataCode::TemplateType => todo!(),
            codes::metadata_code::MetadataCode::TemplateValue => todo!(),
            codes::metadata_code::MetadataCode::GlobalVar => todo!(),
            codes::metadata_code::MetadataCode::LocalVar => todo!(),
            codes::metadata_code::MetadataCode::Expression => todo!(),
            codes::metadata_code::MetadataCode::ObjcProperty => todo!(),
            codes::metadata_code::MetadataCode::ImportedEntity => todo!(),
            codes::metadata_code::MetadataCode::Module => todo!(),
            codes::metadata_code::MetadataCode::Macro => todo!(),
            codes::metadata_code::MetadataCode::MacroFile => todo!(),
            codes::metadata_code::MetadataCode::Strings => {
                /* Read number of strings */
                let number = match record.values.get(1) {
                    Some(number) => number,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse number of metadata string entres: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let number = match number {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse number of metadata string entres: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                /* Read offset of strings */
                let offset = match record.values.get(2) {
                    Some(offset) => offset,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse offset of metadata string entres: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let offset = match offset {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse offset of metadata string entres: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                /* Read strings */
                let strings = match record.values.get(3) {
                    Some(offset) => offset,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse  metadata strings: {}", error);
                        return Err(error);
                    }
                };
                let strings = match strings {
                    record::AbbreviatedRecordOperand::BlobOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to parse  metadata strings: {}", error);
                        return Err(error);
                    }
                };

                /* Sanity check */
                if strings.len() < offset {
                    let error = error::JitError::InvalidRecordOperandType;
                    log::error!("Unable to parse blob of metadata strings: {}", error);
                    return Err(error);
                }

                /* Parse strings */
                let mut drag = offset;
                let mut bitreader = bitreader::BitReader::new(
                    strings[0..offset].iter().map(|e| *e as u8).collect(),
                );
                for _i in 0..number {
                    let length = match bitreader.get_variable_width_integer(6) {
                        Ok(length) => length,
                        Err(error) => {
                            log::error!(
                                "Unable to parse length of next metadata string: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    /* Sanity check */
                    if drag + length > strings.len() {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse next string from blob of metadata strings: {}",
                            error
                        );
                        return Err(error);
                    }

                    let string = String::from_utf8(
                        strings[drag..drag + length]
                            .iter()
                            .map(|e| *e as u8)
                            .collect(),
                    )
                    .unwrap();

                    let metadata = Metadata::String { string };
                    log::info!("{}", metadata);
                    self.metadata.push(MetadataRef::new(metadata));

                    drag += length;
                }
            }
            codes::metadata_code::MetadataCode::GlobalDeclAttachment => todo!(),
            codes::metadata_code::MetadataCode::GlobalVarExpr => todo!(),
            codes::metadata_code::MetadataCode::IndexOffset => todo!(),
            codes::metadata_code::MetadataCode::Index => todo!(),
            codes::metadata_code::MetadataCode::Label => todo!(),
            codes::metadata_code::MetadataCode::StringType => todo!(),
            codes::metadata_code::MetadataCode::CommonBlock => todo!(),
            codes::metadata_code::MetadataCode::GenericSubrange => todo!(),
            codes::metadata_code::MetadataCode::ArgList => todo!(),
        }

        return Ok(PhantomData::default());
    }

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Metadata>, error::JitError> {
        let code = match codes::metadata_code::MetadataCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of metadata entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::metadata_code::MetadataCode::Value => {
                /* Parse type of value */
                let type_idx = match record.operands.get(0) {
                    Some(type_idx) => *type_idx,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse type of metadata value entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match self.types.get(type_idx) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to parse type of metadata value entry: {}", error);
                        return Err(error);
                    }
                };

                /* Parse value */
                let value_idx = match record.operands.get(1) {
                    Some(value_idx) => *value_idx,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse value metadata entry: {}", error);
                        return Err(error);
                    }
                };

                let value = match self.get_constant(value_idx) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to parse value metadata entry: {}", error);
                        return Err(error);
                    }
                };

                if value.as_ref().typed() != ty {
                    let error = error::JitError::NonCompatibleType;
                    log::error!("Detected type error of metadata value entry: {}", error);
                    return Err(error);
                }

                let metadata = Metadata::Value { value };
                log::info!("{}", metadata);
                self.metadata.push(MetadataRef::new(metadata));
            }
            codes::metadata_code::MetadataCode::Node => todo!(),
            codes::metadata_code::MetadataCode::Name => todo!(),
            codes::metadata_code::MetadataCode::DistinctNode => todo!(),
            codes::metadata_code::MetadataCode::Kind => todo!(),
            codes::metadata_code::MetadataCode::Location => todo!(),
            codes::metadata_code::MetadataCode::NamedNode => todo!(),
            codes::metadata_code::MetadataCode::Attachment => todo!(),
            codes::metadata_code::MetadataCode::GenericDebug => todo!(),
            codes::metadata_code::MetadataCode::Subrange => todo!(),
            codes::metadata_code::MetadataCode::Enumerator => todo!(),
            codes::metadata_code::MetadataCode::BasicType => todo!(),
            codes::metadata_code::MetadataCode::File => todo!(),
            codes::metadata_code::MetadataCode::DerivedType => todo!(),
            codes::metadata_code::MetadataCode::CompositeType => todo!(),
            codes::metadata_code::MetadataCode::SubroutineType => todo!(),
            codes::metadata_code::MetadataCode::CompileUnit => {
                /* Skip operand 0: CompileUnit is *always* distinct. */

                /* Parse source language */
                let source_language = match record.operands.get(1) {
                    Some(source_language) => *source_language,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse source language of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let source_language = match codes::dwarf_code::Language::try_from(source_language) {
                    Ok(source_language) => source_language,
                    Err(error) => {
                        log::error!("Unable to parse source language of metadata compile unit as DWARF language: {}", error);
                        return Err(error);
                    }
                };
                log::debug!("Source language: {}", source_language);

                /* Parse file name */
                let file_name_idx = match record.operands.get(2) {
                    Some(file_name_idx) => *file_name_idx,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse file name of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                log::debug!("File name index: {}", file_name_idx);

                /* Parse producer */
                let producer_idx = match record.operands.get(3) {
                    Some(producer_idx) => *producer_idx,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse producer name of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let producer = match self.get_metadata(producer_idx) {
                    Ok(producer) => producer,
                    Err(error) => {
                        log::error!(
                            "Unable to parse producer name of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                log::debug!("Producer: {}", producer);

                /* Optimization flag */
                let optimized = match record.operands.get(4) {
                    Some(optimized) => *optimized != 0,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse optimization flag of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                log::debug!("Optimization flag: {}", optimized);

                /* Flags */
                let flags = match record.operands.get(5) {
                    Some(flags) => *flags,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse flags of metadata compile unit: {}", error);
                        return Err(error);
                    }
                };
                let flags = match flags {
                    0 => None,
                    x => match self.get_metadata(x) {
                        Ok(flags) => Some(flags),
                        Err(error) => {
                            log::error!(
                                "Unable to parse flags of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    },
                };
                log::debug!(
                    "Flags: {}",
                    flags.map_or("None".to_string(), |e| e.to_string())
                );

                /* Runtime version */
                let runtime_version = match record.operands.get(6) {
                    Some(runtime_version) => *runtime_version,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse runtime version of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                log::debug!("Runtime version: {}", runtime_version);

                /* Split Debug filename */
                let split_debug_filename = match record.operands.get(7) {
                    Some(split_debug_filename) => *split_debug_filename,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to split split debug filename of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let split_debug_filename = match split_debug_filename {
                    0 => None,
                    x => match self.get_metadata(x) {
                        Ok(split_debug_filename) => Some(split_debug_filename),
                        Err(error) => {
                            log::error!(
                                "Unable to parse split debug filename of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    },
                };
                log::debug!(
                    "Split debug filename: {}",
                    split_debug_filename.map_or("None".to_string(), |e| e.to_string())
                );

                /* Emission kind */
                let emission_kind = match record.operands.get(8) {
                    Some(emission_kind) => *emission_kind,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse emisson kind of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let emission_kind =
                    match codes::debug_emissone_kind::DebugEmissionKind::try_from(emission_kind) {
                        Ok(emission_kind) => emission_kind,
                        Err(error) => {
                            log::error!(
                                "Unable to parse emisson kind of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    };
                log::debug!("Emission kind: {}", emission_kind);

                /* Enum types */
                let enum_types = match record.operands.get(9) {
                    Some(enum_types) => *enum_types,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse enum types of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let enum_types = match enum_types {
                    0 => None,
                    x => match self.get_metadata(x) {
                        Ok(enum_types) => Some(enum_types),
                        Err(error) => {
                            log::error!(
                                "Unable to parse enum types of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    },
                };
                log::debug!(
                    "Enum types: {}",
                    enum_types.map_or("None".to_string(), |e| e.to_string())
                );

                /* Retained types */
                let retained_types = match record.operands.get(10) {
                    Some(retained_types) => *retained_types,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse retained types of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let retained_types = match retained_types {
                    0 => None,
                    x => match self.get_metadata(x) {
                        Ok(retained_types) => Some(retained_types),
                        Err(error) => {
                            log::error!(
                                "Unable to parse retained types of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    },
                };
                log::debug!(
                    "Retained types: {}",
                    retained_types.map_or("None".to_string(), |e| e.to_string())
                );

                log::error!(
                    "TODO: Process subprogram entry (11th operand) of metadata compile unit!"
                );

                /* Global variables */
                let global_variables = match record.operands.get(12) {
                    Some(global_variables) => *global_variables,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse global variables of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let global_variables = match global_variables {
                    0 => None,
                    x => match self.get_metadata(x) {
                        Ok(global_variables) => Some(global_variables),
                        Err(error) => {
                            log::error!(
                                "Unable to parse global variables of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    },
                };
                log::debug!(
                    "Global variables: {}",
                    global_variables.map_or("None".to_string(), |e| e.to_string())
                );

                /* Imported Entities */
                let imported_entities = match record.operands.get(13) {
                    Some(imported_entities) => *imported_entities,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse imported entities of metadata compile unit: {}",
                            error
                        );
                        return Err(error);
                    }
                };
                let imported_entities = match imported_entities {
                    0 => None,
                    x => match self.get_metadata(x) {
                        Ok(imported_entities) => Some(imported_entities),
                        Err(error) => {
                            log::error!(
                                "Unable to parse imported entities of metadata compile unit: {}",
                                error
                            );
                            return Err(error);
                        }
                    },
                };
                log::debug!(
                    "Imported entities: {}",
                    imported_entities.map_or("None".to_string(), |e| e.to_string())
                );

                /* Macros */
                let macros = match record.operands.get(14) {
                    Some(macros) => *macros,
                    None => 0,
                };
                log::debug!("Macros: {}", macros);

                log::error!("TODO: Process DWOId (15th operand) of metadata compile unit!");

                /* Split debug inlining */
                let split_debug_inlining = match record.operands.get(16) {
                    Some(split_debug_inlining) => *split_debug_inlining != 0,
                    None => true,
                };
                log::debug!("Split debug inlining: {}", split_debug_inlining);

                /* Debug info for profiling */
                let debug_info_for_profiling = match record.operands.get(17) {
                    Some(debug_info_for_profiling) => *debug_info_for_profiling != 0,
                    None => false,
                };
                log::debug!("Debug info for profiling: {}", debug_info_for_profiling);

                /* Sys root */
                let sys_root = match record.operands.get(18) {
                    Some(sys_root) => match *sys_root {
                        0 => None,
                        x => match self.get_metadata(x) {
                            Ok(sys_root) => Some(sys_root),
                            Err(error) => {
                                log::error!(
                                    "Unable to parse sys root of metadata compile unit: {}",
                                    error
                                );
                                return Err(error);
                            }
                        },
                    },
                    None => None,
                };
                log::debug!(
                    "Sys root: {}",
                    sys_root.map_or("None".to_string(), |e| e.to_string())
                );

                /* Ranges base address */
                let ranges_base_address = match record.operands.get(19) {
                    Some(ranges_base_address) => *ranges_base_address != 0,
                    None => false,
                };
                log::debug!("Ranges base address: {}", ranges_base_address);

                /* Name table kind */
                let name_table_kind = match record.operands.get(20) {
                    Some(name_table_kind) => match *name_table_kind {
                        0 => None,
                        x => match self.get_metadata(x) {
                            Ok(name_table_kind) => Some(name_table_kind),
                            Err(error) => {
                                log::error!(
                                    "Unable to parse name table kind of metadata compile unit: {}",
                                    error
                                );
                                return Err(error);
                            }
                        },
                    },
                    None => None,
                };
                log::debug!(
                    "Name table kind: {}",
                    name_table_kind.map_or("None".to_string(), |e| e.to_string())
                );

                /* SDK */
                let sdk = match record.operands.get(21) {
                    Some(sdk) => match *sdk {
                        0 => None,
                        x => match self.get_metadata(x) {
                            Ok(sdk) => Some(sdk),
                            Err(error) => {
                                log::error!(
                                    "Unable to parse sys root of metadata compile unit: {}",
                                    error
                                );
                                return Err(error);
                            }
                        },
                    },
                    None => None,
                };
                log::debug!("SDK: {}", sdk.map_or("None".to_string(), |e| e.to_string()));

                let metadata = Metadata::CompileUnit;
                log::info!("{}", metadata);
                self.metadata.push(MetadataRef::new(metadata));
            }
            codes::metadata_code::MetadataCode::Subprogram => todo!(),
            codes::metadata_code::MetadataCode::LexicalBlock => todo!(),
            codes::metadata_code::MetadataCode::LexicalBlockFile => todo!(),
            codes::metadata_code::MetadataCode::Namespace => todo!(),
            codes::metadata_code::MetadataCode::TemplateType => todo!(),
            codes::metadata_code::MetadataCode::TemplateValue => todo!(),
            codes::metadata_code::MetadataCode::GlobalVar => todo!(),
            codes::metadata_code::MetadataCode::LocalVar => todo!(),
            codes::metadata_code::MetadataCode::Expression => todo!(),
            codes::metadata_code::MetadataCode::ObjcProperty => todo!(),
            codes::metadata_code::MetadataCode::ImportedEntity => todo!(),
            codes::metadata_code::MetadataCode::Module => todo!(),
            codes::metadata_code::MetadataCode::Macro => todo!(),
            codes::metadata_code::MetadataCode::MacroFile => todo!(),
            codes::metadata_code::MetadataCode::Strings => todo!(),
            codes::metadata_code::MetadataCode::GlobalDeclAttachment => todo!(),
            codes::metadata_code::MetadataCode::GlobalVarExpr => todo!(),
            codes::metadata_code::MetadataCode::IndexOffset => todo!(),
            codes::metadata_code::MetadataCode::Index => todo!(),
            codes::metadata_code::MetadataCode::Label => todo!(),
            codes::metadata_code::MetadataCode::StringType => todo!(),
            codes::metadata_code::MetadataCode::CommonBlock => todo!(),
            codes::metadata_code::MetadataCode::GenericSubrange => todo!(),
            codes::metadata_code::MetadataCode::ArgList => todo!(),
        }

        return Ok(PhantomData::default());
    }
}

/// Mutable (shared) metadaa reference.
pub type MetadataRef = reference::Reference<Metadata>;

impl bitcode::Bitcode {
    /// Get metadata from index
    ///
    /// * `idx`: 1-based index to metadata table.
    pub(in crate::bitcode) fn get_metadata(
        &self,
        idx: usize,
    ) -> Result<MetadataRef, error::JitError> {
        if idx > 1 {
            if let Some(metadata) = self.metadata.get(idx - 1) {
                return Ok(metadata.clone());
            }
        }

        return Err(error::JitError::UnknownMetadata);
    }
}
