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
    pub symtab: Vec<String>,

    pub(in crate::bitcode) abbreviation_id_width_stack: Vec<usize>,
    pub(in crate::bitcode) block_id_stack: Vec<codes::block_id::BlockID>,
    pub(in crate::bitcode) abbreviation_definition_stack:
        Vec<Vec<abbreviation_definition::AbbreviationDefinition>>,
    pub(in crate::bitcode) global_abbreviation_definitions_map:
        HashMap<codes::block_id::BlockID, Vec<abbreviation_definition::AbbreviationDefinition>>,
    pub(in crate::bitcode) block_info_target: Option<codes::block_id::BlockID>,
    pub(in crate::bitcode) attribute_group_table: HashMap<usize, attribute::AttributeGroup>,
    pub(in crate::bitcode) attributes: Vec<Vec<attribute::AttributeGroup>>,
    pub(in crate::bitcode) current_settype: Option<ty::TypeRef>,
    pub(in crate::bitcode) current_function_idx: usize,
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
            symtab: vec![],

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
                        module.process_generic_record(record::Record::UnabbreviatedRecord(record))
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
                        module.process_generic_record(record::Record::AbbreviatedRecord(record))
                    {
                        log::error!("Unable to parse abbreviated record: {}", error);
                        return Err(error);
                    }
                }
            }
        }

        /* Update names of functions/global variables */
        if let Some(strings) = module.symtab.last() {
            for mut function in module.functions.iter().map(|e| e.as_mut()) {
                let identifier = match strings
                    .get(function.strtab_offset..function.strtab_offset + function.strtab_size)
                {
                    Some(identifier) => identifier,
                    None => {
                        let error = error::JitError::UnknownSymbol;
                        log::error!("Unable to set function name: {}", error);
                        return Err(error);
                    }
                };

                function.set_identifier(identifier.to_string());
            }

            for mut global_variable in module.global_variables.iter().map(|e| e.as_mut()) {
                let identifier = match strings.get(
                    global_variable.strtab_offset
                        ..global_variable.strtab_offset + global_variable.strtab_size,
                ) {
                    Some(identifier) => identifier,
                    None => {
                        let error = error::JitError::UnknownSymbol;
                        log::error!("Unable to set global_variable name: {}", error);
                        return Err(error);
                    }
                };

                global_variable.set_identifier(identifier.to_string());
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

        log::info!("Leave block with {}", block_id);

        /* Align to 32 bits */
        if let Err(error) = bitreader.align(32) {
            log::error!("Unable to align block end to multiple of 32bits: {}", error);
            return Err(error);
        }

        /* Update function index (if necessary) */
        if block_id == codes::block_id::BlockID::Function {
            self.current_function_idx += 1;
        }

        /* Update constant initializer value of global variables */
        if let codes::block_id::BlockID::Module = block_id {
            for mut global_variable in self.global_variables.iter().map(|e| e.as_mut()) {
                if global_variable.init_val_idx > self.operands.len() {
                    let error = error::JitError::UnknownOperand;
                    log::error!("Unable to read initializer operand of global variable width module description: {}", error);
                    return Err(error);
                }

                let operand = match global_variable.init_val_idx {
                    0 => None,
                    idx => Some(self.operands[self.operands.len() - idx].clone()),
                };

                global_variable.initializer = operand;
            }
        }

        Ok(())
    }

    fn process_generic_record(&mut self, record: record::Record) -> Result<(), error::JitError> {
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
            }

            codes::block_id::BlockID::Module => {
                let _: PhantomData<module::Module> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process module entry: {}", error);
                        return Err(error);
                    }
                };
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
                    attributes.push(attribute_group.clone());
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
                let _: PhantomData<attribute::AttributeGroup> = match self.process_record(record) {
                    Ok(attribute_group) => attribute_group,
                    Err(error) => {
                        log::error!("Unable to process attribute group entry: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::block_id::BlockID::Constants => {
                let _: PhantomData<constant::Constant> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process constants entry: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::block_id::BlockID::Function => {
                let _: PhantomData<instruction::Instruction> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process function entry: {}", error);
                        return Err(error);
                    }
                };
            }

            codes::block_id::BlockID::Identification => {
                let _: PhantomData<identification::Identification> =
                    match self.process_record(record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process identification entry: {}", error);
                            return Err(error);
                        }
                    };
            }

            codes::block_id::BlockID::ValueSymtab => {
                log::warn!("TODO: Skipping value symtab: {}", record);
            }
            codes::block_id::BlockID::Metadata => {
                log::warn!("TODO: Skipping metadata record: {}", record);
            }
            codes::block_id::BlockID::MetadataAttachmentID => {
                log::warn!("TODO: Skipping metadata attachment ID record: {}", record);
            }

            codes::block_id::BlockID::Type => {
                let _: PhantomData<ty::Type> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process type entry: {}", error);
                        return Err(error);
                    }
                };
            }

            codes::block_id::BlockID::Uselist => {
                log::warn!("TODO: Skipping use list record: {}", record);
            }
            codes::block_id::BlockID::ModuleStrtab => {
                todo!("TODO: process {} for module strtab", record)
            }
            codes::block_id::BlockID::GlobalValSummaryBlock => {
                todo!("TODO: process {} for global value summary block", record)
            }
            codes::block_id::BlockID::OperandBundleTags => {
                log::warn!("TODO: Skipping operand bundle tags record: {}", record)
            }
            codes::block_id::BlockID::MetadataKind => {
                log::warn!("TODO: Skipping metadata kind record: {}", record);
            }

            codes::block_id::BlockID::Strtab => {
                let _: PhantomData<strtab::Strtab> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process strtab entry: {}", error);
                        return Err(error);
                    }
                };
            }

            codes::block_id::BlockID::FullLTOGlobalValSummary => {
                log::warn!(
                    "TODO: Skipping Full LTO global variable summary: {}",
                    record
                );
            }
            codes::block_id::BlockID::Symtab => {
                let _: PhantomData<strtab::Strtab> = match self.process_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process strtab entry: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::block_id::BlockID::SyncScopeNames => {
                log::warn!("TODO: Skipping sync scope names: {}", record);
            }
            codes::block_id::BlockID::Unknown => {
                log::warn!("Skipping unknown record: {}", record);
            }
        }

        Ok(())
    }
}
