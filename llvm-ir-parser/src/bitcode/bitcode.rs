use std::convert::TryFrom;

use std::collections::HashMap;
use std::collections::VecDeque;
use std::marker::PhantomData;

use crate::bitcode::abbreviation_definition;
use crate::bitcode::attribute;
use crate::bitcode::bitreader;
use crate::bitcode::block_info;
use crate::bitcode::constant;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::identification;
use crate::bitcode::instruction;
use crate::bitcode::module;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::bitcode::strtab;
use crate::codes::abbreviation_id;
use crate::{codes, error};

const INITIAL_ABBREVIATION_ID_WIDTH: usize = 2;
const APPLICATION_ABBREVIATION_ID_OFFSET: usize = 4;

pub struct Bitcode {
    pub producer: String,
    pub epoch: Option<usize>,
    pub version: Option<usize>,
    pub triple: Option<String>,
    pub data_layout: Option<String>,
    pub source_filename: Option<String>,
    pub vstoffset: Option<usize>,
    pub types: Vec<ty::TypeRef>,
    pub global_variables: Vec<global_variable::GlobalVariableRef>,
    pub functions: Vec<function::FunctionRef>,
    pub constants: Vec<constant::ConstantRef>,
    pub operands: VecDeque<operand::Operand>,
    pub strtab: Vec<String>,

    pub abbreviation_id_width_stack: Vec<usize>,
    pub block_id_stack: Vec<codes::block_id::BlockID>,
    pub abbreviation_definition_stack: Vec<Vec<abbreviation_definition::AbbreviationDefinition>>,
    pub global_abbreviation_definitions_map: HashMap<codes::block_id::BlockID, Vec<abbreviation_definition::AbbreviationDefinition>>,
    pub block_info_target: Option<codes::block_id::BlockID>,
    pub attribute_group_table: HashMap<usize, attribute::AttributeGroupRef>,
    pub attributes: Vec<Vec<attribute::AttributeGroupRef>>,
    pub current_settype: Option<ty::TypeRef>,
    pub current_function_idx: usize,
}

impl Bitcode {
    pub fn new(bitreader: &mut bitreader::BitReader) -> Result<Self, error::JitError> {
        /* Verify magic string */
        if let Err(error) = Self::verify_magic_string(bitreader) {
            log::error!("Unable to verify magic string: {}", error);
            return Err(error);
        }

        /* Prepare module */
        let mut module = Bitcode {
            producer: String::new(),
            epoch: None,
            version: None,
            triple: None,
            data_layout: None,
            source_filename: None,
            vstoffset: None,
            types: vec![],
            global_variables: vec![],
            functions: vec![],
            constants: vec![],
            strtab: vec![],

            abbreviation_id_width_stack: vec![INITIAL_ABBREVIATION_ID_WIDTH],
            block_id_stack: vec![],
            abbreviation_definition_stack: vec![],
            global_abbreviation_definitions_map: HashMap::new(),
            block_info_target: None,
            attribute_group_table: HashMap::new(),
            attributes: vec![],
            current_settype: None,
            operands: VecDeque::new(),
            current_function_idx: 0,
        };

        /* Try parsing bitcode */
        while !bitreader.reached_eof() {
            /* Get (current) abbreviation ID width */
            let abbreviation_id_width = match module.abbreviation_id_width_stack.last() {
                Some(abbreviation_id_width) => abbreviation_id_width,
                None => {
                    let error = error::JitError::UnexpectedAbbreviationDefinition;
                    log::error!("Unable to define abbreviation: {}", error);
                    return Err(error);
                }
            };

            /* Get abbreviation ID */
            let abbreviation_id = match bitreader.get_fixed_width_integer(*abbreviation_id_width) {
                Ok(abbreviation_id) => abbreviation_id,
                Err(error) => {
                    log::error!("Unable to read abbreviation ID: {}", error);
                    return Err(error);
                }
            };
            let abbreviation_id = abbreviation_id::AbbreviationID::from(abbreviation_id);

            /* Process entry */
            match abbreviation_id {
                abbreviation_id::AbbreviationID::EndBlock => {
                    log::debug!("Found abbreviation ID {}", abbreviation_id);

                    if let Err(error) = module.process_end_block(bitreader) {
                        log::error!(
                            "Unable to process abbreviation ID {}: {}",
                            abbreviation_id,
                            error
                        );
                        return Err(error);
                    };
                }

                abbreviation_id::AbbreviationID::EnterSubblock => {
                    log::debug!("Found abbreviation ID {}", abbreviation_id);

                    if let Err(error) = module.process_enter_subblock(bitreader) {
                        log::error!(
                            "Unable to process abbreviation ID {}: {}",
                            abbreviation_id,
                            error
                        );
                        return Err(error);
                    };
                }

                abbreviation_id::AbbreviationID::DefineAbbreviation => {
                    log::debug!("Found abbreviation ID {}", abbreviation_id);

                    /* Try to read abbreviation definition */
                    if let Err(error) = module.process_define_abbreviation(bitreader) {
                        log::error!(
                            "Unable to process abbreviation ID {}: {}",
                            abbreviation_id,
                            error
                        );
                        return Err(error);
                    };
                }

                abbreviation_id::AbbreviationID::UnabbreviatedRecord => {
                    /* Parse unabbreviated record */
                    let record = match record::UnabbreviatedRecord::parse(bitreader) {
                        Ok(record) => record,
                        Err(error) => {
                            log::error!("Unable to read unabbreviated record: {}", error);
                            return Err(error);
                        }
                    };
                    log::debug!("Found {}", record);

                    /* Further process unabbreviated record */
                    if let Err(error) =
                        module.legacy_process_record(record::Record::UnabbreviatedRecord(record))
                    {
                        log::error!("Unable to parse abbreviated record: {}", error);
                        return Err(error);
                    }
                }

                abbreviation_id::AbbreviationID::AbbreviatedRecord(id) => {
                    log::debug!("Found abbreviation ID {}", abbreviation_id);

                    /* Get abbreviation definitions */
                    let abbreviation_definitions = match module.abbreviation_definition_stack.last()
                    {
                        Some(abbreviation_definitions) => abbreviation_definitions,
                        None => {
                            let error = error::JitError::UnkownAbbrevationDefinitionID;
                            log::error!("Unable to find abbreviation definition: {}", error);
                            return Err(error);
                        }
                    };

                    /* Search associated abbreviation definition */
                    let abbreviation_definition = match abbreviation_definitions
                        .get(id - APPLICATION_ABBREVIATION_ID_OFFSET)
                    {
                        Some(abbreviation_definition) => abbreviation_definition,
                        None => {
                            let error = error::JitError::UnkownAbbrevationDefinitionID;
                            log::error!("Unable to find abbreviation definition: {}", error);
                            return Err(error);
                        }
                    };

                    /* Parse abbreviated record */
                    let record =
                        match record::AbbreviatedRecord::parse(&abbreviation_definition, bitreader)
                        {
                            Ok(record) => record,
                            Err(error) => {
                                log::error!("Unable to read abbreviated record: {}", error);
                                return Err(error);
                            }
                        };
                    log::debug!("Found {}", record);

                    /* Further process abbreviated record */
                    if let Err(error) =
                        module.legacy_process_record(record::Record::AbbreviatedRecord(record))
                    {
                        log::error!("Unable to parse abbreviated record: {}", error);
                        return Err(error);
                    }
                }
            }
        }

        Ok(module)
    }

    fn verify_magic_string(bitreader: &mut bitreader::BitReader) -> Result<(), error::JitError> {
        /* Check magic string */
        let mut magic_string: [usize; 4] = [0usize; 4];
        for i in 0..magic_string.len() {
            magic_string[i] = match bitreader.get_fixed_width_integer(8) {
                Ok(byte) => byte,
                Err(error) => {
                    log::error!("Unable to read magic string: {}", error);
                    return Err(error);
                }
            }
        }

        if magic_string[0] as u32 != u32::from('B')
            || magic_string[1] as u32 != u32::from('C')
            || magic_string[2] != 0xC0
            || magic_string[3] != 0xDE
        {
            let error = error::JitError::InvalidBitcodeFileSignature;
            log::error!("{}", error);
            return Err(error);
        }

        Ok(())
    }

    fn process_enter_subblock(
        &mut self,
        bitreader: &mut bitreader::BitReader,
    ) -> Result<(), error::JitError> {
        /* Try to read block ID */
        let block_id = match bitreader.get_variable_width_integer(8) {
            Ok(value) => value,
            Err(error) => {
                log::error!("Unable to read block ID: {}", error);
                return Err(error);
            }
        };
        let block_id = codes::block_id::BlockID::from(block_id);

        /* Try to read new abbreviation ID width */
        let new_abbrev_id_width = match bitreader.get_variable_width_integer(4) {
            Ok(value) => value,
            Err(error) => {
                log::error!("Unable to read new abbreviation ID width: {}", error);
                return Err(error);
            }
        };

        /* Align to 32bits */
        if let Err(error) = bitreader.align(32) {
            log::error!("Unable to align to multiple of 32bits: {}", error);
            return Err(error);
        };

        /* Try to read block length */
        let block_len = match bitreader.get_fixed_width_integer(32) {
            Ok(value) => value,
            Err(error) => {
                log::error!("Unable to read block length: {}", error);
                return Err(error);
            }
        };

        log::info!(
            "Entered block with {} (New abbreviation ID width: {}, Block Length: {})",
            block_id,
            new_abbrev_id_width,
            block_len
        );

        /* Update internals */
        self.abbreviation_id_width_stack.push(new_abbrev_id_width);
        self.block_id_stack.push(block_id);
        self.abbreviation_definition_stack.push(vec![]);
        assert!(self.abbreviation_id_width_stack.len() == self.block_id_stack.len() + 1);
        assert!(
            self.abbreviation_id_width_stack.len() == self.abbreviation_definition_stack.len() + 1
        );

        /* Update abbreviation abbreviation definitions */
        if let Some(global_abbreviation_definitions) =
            self.global_abbreviation_definitions_map.get(&block_id)
        {
            for abbreviation_definition in global_abbreviation_definitions.iter().cloned() {
                self.abbreviation_definition_stack
                    .last_mut()
                    .unwrap()
                    .push(abbreviation_definition);
            }
        }

        return Ok(());
    }

    fn process_define_abbreviation(
        &mut self,
        bitreader: &mut bitreader::BitReader,
    ) -> Result<(), error::JitError> {
        /* Try to read abbreviation definiton */
        let abbreviation_definition =
            match abbreviation_definition::AbbreviationDefinition::parse(bitreader) {
                Ok(abbreviation_definition) => abbreviation_definition,
                Err(error) => {
                    log::error!("Unable to read abbreviation definition: {}", error);
                    return Err(error);
                }
            };
        log::info!("{}", abbreviation_definition);

        /* Check for local or global definiton */
        let block_id = match self.block_id_stack.last() {
            Some(block_id) => block_id,
            None => {
                let error = error::JitError::UnexpectedAbbreviationDefinition;
                log::error!("Unable to get current block context: {}", error);
                return Err(error);
            }
        };

        /* Update internals */
        match block_id {
            /* Global definiton */
            codes::block_id::BlockID::BlockInfo => {
                let target_block_id = match self.block_info_target {
                    Some(target_block_id) => target_block_id,
                    None => {
                        let error = error::JitError::UnexpectedAbbreviationDefinition;
                        log::error!("Unable to get target block context: {}", error);
                        return Err(error);
                    }
                };

                match self
                    .global_abbreviation_definitions_map
                    .get_mut(&target_block_id)
                {
                    Some(abbreviation_definition_stack) => {
                        abbreviation_definition_stack.push(abbreviation_definition);
                    }
                    None => {
                        self.global_abbreviation_definitions_map
                            .insert(target_block_id, vec![abbreviation_definition]);
                    }
                }
            }

            /* Local defintion */
            _ => {
                /* XXX: Calling unwrap() here is okay as an abbreviation_definition without
                 * surrounding block will already trigger an error situation in advance. */
                self.abbreviation_definition_stack
                    .last_mut()
                    .unwrap()
                    .push(abbreviation_definition);
            }
        }

        Ok(())
    }

    fn process_end_block(
        &mut self,
        bitreader: &mut bitreader::BitReader,
    ) -> Result<(), error::JitError> {
        /* Update internals */
        if self.abbreviation_id_width_stack.pop().is_none() {
            let error = error::JitError::UnexpectedEndBlock;
            log::error!("{}", error);
            return Err(error);
        };

        let block_id = match self.block_id_stack.pop() {
            Some(id) => id,
            None => {
                let error = error::JitError::UnexpectedEndBlock;
                log::error!("{}", error);
                return Err(error);
            }
        };

        if self.abbreviation_definition_stack.pop().is_none() {
            let error = error::JitError::UnexpectedEndBlock;
            log::error!("{}", error);
            return Err(error);
        };

        assert!(self.abbreviation_id_width_stack.len() == self.block_id_stack.len() + 1);
        assert!(
            self.abbreviation_id_width_stack.len() == self.abbreviation_definition_stack.len() + 1
        );

        log::info!("Leave block with {}", block_id,);

        /* Align to 32 bits */
        if let Err(error) = bitreader.align(32) {
            log::error!("Unable to align block end to multiple of 32bits: {}", error);
            return Err(error);
        }

        /* Update current function index */
        match block_id {
            codes::block_id::BlockID::Function => {
                self.current_function_idx += 1;
            }
            _ => { /* Nothing to do here */ }
        }

        Ok(())
    }

    fn legacy_process_record(&mut self, record: record::Record) -> Result<(), error::JitError> {
        /* Get current block id */
        let block_id = match self.block_id_stack.last() {
            Some(id) => id,
            None => {
                let error = match record {
                    record::Record::AbbreviatedRecord(_) => {
                        error::JitError::UnexpectedAbbreviatedRecord
                    }
                    record::Record::UnabbreviatedRecord(_) => {
                        error::JitError::UnexpectedUnabbreviatedRecord
                    }
                };
                log::error!("{}", error);
                return Err(error);
            }
        };

        /* Process block-specific unabbreviated record */
        match block_id {
            codes::block_id::BlockID::BlockInfo => {
                let _: PhantomData<block_info::BlockInfo> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process blockinfo entry: {}", error);
                        return Err(error);
                    }
                };

                // let blockinfo = match block_info::BlockInfo::try_from(record) {
                //     Ok(blockinfo) => blockinfo,
                //     Err(error) => {
                //         log::error!("Unable to process blockinfo entry: {}", error);
                //         return Err(error);
                //     }
                // };
                // log::info!("{}", blockinfo);

                // match blockinfo {
                //     block_info::BlockInfo::SetBID { id } => {
                //         self.block_info_target = Some(id);
                //     }
                //     block_info::BlockInfo::BlockName { .. } => {
                //         todo!("TODO: Process {} as BlockName", blockinfo)
                //     }
                //     block_info::BlockInfo::SetRecordName { .. } => {
                //         todo!("TODO: Process {} as SetRecordName", blockinfo)
                //     }
                // }
            }

            codes::block_id::BlockID::Module => {
                let module = match module::Module::try_from((record, &self.types, &self.attributes))
                {
                    Ok(module) => module,
                    Err(error) => {
                        log::error!("Unable to process module entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", module);

                match module {
                    module::Module::Version { value } => {
                        self.version = Some(value);
                    }
                    module::Module::Triple { value } => {
                        self.triple = Some(value);
                    }
                    module::Module::DataLayout { value } => {
                        self.data_layout = Some(value);
                    }
                    module::Module::SourceFilename { value } => {
                        self.data_layout = Some(value);
                    }
                    module::Module::GlobalVariable { value } => {
                        value.as_ref().borrow_mut().set_identifier(format!(
                            "global_variable?{}",
                            self.global_variables.len()
                        ));
                        self.global_variables.push(value.clone());
                        self.operands
                            .push_front(operand::Operand::GlobalVariable(value));
                    }
                    module::Module::Function { value } => {
                        value
                            .as_ref()
                            .borrow_mut()
                            .set_identifier(format!("function?{}", self.global_variables.len()));
                        self.functions.push(value.clone());
                        self.operands.push_front(operand::Operand::Function(value));
                    }
                    module::Module::VSTOffset { value } => {
                        self.vstoffset = Some(value);
                    }
                }
            }

            codes::block_id::BlockID::ParamAttr => {
                let record = match record {
                    record::Record::AbbreviatedRecord(record) => {
                        todo!(
                            "TODO: Implement ParamAttr for AbbreviatedRecord: {}",
                            record
                        );
                    }
                    record::Record::UnabbreviatedRecord(record) => record,
                };

                self.attributes.push(Vec::new());
                for attribute_group_idx in record.operands.iter() {
                    let attribute_group = match self.attribute_group_table.get(attribute_group_idx)
                    {
                        Some(attribute_group) => attribute_group.clone(),
                        None => {
                            let error = error::JitError::InvalidAttributeGroupIndex;
                            log::error!("{}", error);
                            return Err(error);
                        }
                    };
                    let attributes = self.attributes.last_mut().unwrap();
                    attributes.push(attribute_group);
                }

                if log::log_enabled!(log::Level::Info) {
                    let list: Vec<String> = self
                        .attributes
                        .last()
                        .unwrap()
                        .iter()
                        .map(|e| e.to_string())
                        .collect();
                    log::info!("{}", list.join(", "));
                }
            }
            codes::block_id::BlockID::ParamAttrGroup => {
                let attribute_group = match attribute::AttributeGroup::try_from(record) {
                    Ok(attribute_group) => attribute_group,
                    Err(error) => {
                        log::error!("Unable to process attribute group entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", attribute_group);

                self.attribute_group_table.insert(
                    attribute_group.group_id,
                    attribute::AttributeGroupRef::new(attribute_group),
                );
            }
            codes::block_id::BlockID::Constants => {
                let constant = match constant::Constant::try_from((
                    record,
                    self.current_settype.clone(),
                    &self.types,
                    &self.operands,
                )) {
                    Ok(constant) => constant,
                    Err(error) => {
                        log::error!("Unable to process constant entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", constant);

                match constant {
                    constant::Constant::Settype { ty } => self.current_settype = Some(ty),
                    _ => {
                        let constant = constant::ConstantRef::new(constant);
                        self.constants.push(constant.clone());
                        self.operands
                            .push_front(operand::Operand::Constant(constant));
                    }
                }
            }
            codes::block_id::BlockID::Function => {
                let function = match self.functions.get(self.current_function_idx) {
                    Some(function) => function.clone(),
                    None => {
                        let error = error::JitError::UnknownFunction;
                        log::error!("Unable to process function entry: {}", error);
                        return Err(error);
                    }
                };

                let instruction = match instruction::Instruction::try_from((
                    record,
                    function.clone(),
                    &self.operands,
                    &self.types,
                )) {
                    Ok(instruction) => instruction,
                    Err(error) => {
                        log::error!("Unable to process function entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", instruction);

                function
                    .as_ref()
                    .borrow_mut()
                    .instructions
                    .push(instruction::InstructionRef::new(instruction));
            }

            codes::block_id::BlockID::Identification => {
                let identification = match identification::Identification::try_from(record) {
                    Ok(identification) => identification,
                    Err(error) => {
                        log::error!("Unable to process identification entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", identification);

                match identification {
                    identification::Identification::Producer { value } => {
                        self.producer = value;
                    }
                    identification::Identification::Epoch { value } => {
                        self.epoch = Some(value);
                    }
                }
            }

            codes::block_id::BlockID::ValueSymtab => {
                todo!("TODO: process {} for ValueSymtab", record)
            }
            codes::block_id::BlockID::Metadata => {
                log::warn!("TODO: Skipping Metadata-Record: {}", record);
            }
            codes::block_id::BlockID::MetadataAttachmentID => {
                log::warn!("TODO: Skipping MetadataAttachmentID-Record: {}", record);
            }

            codes::block_id::BlockID::Type => {
                let ty = match ty::Type::try_from((record, &self.types)) {
                    Ok(ty) => ty,
                    Err(error) => {
                        log::error!("Unable to process type entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", ty);

                /* XXX: May remove StructName afterwards */
                if let Some(ty) = self.types.last() {
                    match ty.as_ref() {
                        ty::Type::StructName { .. } => {
                            self.types.pop();
                        }
                        _ => { /* Nothing to do here */ }
                    }
                }

                match ty {
                    ty::Type::Numentry { .. } => { /* Nothing to do here */ }
                    ty::Type::Opaque { .. } => todo!("TODO: Implement Type::Opaque"),
                    ty::Type::Half => todo!("TODO: Implement Type::Half"),
                    ty::Type::Vector { .. } => todo!("TODO: Implement Type::Vector"),
                    ty::Type::X86FP80 => todo!("TODO: Implement Type::X86FP80"),
                    ty::Type::FP128 => todo!("TODO: Implement Type::FP128"),
                    ty::Type::PPCFP128 => todo!("TODO: Implement Type::PPCFP128"),
                    ty::Type::X86MMX => todo!("TODO: Implement Type::X86MMX"),
                    ty::Type::Token => todo!("TODO: Implement Type::Token"),
                    ty::Type::Bfloat => todo!("TODO: Implement Type::Bfloat"),
                    ty::Type::X86AMX => todo!("TODO: Implement Type::X86AMX"),
                    ty::Type::OpaquePointer { .. } => {
                        todo!("TODO: Implement Type::OpaquePointer")
                    }

                    _ => {
                        self.types.push(ty::TypeRef::new(ty));
                    }
                }
            }

            codes::block_id::BlockID::Uselist => todo!("TODO: process {} for Uselist", record),
            codes::block_id::BlockID::ModuleStrtab => {
                todo!("TODO: process {} for ModuleStrtab", record)
            }
            codes::block_id::BlockID::OperandBundleTags => {
                todo!("TODO: process {} for OperandBundleTags", record)
            }
            codes::block_id::BlockID::MetadataKind => {
                log::warn!("TODO: Skipping MetadataKind-Record: {}", record);
            }

            codes::block_id::BlockID::Strtab => {
                let strtab = match strtab::Strtab::try_from(record) {
                    Ok(strtab) => strtab,
                    Err(error) => {
                        log::error!("Unable to process Strtab entry: {}", error);
                        return Err(error);
                    }
                };
                log::info!("{}", strtab);
                self.strtab.push(strtab.value);
            }

            codes::block_id::BlockID::FullLTOGlobalValSummary => {
                todo!("TODO: process {} for FullLTOGlobalValSummary", record)
            }
            codes::block_id::BlockID::Symtab => todo!("TODO: process {} for Symtab", record),
            codes::block_id::BlockID::SyncScopeNames => {
                todo!("TODO: process {} for SyncScopeNames", record)
            }
            codes::block_id::BlockID::Unknown => {
                log::warn!("Skipping Unknown-Record: {}", record);
            }
        }

        Ok(())
    }
}
