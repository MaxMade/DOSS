//! LLVM 15 Bitcode Parser.

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::mem;

use crate::bitcode;
use crate::error;
use crate::internal_bitcode;
use crate::internal_bitcode::abbreviation_definition;
use crate::internal_bitcode::blocks::asm;
use crate::internal_bitcode::blocks::attribute;
use crate::internal_bitcode::blocks::block_info;
use crate::internal_bitcode::blocks::comdat;
use crate::internal_bitcode::blocks::constant;
use crate::internal_bitcode::blocks::function;
use crate::internal_bitcode::blocks::global_variable;
use crate::internal_bitcode::blocks::identification;
use crate::internal_bitcode::blocks::metadata;
use crate::internal_bitcode::blocks::module;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::blocks::section_name;
use crate::internal_bitcode::blocks::strtab;
use crate::internal_bitcode::instructions::cast_op;
use crate::internal_bitcode::instructions::gep;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bit_reader;
use crate::parser::codes;
use crate::parser::codes::abbreviation_id;

use crate::internal_bitcode::health_check::CheckHealth;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::program_counter::ProgramCounter;

use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::resolve::resolver;

/// Initial abbreviation definition width.
///
/// See [Blocks](https://www.llvm.org/docs/BitCodeFormat.html#blocks).
const INITIAL_ABBREVIATION_ID_WIDTH: usize = 2;

/// Start value of application-specific abbreviation IDs.
///
/// See [Abbreviation IDs](https://www.llvm.org/docs/BitCodeFormat.html#abbreviation-ids).
const APPLICATION_ABBREVIATION_ID_OFFSET: usize = 4;

/// LLVM 15 Bitcode Parser.
pub struct BitcodeReader<'a> {
    /// Underlying bit reader.
    bitreader: bit_reader::BitReader<'a>,

    /// Producer of bitcode file.
    ///
    /// See [IdentificationCode](crate::parser::codes::identification_code::IdentificationCode).
    pub producer: String,
    /// Epoch.
    ///
    /// See [IdentificationCode](crate::parser::codes::identification_code::IdentificationCode).
    pub epoch: Option<usize>,
    /// Format version.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode) and [MODULE_CODE_VERSION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-version-record).
    pub version: Option<usize>,
    /// Target triple specification string.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode) and [MODULE_CODE_TRIPLE Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-triple-record).
    pub triple: Option<String>,
    /// Target datalayout specification string.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode) and [MODULE_CODE_TRIPLE Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-triple-record).
    pub data_layout: Option<String>,
    /// Source filename.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode).
    pub source_filename: Option<String>,
    // TODO: Add documentation for Bitcode::vstoffset.
    #[allow(missing_docs)]
    pub vstoffset: Option<usize>,
    /// List of module assmbler statements.
    pub assembler: Vec<asm::Asm>,
    /// Type table.
    ///
    /// See [TypeCode](crate::parser::codes::type_code::TypeCode) and [TYPE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#type-block-contents).
    pub types: Vec<ty::TypeInternalRef>,
    /// List of global variables.
    ///
    /// See [GlobalVariable](crate::internal_bitcode::blocks::global_variable::GlobalVariable) and
    /// [MODULE_CODE_GLOBALVAR Record](https://www.llvm.org/docs/BitCodeFormat.html#id43).
    pub global_variables: Vec<global_variable::GlobalVariableInternalRef>,
    /// List of functions.
    ///
    /// See [Function](crate::internal_bitcode::blocks::function::Function) and
    /// [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
    pub functions: Vec<function::FunctionInternalRef>,
    /// List of functions including plain declarations.
    ///
    /// See [Function](crate::internal_bitcode::blocks::function::Function) and
    pub declared_functions: Vec<function::FunctionInternalRef>,
    /// Instruction sequence.
    pub instructions: Vec<instruction::InstructionInternalRef>,
    /// Instruction sequence.
    pub constants: Vec<constant::ConstantInternalRef>,
    /// String Table.
    ///
    /// See [Strtab](crate::internal_bitcode::blocks::strtab::Strtab) and [STRTAB_BLOCK
    /// Contents](https://www.llvm.org/docs/BitCodeFormat.html#strtab-block-contents).
    pub strtab: Vec<String>,
    /// Symbol Table.
    ///
    /// See [Symtab](crate::internal_bitcode::blocks::symtab::Symtab).
    pub symtab: Vec<String>,
    /// Metadata Tablw.
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub metadata: Vec<metadata::MetadataInternalRef>,
    /// Named Metadata Table.
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub named_metadata: BTreeMap<String, metadata::MetadataInternalRef>,
    /// Comdat Entries
    ///
    /// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
    pub comdats: Vec<comdat::ComdatInternalRef>,
    /// Section names.
    ///
    /// See [SectionName](crate::internal_bitcode::blocks::section_name::SectionName).
    pub section_names: Vec<section_name::SectionNameInternalRef>,

    /// Operands Stack.
    ///
    /// See [Operand](crate::internal_bitcode::operand::Operand).
    pub(crate) operands: Vec<operand::OperandInternalRef>,
    /// **Internal** flag to ignore metadata.
    pub(crate) ignore_metadata: bool,

    /// **Internal** instruction count.
    pub(crate) instruction_count: usize,
    /// **Internal** stack of abbreviation ID widths.
    ///
    /// Each block specifies the current abbreviation ID width for its own body.
    /// Due to the hierarchical structure of the blocks, the `Bitcode` parser must keep track of
    /// the current abbreviation ID width while entering (and leaving) new block scopes.
    ///
    /// See [DEFINE_ABBREV Encoding](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
    pub(crate) abbreviation_id_width_stack: Vec<usize>,
    /// **Internal** stack of block IDs.
    ///
    /// Each block must have a known block ID to give its embedded records a predefined semantics.
    /// Due to the hierarchical structure of the blocks, the `Bitcode` parser must keep track of
    /// the current block ID width while entering (and leaving) new scopes.
    ///
    /// See [ENTER_SUBBLOCK Encoding](https://www.llvm.org/docs/BitCodeFormat.html#enter-subblock-encoding).
    pub(crate) block_id_stack: Vec<codes::block_id::BlockID>,
    /// **Internal** stack of abbreviation definition.
    ///
    /// Each block may add new application-specific abbreviation definition to its internal set.
    /// Due to the hierarchical structure of the blocks, the `Bitcode` parser must keep track of
    /// the each set while entering (and leaving) new block scopes.
    ///
    /// See [DEFINE_ABBREV Encoding](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
    pub(crate) abbreviation_definition_stack:
        Vec<Vec<abbreviation_definition::AbbreviationDefinition>>,
    /// **Internal** type idx.
    ///
    /// The LLVM bitcode format allows forward references to type entries. Hereby, the
    /// `Bitcode` parser may create uninitialized entries which will be replaced at the time of
    /// definition. Therefore, it must keep track of the next valid index within the actual
    /// type table.
    ///
    /// See [type](crate::internal_bitcode::blocks::type::Type).
    pub(crate) current_type_idx: usize,
    pub(crate) current_name_struct_type: Option<String>,
    /// **Internal** operand idx.
    ///
    /// The LLVM bitcode format allows forward references to operand entries. Hereby, the
    /// `Bitcode` parser may create uninitialized entries which will be replaced at the time of
    /// definition. Therefore, it must keep track of the next valid index within the actual
    /// operand table.
    ///
    /// See [operand](crate::internal_bitcode::operand::Operand).
    pub(crate) current_operand_idx: usize,
    /// **Internal** stack of operand lengths.
    ///
    /// Each function block may add new operands such as constants or local variables to the global
    /// operands stack. Upon exit, the operand stack must be cleaned up.
    pub(crate) operands_len_stack: Vec<usize>,
    /// **Internal** map of abbreviation definition within `BLOCKINFO`.
    ///
    /// While application-specific abbreviation definition are normally only visible in its
    /// surrounding block, definition within the `BLOCKINFO` are globally referencable by the
    /// specified block type.
    /// Therefore, the `Bitcode` parser must keep track of every global abbreviation definition and
    /// its mapping to the provided block ID.
    ///
    /// See [DEFINE_ABBREV Encoding](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
    pub(crate) global_abbreviation_definitions_map:
        BTreeMap<codes::block_id::BlockID, Vec<abbreviation_definition::AbbreviationDefinition>>,
    /// **Internal** `SETBID` target of `BLOCKINFO`.
    ///
    /// The `BLOCKINFO` may introduce new (global) application-specific abbreviation definition for other block
    /// types, as specified by the `SETBID` record.
    /// The `Bitcode` parser must keep of the current targeted block ID.
    ///
    /// See [#0 - BLOCKINFO Block](https://www.llvm.org/docs/BitCodeFormat.html#blockinfo-block).
    pub(crate) block_info_target: Option<codes::block_id::BlockID>,
    /// **Internal** attribute groups table.
    ///
    /// The `PARAMATTR_GROUP_BLOCK` block may introduce new attribute groups which are
    /// referenced within the `PARAMATTR_CODE_ENTRY` record.
    /// Therefore, the `Bitcode` parser has to keep track of them.
    ///
    /// See [AttributeGroup](crate::internal_bitcode::blocks::attribute::AttributeGroup) and [PARAMATTR_GROUP_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#paramattr-group-block-contents).
    pub(crate) attribute_group_table: BTreeMap<usize, attribute::AttributeGroup>,
    /// **Internal** list of attributes.
    ///
    /// The `Bitcode` parser manages its own *internal* list of all identified attributes within
    /// the examined module.
    ///
    /// See:
    /// * [Attribute](crate::internal_bitcode::blocks::attribute::Attribute)
    /// * [PARAMATTR_GROUP_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#paramattr-group-block-contents).
    /// * [Parameter Attributes](https://llvm.org/docs/LangRef.html#parameter-attributes)
    /// * [Function Attributes](https://llvm.org/docs/LangRef.html#function-attributes).
    pub(crate) attributes: Vec<Vec<attribute::AttributeGroup>>,
    /// **Internal** `SETTYPE` target of `Constants` block.
    ///
    /// The `CONSTANTS` block has to explicit state the type of its constant definition by emitting the `SETTYPE` record.
    /// While parsing the constants table, the `Bitcode` parser must keep of the current targeted type.
    ///
    /// See [Constant](crate::internal_bitcode::blocks::constant::Constant).
    pub(crate) current_settype: Option<ty::TypeInternalRef>,
    /// **Internal** target function index.
    ///
    /// To match the global function definition (as [MODULE_CODE_FUNCTION
    /// Record](MODULE_CODE_FUNCTION Record)) and the associated function body (as [Function_BLOCK
    /// Contents](https://www.llvm.org/docs/BitCodeFormat.html#function-block-contents)), the
    /// `Bitcode` parser keeps track of the current function index.
    ///
    /// See [Function](crate::internal_bitcode::blocks::function::Function).
    pub(crate) current_function_idx: usize,
    /// **Internal** Metadata Stack.
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub(crate) current_metadata: Vec<metadata::MetadataInternalRef>,
    /// **Internal** metadata counter.
    ///
    /// The LLVM bitcode format allows forward references to metadata entries. Hereby, the
    /// `Bitcode` parser may create uninitialized entries which will be replaced at the time of
    /// definition. Therefore, it must keep track of the next valid index within the actual
    /// metadata table.
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub(crate) current_metadata_idx: usize,
    /// TODO: LLVM seems to use an arbitrary (?) relative offset.
    pub(crate) relative_metadata_idx: Option<isize>,
    /// **Internal** stack of metadata lengths.
    ///
    /// Each function block may add new metadata such as constants or local variables to the global
    /// metadata stack. Upon exit, the metadata stack must be cleaned up.
    pub(crate) metadata_len_stack: Vec<usize>,
    /// Name of next [Metadata::NamedNode](crate::internal_bitcode::blocks::metadata::Metadata::NamedNode).
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub(crate) current_metadata_name: Option<String>,
    /// **Internal** current debug location
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub(crate) current_debug_loc: Option<metadata::MetadataInternalRef>,
}

impl<'a> BitcodeReader<'a> {
    /// Create a new `BitcodeReader` from initialized `BitReader`
    ///
    /// * `bitreader`: Initialized `BitReader`.
    /// * `ignore_metadata`: Flag to ignore metadata.
    pub fn new(bitreader: bit_reader::BitReader<'a>, ignore_metadata: bool) -> Self {
        /* Prepare module */
        BitcodeReader {
            bitreader,

            producer: String::new(),
            epoch: None,
            version: None,
            triple: None,
            data_layout: None,
            source_filename: None,
            vstoffset: None,
            assembler: vec![],
            types: vec![],
            global_variables: vec![],
            functions: vec![],
            declared_functions: vec![],
            instructions: vec![],
            constants: vec![],
            strtab: vec![],
            symtab: vec![],
            metadata: vec![],
            named_metadata: BTreeMap::new(),
            comdats: vec![],
            section_names: vec![],

            ignore_metadata,

            instruction_count: 0,
            abbreviation_id_width_stack: vec![INITIAL_ABBREVIATION_ID_WIDTH],
            block_id_stack: vec![],
            abbreviation_definition_stack: vec![],
            current_type_idx: 0,
            current_name_struct_type: None,
            current_operand_idx: 0,
            operands_len_stack: vec![],
            global_abbreviation_definitions_map: BTreeMap::new(),
            block_info_target: None,
            attribute_group_table: BTreeMap::new(),
            attributes: vec![],
            current_settype: None,
            operands: vec![],
            current_function_idx: 0,
            current_metadata: vec![],
            metadata_len_stack: vec![],
            current_metadata_idx: 0,
            relative_metadata_idx: None,
            current_metadata_name: None,
            current_debug_loc: None,
        }
    }

    /// Parse bitcode module.
    ///
    /// * `bitreader`: Bitstream reader
    /// * `ignore_metadata`: Ignore metadata
    ///
    /// # Examples
    /// ```no_run
    /// use llvm_ir_parser::parser::bit_reader::BitReader;
    /// use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;
    ///
    /// /* Read input file */
    /// let input = std::fs::read("test.bc").unwrap();
    ///
    /// /* Create bitreader */
    /// let bitreader = BitReader::new(&input[..]);
    ///
    /// /* Parse bitcode */
    /// let mut bitcode_reader = BitcodeReader::new(bitreader, false);
    /// let bitcode = bitcode_reader.parse().unwrap();
    ///
    /// println!("Producer of bitcode file: {}", bitcode.producer);
    /// ```
    pub fn parse(&mut self) -> Result<bitcode::bitcode::Bitcode, error::ParserError> {
        /* Verify magic string */
        if let Err(error) = Self::verify_magic_string(&mut self.bitreader) {
            log::error!("Unable to verify magic string: {}", error);
            return Err(error);
        }

        /* Try parsing bitcode */
        while !self.bitreader.reached_eof() {
            /* Get (current) abbreviation ID width */
            let abbreviation_id_width = match self.abbreviation_id_width_stack.last() {
                Some(abbreviation_id_width) => abbreviation_id_width,
                None => {
                    let error = error::ParserError::UnexpectedAbbreviationDefinition;
                    log::error!("Unable to define abbreviation: {}", error);
                    return Err(error);
                }
            };

            /* Get abbreviation ID */
            let abbreviation_id = match self
                .bitreader
                .get_fixed_width_integer(*abbreviation_id_width)
            {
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

                    if let Err(error) = self.process_end_block() {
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

                    if let Err(error) = self.process_enter_subblock() {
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
                    if let Err(error) = self.process_define_abbreviation() {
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
                    let record = match record::UnabbreviatedRecord::parse(&mut self.bitreader) {
                        Ok(record) => record,
                        Err(error) => {
                            log::error!("Unable to read unabbreviated record: {}", error);
                            return Err(error);
                        }
                    };
                    log::debug!("Found {}", record);

                    /* Further process unabbreviated record */
                    if let Err(error) =
                        self.process_generic_record(record::Record::UnabbreviatedRecord(record))
                    {
                        log::error!("Unable to parse abbreviated record: {}", error);
                        return Err(error);
                    }
                }

                abbreviation_id::AbbreviationID::AbbreviatedRecord(id) => {
                    log::debug!("Found abbreviation ID {}", abbreviation_id);

                    /* Get abbreviation definitions */
                    let abbreviation_definitions = match self.abbreviation_definition_stack.last() {
                        Some(abbreviation_definitions) => abbreviation_definitions,
                        None => {
                            let error = error::ParserError::UnknownAbbrevationDefinitionID;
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
                            let error = error::ParserError::UnknownAbbrevationDefinitionID;
                            log::error!("Unable to find abbreviation definition: {}", error);
                            return Err(error);
                        }
                    };

                    /* Parse abbreviated record */
                    let record = match record::AbbreviatedRecord::parse(
                        &abbreviation_definition,
                        &mut self.bitreader,
                    ) {
                        Ok(record) => record,
                        Err(error) => {
                            log::error!("Unable to read abbreviated record: {}", error);
                            return Err(error);
                        }
                    };
                    log::debug!("Found {}", record);

                    /* Further process abbreviated record */
                    if let Err(error) =
                        self.process_generic_record(record::Record::AbbreviatedRecord(record))
                    {
                        log::error!("Unable to parse abbreviated record: {}", error);
                        return Err(error);
                    }
                }
            }
        }

        if let Err(error) = self.sanitize() {
            log::error!("Unable to sanize parsed LLVM IR: {}", error);
            return Err(error);
        }

        while let Some(metadata) = self.current_metadata.pop() {
            self.metadata.push(metadata);
        }
        self.metadata.reverse();

        /* Create Bitcode from parser */
        let mut bitcode = internal_bitcode::bitcode::Bitcode {
            producer: String::new(),
            epoch: None,
            version: None,
            triple: None,
            data_layout: None,
            source_filename: None,
            vstoffset: None,
            assembler: Vec::new(),
            types: Vec::new(),
            global_variables: Vec::new(),
            functions: Vec::new(),
            declared_functions: Vec::new(),
            instructions: Vec::new(),
            constants: Vec::new(),
            metadata: Vec::new(),
            named_metadata: BTreeMap::new(),
            comdats: Vec::new(),
        };

        mem::swap(&mut bitcode.producer, &mut self.producer);
        mem::swap(&mut bitcode.epoch, &mut self.epoch);
        mem::swap(&mut bitcode.version, &mut self.version);
        mem::swap(&mut bitcode.triple, &mut self.triple);
        mem::swap(&mut bitcode.data_layout, &mut self.data_layout);
        mem::swap(&mut bitcode.source_filename, &mut self.source_filename);
        mem::swap(&mut bitcode.vstoffset, &mut self.vstoffset);
        mem::swap(&mut bitcode.assembler, &mut self.assembler);
        mem::swap(&mut bitcode.types, &mut self.types);
        mem::swap(&mut bitcode.global_variables, &mut self.global_variables);
        mem::swap(&mut bitcode.functions, &mut self.functions);
        mem::swap(
            &mut bitcode.declared_functions,
            &mut self.declared_functions,
        );
        mem::swap(&mut bitcode.instructions, &mut self.instructions);
        mem::swap(&mut bitcode.constants, &mut self.constants);
        mem::swap(&mut bitcode.metadata, &mut self.metadata);
        mem::swap(&mut bitcode.named_metadata, &mut self.named_metadata);
        mem::swap(&mut bitcode.comdats, &mut self.comdats);

        /* TODO: Perform cleanup */

        let mut resolver = resolver::BitcodeResolver::new();
        let bitcode = resolver.resolve_bitcode(bitcode);
        Ok(bitcode)
    }

    /// Sanitize the parsed LLVM IR bitcode.
    ///
    /// The `Bitcode` parser will iterate over each block exactly once. Therefore, any unresolved
    /// reference, such as forward references to identifier names, must be adjusted afterwards. To
    /// encapsulate this process, the `sanitize` function can be used. Hereby, the following problems will
    /// be addressed:
    /// * Remove empty basic blocks
    /// * Update (logical) program counter for each label
    /// * Allocate an unique (local) identifier for each label
    /// * Update basic block IDs
    /// * Resolve identifier names
    fn sanitize(&mut self) -> Result<(), error::ParserError> {
        /* Preprocess all basic blocks: Remove empty basic blocks */
        for mut function in self.functions.iter().map(|e| e.as_mut()) {
            function
                .basic_blocks
                .retain(|e| e.as_ref().instructions.len() != 0);
        }

        for function in self.functions.iter().map(|e| e.as_ref()) {
            /* Initialize map for lookup */
            let mut translation_map = BTreeMap::new();
            for instruction in function.instructions.iter().map(|e| e.as_ref()) {
                match &*instruction {
                    instruction::Instruction::Br(br) => {
                        if let Some(dst_label) = br.dst_label {
                            translation_map.insert(dst_label, None);
                        }

                        if let Some(if_true_dst_label) = br.if_true_dst_label {
                            translation_map.insert(if_true_dst_label, None);
                        }

                        if let Some(if_false_dst_label) = br.if_false_dst_label {
                            translation_map.insert(if_false_dst_label, None);
                        }
                    }
                    instruction::Instruction::Switch(switch) => {
                        translation_map.insert(switch.default_label, None);
                        for label in switch.labels.iter() {
                            translation_map.insert(*label, None);
                        }
                    }
                    instruction::Instruction::Phi(_) => { /* Nothing to do here! */ }
                    instruction::Instruction::Ret(_) => { /* Nothing to do here! */ }
                    instruction::Instruction::Unreachable(_) => { /* Nothing to do here! */ }
                    _ => {
                        assert!(!instruction.is_terminator())
                    }
                }
            }

            /* Translate basic block ID to PC */
            for (&basic_block_id, pc) in translation_map.iter_mut() {
                let basic_block = function
                    .basic_blocks
                    .iter()
                    .find(|bb| bb.as_ref().get_id() == basic_block_id)
                    .unwrap();
                *pc = Some(basic_block.as_ref().instructions.first().unwrap().get_pc());
            }

            /* Update program counter */
            for mut instruction in function.instructions.iter().map(|e| e.as_mut()) {
                match &mut *instruction {
                    instruction::Instruction::Br(br) => {
                        if let Some(dst_label) = br.dst_label {
                            let pc = translation_map.get(&dst_label).unwrap().unwrap();
                            br.dst = Some(
                                isize::try_from(pc).unwrap()
                                    - isize::try_from(br.get_pc()).unwrap(),
                            );
                        }

                        if let Some(if_true_dst_label) = br.if_true_dst_label {
                            let pc = translation_map.get(&if_true_dst_label).unwrap().unwrap();
                            br.if_true_dst = Some(
                                isize::try_from(pc).unwrap()
                                    - isize::try_from(br.get_pc()).unwrap(),
                            );
                        }

                        if let Some(if_false_dst_label) = br.if_false_dst_label {
                            let pc = translation_map.get(&if_false_dst_label).unwrap().unwrap();
                            br.if_false_dst = Some(
                                isize::try_from(pc).unwrap()
                                    - isize::try_from(br.get_pc()).unwrap(),
                            );
                        }
                    }
                    instruction::Instruction::Switch(switch) => {
                        switch.default_label_dst =
                            translation_map.get(&switch.default_label).unwrap().unwrap();

                        let base_pc = isize::try_from(switch.get_pc()).unwrap();
                        assert!(switch.labels_dst.len() == switch.labels.len());
                        for (pc, label) in switch.labels_dst.iter_mut().zip(switch.labels.iter()) {
                            *pc = translation_map
                                .get(label)
                                .unwrap()
                                .unwrap()
                                .try_into()
                                .unwrap();
                            *pc -= base_pc;
                        }
                    }
                    instruction::Instruction::Phi(_) => { /* Nothing to do here! */ }
                    instruction::Instruction::Ret(_) => { /* Nothing to do here! */ }
                    instruction::Instruction::Unreachable(_) => { /* Nothing to do here! */ }
                    _ => {
                        assert!(!instruction.is_terminator())
                    }
                }
            }
        }

        /* Allocate unique local identifier for lables */
        for function in self.functions.iter().map(|e| e.as_ref()) {
            let mut local_identifier_cnt = function.parameters.len();

            /* Update local variables and create map for old to new basic block ID */
            let mut basic_block_id_map = BTreeMap::new();
            for basic_block in function.basic_blocks.iter().map(|e| e.as_ref()) {
                /* Save new basic block ID */
                basic_block_id_map.insert(basic_block.get_id(), local_identifier_cnt);

                /* Increment local identifier count */
                local_identifier_cnt += 1;

                /* Patch identifier of local variables */
                for instruction in basic_block.instructions.iter().map(|e| e.as_ref()) {
                    if instruction.has_result() {
                        let dst_operand = instruction.get_destination_operand();
                        if let operand::Operand::LocalVariable(local_var) = &*dst_operand.as_ref() {
                            local_var.as_mut().identifier = local_identifier_cnt;
                            local_identifier_cnt += 1;
                        };
                    }
                }
            }

            /* Update basic block IDs */
            for mut basic_block in function.basic_blocks.iter().map(|e| e.as_mut()) {
                let new_id = basic_block_id_map.get(&basic_block.get_id()).unwrap();
                basic_block.id = *new_id;

                for mut instruction in basic_block.instructions.iter().map(|e| e.as_mut()) {
                    match &mut *instruction {
                        instruction::Instruction::Br(br) => {
                            if let Some(dst_label) = br.dst_label {
                                br.dst_label = Some(*basic_block_id_map.get(&dst_label).unwrap());
                            }

                            if let Some(if_true_dst_label) = br.if_true_dst_label {
                                br.if_true_dst_label =
                                    Some(*basic_block_id_map.get(&if_true_dst_label).unwrap());
                            }

                            if let Some(if_false_dst_label) = br.if_false_dst_label {
                                br.if_false_dst_label =
                                    Some(*basic_block_id_map.get(&if_false_dst_label).unwrap());
                            }
                        }
                        instruction::Instruction::Switch(switch) => {
                            switch.default_label =
                                *basic_block_id_map.get(&switch.default_label).unwrap();
                            for label in switch.labels.iter_mut() {
                                *label = *basic_block_id_map.get(label).unwrap();
                            }
                        }
                        instruction::Instruction::Phi(phi) => {
                            for (old_id, _) in phi.src_operands.iter_mut() {
                                *old_id = *basic_block_id_map.get(old_id).unwrap();
                            }
                        }
                        instruction::Instruction::Ret(_) => { /* Nothing to do here! */ }
                        instruction::Instruction::Unreachable(_) => { /* Nothing to do here! */ }
                        _ => {
                            assert!(!instruction.is_terminator())
                        }
                    }
                }
            }
        }

        /* Update names */
        for mut function in self.declared_functions.iter().map(|e| e.as_mut()) {
            let identifier = match self
                .strtab
                .last()
                .unwrap()
                .get(function.strtab_offset..function.strtab_offset + function.strtab_size)
            {
                Some(identifier) => identifier,
                None => {
                    let error = error::ParserError::UnknownSymbol;
                    log::error!("Unable to set function name: {}", error);
                    return Err(error);
                }
            };

            function.set_identifier(identifier.to_string());
        }

        for mut global_variable in self.global_variables.iter().map(|e| e.as_mut()) {
            let identifier = match self.strtab.last().unwrap().get(
                global_variable.strtab_offset
                    ..global_variable.strtab_offset + global_variable.strtab_size,
            ) {
                Some(identifier) => identifier,
                None => {
                    let error = error::ParserError::UnknownSymbol;
                    log::error!("Unable to set global variable name: {}", error);
                    return Err(error);
                }
            };

            global_variable.set_identifier(identifier.to_string());
        }

        for mut comdat in self.comdats.iter().map(|e| e.as_mut()) {
            let name = match self
                .strtab
                .last()
                .unwrap()
                .get(comdat.strtab_offset..comdat.strtab_offset + comdat.strtab_size)
            {
                Some(name) => name,
                None => {
                    let error = error::ParserError::UnknownSymbol;
                    log::error!("Unable to set comdat name: {}", error);
                    return Err(error);
                }
            };

            comdat.set_name(name.to_string());
        }

        return Ok(());
    }

    /// Verify magic string of bitcode file.
    ///
    /// Verify the magic signature (encoded as `['B' (8), 'C' (8), 0x0 (4), 0xC (4), 0xE (4), 0xD (4)]`) for LLVM IR files.
    ///
    /// * `bitreader`: Bitstream reader
    ///
    /// # Errors
    ///
    /// * [`InvalidBitcodeFileSignature`](crate::error::ParserError::InvalidBitcodeFileSignature)
    /// * [`IntegerUnderflow`](crate::error::ParserError::IntegerUnderflow)
    /// * [`IntegerOverflow`](crate::error::ParserError::IntegerOverflow)
    /// * [`UnexpectedEOF`](crate::error::ParserError::UnexpectedEOF)
    ///
    /// See [LLVM IR Magic Number](https://www.llvm.org/docs/BitCodeFormat.html#llvm-ir-magic-number).
    fn verify_magic_string(
        bitreader: &mut bit_reader::BitReader,
    ) -> Result<(), error::ParserError> {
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
            let error = error::ParserError::InvalidBitcodeFileSignature;
            log::error!("{}", error);
            return Err(error);
        }

        Ok(())
    }

    /// Process `ENTER_SUBBLOCK` record.
    ///
    /// Create a new block as part of the builtin `ENTER_SUBBLOCK` abbreviation.
    /// The record follows the following format: `[ENTER_SUBBLOCK, blockid (vbr8), newabbrevlen
    /// (vbr4), <align32bits>, blocklen (32)]`.
    ///
    /// * `bitreader`: Bitstream reader
    ///
    /// # Errors
    ///
    /// * [`IntegerUnderflow`](crate::error::ParserError::IntegerUnderflow)
    /// * [`IntegerOverflow`](crate::error::ParserError::IntegerOverflow)
    /// * [`UnexpectedEOF`](crate::error::ParserError::UnexpectedEOF)
    ///
    /// See [ENTER_SUBBLOCK Encoding](https://www.llvm.org/docs/BitCodeFormat.html#enter-subblock-encoding).
    fn process_enter_subblock(&mut self) -> Result<(), error::ParserError> {
        /* Try to read block ID */
        let block_id = match self.bitreader.get_variable_width_integer(8) {
            Ok(value) => value,
            Err(error) => {
                log::error!("Unable to read block ID: {}", error);
                return Err(error);
            }
        };
        let block_id = codes::block_id::BlockID::from(block_id);

        /* Try to read new abbreviation ID width */
        let new_abbrev_id_width = match self.bitreader.get_variable_width_integer(4) {
            Ok(value) => value,
            Err(error) => {
                log::error!("Unable to read new abbreviation ID width: {}", error);
                return Err(error);
            }
        };

        /* Align to 32bits */
        if let Err(error) = self.bitreader.align(32) {
            log::error!("Unable to align to multiple of 32bits: {}", error);
            return Err(error);
        };

        /* Try to read block length */
        let block_len = match self.bitreader.get_fixed_width_integer(32) {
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
        if codes::block_id::BlockID::Function == block_id {
            self.operands_len_stack.push(self.current_operand_idx);
            self.metadata_len_stack.push(self.current_metadata_idx);
        }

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

    /// Process `DEFINE_ABBREV` record.
    ///
    /// Define a new abbreviation as part of the builtin `DEFINE_ABBREV` abbreviation.
    ///
    /// * `bitreader`: Bitstream reader
    ///
    /// # Errors
    ///
    /// * [`UnexpectedAbbreviationDefinition`](crate::error::ParserError::UnexpectedAbbreviationDefinition)
    /// * [`InvalidAbbreviationOperandCode`](crate::error::ParserError::InvalidAbbreviationOperandCode)
    /// * [`IntegerUnderflow`](crate::error::ParserError::IntegerUnderflow)
    /// * [`IntegerOverflow`](crate::error::ParserError::IntegerOverflow)
    /// * [`UnexpectedEOF`](crate::error::ParserError::UnexpectedEOF)
    ///
    /// See [DEFINE_ABBREV Encoding](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
    fn process_define_abbreviation(&mut self) -> Result<(), error::ParserError> {
        /* Try to read abbreviation definition */
        let abbreviation_definition =
            match abbreviation_definition::AbbreviationDefinition::parse(&mut self.bitreader) {
                Ok(abbreviation_definition) => abbreviation_definition,
                Err(error) => {
                    log::error!("Unable to read abbreviation definition: {}", error);
                    return Err(error);
                }
            };
        log::info!("{}", abbreviation_definition);

        /* Check for local or global definition */
        let block_id = match self.block_id_stack.last() {
            Some(block_id) => block_id,
            None => {
                let error = error::ParserError::UnexpectedAbbreviationDefinition;
                log::error!("Unable to get current block context: {}", error);
                return Err(error);
            }
        };

        /* Update internals */
        match block_id {
            /* Global definition */
            codes::block_id::BlockID::BlockInfo => {
                let target_block_id = match self.block_info_target {
                    Some(target_block_id) => target_block_id,
                    None => {
                        let error = error::ParserError::UnexpectedAbbreviationDefinition;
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

            /* Local definition */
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

    /// Process `END_BLOCK` record.
    ///
    /// Leave the current block scope as part of the builtin `END_BLOCK` abbreviation.
    /// The record follows the following format: `[END_BLOCK, <align32bits>]`.
    ///
    /// * `bitreader`: Bitstream reader
    ///
    /// # Errors
    ///
    /// * [`UnexpectedEndBlock`](crate::error::ParserError::UnexpectedEndBlock)
    /// * [`UnknownOperand`](crate::error::ParserError::UnknownOperand)
    /// * [`UnexpectedEOF`](crate::error::ParserError::UnexpectedEOF)
    ///
    /// See [END_BLOCK Encoding](https://www.llvm.org/docs/BitCodeFormat.html#end-block-encoding).
    fn process_end_block(&mut self) -> Result<(), error::ParserError> {
        /* Update internals */
        if self.abbreviation_id_width_stack.pop().is_none() {
            let error = error::ParserError::UnexpectedEndBlock;
            log::error!("{}", error);
            return Err(error);
        };

        let block_id = match self.block_id_stack.pop() {
            Some(id) => id,
            None => {
                let error = error::ParserError::UnexpectedEndBlock;
                log::error!("{}", error);
                return Err(error);
            }
        };

        if self.abbreviation_definition_stack.pop().is_none() {
            let error = error::ParserError::UnexpectedEndBlock;
            log::error!("{}", error);
            return Err(error);
        };

        assert!(self.abbreviation_id_width_stack.len() == self.block_id_stack.len() + 1);
        assert!(
            self.abbreviation_id_width_stack.len() == self.abbreviation_definition_stack.len() + 1
        );

        log::info!("Leave block with {}", block_id);

        /* Align to 32 bits */
        if let Err(error) = self.bitreader.align(32) {
            log::error!("Unable to align block end to multiple of 32bits: {}", error);
            return Err(error);
        }

        /* Update function index and perform cleanup (if necessary) */
        if block_id == codes::block_id::BlockID::Function {
            /* Update internal function counter */
            self.current_function_idx += 1;

            /* Pop old operands from global operand stack */
            let old_operands_len = self.operands_len_stack.pop().unwrap();
            while self.operands.len() > old_operands_len {
                self.operands.pop();
            }
            self.current_operand_idx = self.operands.len();

            /* Pop old metadata from global metadata stack */
            let old_metadata_len = self.metadata_len_stack.pop().unwrap();
            while self.current_metadata.len() > old_metadata_len {
                self.metadata.push(self.current_metadata.pop().unwrap());
            }
            self.current_metadata_idx = self.current_metadata.len();
        }

        Ok(())
    }

    /// Process the given record within as part of the current block scope.
    ///
    /// * `record`: Bitstream reader
    fn process_generic_record(&mut self, record: record::Record) -> Result<(), error::ParserError> {
        /* Get current block id */
        let block_id = match self.block_id_stack.last() {
            Some(id) => id,
            None => {
                let error = match record {
                    record::Record::AbbreviatedRecord(_) => {
                        error::ParserError::UnexpectedAbbreviatedRecord
                    }
                    record::Record::UnabbreviatedRecord(_) => {
                        error::ParserError::UnexpectedUnabbreviatedRecord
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
                            let error = error::ParserError::InvalidAttributeGroupIndex;
                            log::error!("{}", error);
                            return Err(error);
                        }
                    };
                    let attributes = self.attributes.last_mut().unwrap();
                    attributes.push(attribute_group.clone());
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
                if !self.ignore_metadata {
                    let _: PhantomData<metadata::Metadata> = match self.process_record(record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process identification entry: {}", error);
                            return Err(error);
                        }
                    };
                }
            }
            codes::block_id::BlockID::MetadataAttachment => {
                if !self.ignore_metadata {
                    log::warn!("TODO: Skipping metadata attachment ID record: {}", record);
                }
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
                if !self.ignore_metadata {
                    log::warn!("TODO: Skipping metadata kind record: {}", record);
                }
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

    /// Allocate a new pseudo program counter.
    pub fn allocate_pc(&mut self) -> usize {
        let ret = self.instruction_count;
        self.instruction_count += 1;
        return ret;
    }

    /// Generate explicit cast from implicit cast passed as an argument.
    ///
    /// Convert an implicit cast, which may be directly passed to an LLVM IR instruction (such as `call
    /// void @llvm.memcpy.p0i8.p0i8.i64(i8* align 16 ..., i8* align 16 bitcast ..., i64 ..., i1
    /// ...)`), to an explicit `cast` instruction in the scope of the current function (described by
    /// `self.current_function_idx`). The generated instruction will automatically be appended to
    /// the local/global instruction list.
    ///
    /// * `implicit_cast`: Constant describing implicit cast.
    /// * `dst_ty`: Destination type of cast
    ///
    /// # Panics
    /// The `implicit_cast` paramater must describe a
    /// [Constant::CeCast](crate::internal_bitcode::blocks::constant::Constant::CeCast).
    pub(crate) fn convert_implicit_cast(
        &mut self,
        implicit_cast: constant::ConstantInternalRef,
        dst_ty: ty::TypeInternalRef,
    ) -> Result<instruction::InstructionInternalRef, error::ParserError> {
        if let constant::Constant::CeCast {
            opcode,
            ty: _,
            operand,
        } = &*implicit_cast.as_ref()
        {
            /* Allocate new (destination) local variable */
            let function = match self.functions.get(self.current_function_idx) {
                Some(function) => function.clone(),
                None => {
                    let error = error::ParserError::UnknownFunction;
                    log::error!(
                        "Unable to allocate local variable for result of cast: {}",
                        error
                    );
                    return Err(error);
                }
            };

            /* XXX: Overwrite dst_ty in case of inttoptr */
            let dst_ty = match opcode {
                codes::opcode::CastOpcode::IntToPtr => {
                    ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 })
                }
                _ => dst_ty,
            };

            let dst_operand = match function.as_mut().alloc_local_variable(dst_ty.clone()) {
                Ok(operand) => operand,
                Err(error) => {
                    log::error!(
                        "Unable to allocate local variable for result of cast: {}",
                        error
                    );
                    return Err(error);
                }
            };
            let dst_operand = operand::Operand::LocalVariable(dst_operand);
            let dst_operand = operand::OperandInternalRef::new(dst_operand);

            /* Prepare source operand */
            let src_ty = operand.as_ref().typed();
            let src_operand = operand.clone();

            /* Add fresh CastOp */
            let mut cast_op = instruction::Instruction::CastOp(cast_op::CastOp::new(
                dst_ty,
                src_ty,
                dst_operand.clone(),
                src_operand,
                opcode.clone(),
            ));
            cast_op.set_pc(self.allocate_pc());
            log::info!("{}", cast_op);

            let cast = instruction::InstructionInternalRef::new(cast_op);
            self.instructions.push(cast.clone());
            function.as_mut().add_instruction(cast.clone());
            return Ok(cast);
        }

        panic!("Expected Constant::CeCast as input!");
    }

    /// Generate explicit getelementptr from implicit CeInboundsGep passed as an argument.
    ///
    /// Convert an implicit getelementptr, which may be directly passed to an LLVM IR instruction
    /// (such as `call i64 @strlen(i8* noundef getelementptr inbounds ([13 x i8], [13 x i8]* @.str,
    /// i64 0, i64 0))`), to an explicit `gep` instruction in the scope of the current function
    /// (described by `self.current_function_idx`). The generated instruction will automatically be
    /// appended to the local/global instruction list.
    ///
    /// * `implicit_gep`: Constant describing implicit cast.
    ///
    /// # Panics
    /// The `implicit_gep` paramater must describe a
    /// [Constant::CeInboundsGep](crate::internal_bitcode::blocks::constant::Constant::CeInboundsGep).
    pub(crate) fn convert_implicit_gep(
        &mut self,
        implicit_gep: constant::ConstantInternalRef,
    ) -> Result<instruction::InstructionInternalRef, error::ParserError> {
        if let constant::Constant::CeInboundsGep {
            ty,
            base_ty,
            src_operand,
            offsets,
        } = &*implicit_gep.as_ref()
        {
            /* Allocate new (destination) local variable */
            let function = match self.functions.get(self.current_function_idx) {
                Some(function) => function.clone(),
                None => {
                    let error = error::ParserError::UnknownFunction;
                    log::error!(
                        "Unable to allocate local variable for result of cast: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let dst_operand = match function.as_mut().alloc_local_variable(ty.clone()) {
                Ok(operand) => operand,
                Err(error) => {
                    log::error!(
                        "Unable to allocate local variable for result of cast: {}",
                        error
                    );
                    return Err(error);
                }
            };
            let dst_operand = operand::Operand::LocalVariable(dst_operand);
            let dst_operand = operand::OperandInternalRef::new(dst_operand);

            /* Add fresh Gep */
            let mut gep = instruction::Instruction::Gep(gep::Gep::new(
                true,
                base_ty.clone(),
                src_operand.clone(),
                dst_operand,
                offsets.iter().cloned().collect(),
            ));
            gep.set_pc(self.allocate_pc());
            log::info!("{}", gep);

            let gep = instruction::InstructionInternalRef::new(gep);
            self.instructions.push(gep.clone());
            function.as_mut().add_instruction(gep.clone());
            return Ok(gep);
        }

        panic!("Expected Constant::CeCast as input!");
    }
}

impl<'a> CheckHealth for BitcodeReader<'a> {
    fn check_health(&self) -> Result<(), error::ParserError> {
        /* Check version */
        if let Some(version) = self.version {
            match version {
                0 | 1 | 2 => { /* Nothing to do here! */ }
                _ => {
                    let error = error::ParserError::InvalidBitcodeVersion;
                    log::error!("Health check of version failed: {}", error);
                    return Err(error);
                }
            }
        }

        /* Check triple */
        if let Some(triple) = &self.triple {
            let mut identifiers = triple.split_terminator('-');

            /* Check architecture */
            match identifiers.next() {
                Some(architecture) => {
                    match architecture {
                        "x86_64" => { /* Nothing to do here */ }
                        _ => {
                            let error = error::ParserError::InvalidBitcodeVersion;
                            log::error!(
                                "Health check of architecture (target triple) failed: {}",
                                error
                            );
                            return Err(error);
                        }
                    }
                }

                None => {
                    let error = error::ParserError::InvalidBitcodeVersion;
                    log::error!(
                        "Health check of architecture (target triple) failed: {}",
                        error
                    );
                    return Err(error);
                }
            };

            /* Check vendor */
            match identifiers.next() {
                Some(vendor) => {
                    match vendor {
                        "pc" => { /* Nothing to do here */ }
                        _ => {
                            let error = error::ParserError::InvalidBitcodeVersion;
                            log::error!("Health check of vendor (target triple) failed: {}", error);
                            return Err(error);
                        }
                    }
                }

                None => {
                    let error = error::ParserError::InvalidBitcodeVersion;
                    log::error!("Health check of vendor (target triple) failed: {}", error);
                    return Err(error);
                }
            };

            /* Check system */
            match identifiers.next() {
                Some(system) => {
                    match system {
                        "linux" => { /* Nothing to do here */ }
                        _ => {
                            let error = error::ParserError::InvalidBitcodeVersion;
                            log::error!("Health check of system (target triple) failed: {}", error);
                            return Err(error);
                        }
                    }
                }

                None => {
                    let error = error::ParserError::InvalidBitcodeVersion;
                    log::error!("Health check of system (target triple) failed: {}", error);
                    return Err(error);
                }
            };

            /* Check (optional) environment */
            if let Some(environment) = identifiers.next() {
                match environment {
                    "gnu" => { /* Nothing to do here */ }
                    _ => {
                        let error = error::ParserError::InvalidBitcodeVersion;
                        log::error!(
                            "Health check of environment (target triple) failed: {}",
                            error
                        );
                        return Err(error);
                    }
                }
            };

            /* Check types */
            for ty in self.types.iter() {
                match &*ty.as_ref() {
                    ty::Type::Uninitialized => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Health check of global variable failed: {}", error);
                        return Err(error);
                    }
                    _ => { /* Nothing to do here! */ }
                }
            }

            /* Check each global variable individually */
            for global_variable in self.global_variables.iter() {
                if let Err(error) = global_variable.as_ref().check_health() {
                    log::error!("Health check of global variable failed: {}", error);
                    return Err(error);
                }
            }

            /* Check uniqueness of each global variable identifier */
            let mut global_variable_name_set = BTreeSet::new();
            for global_variable in self.global_variables.iter() {
                if !global_variable_name_set.insert(global_variable.as_ref().identifier.clone()) {
                    let error = error::ParserError::InvalidIdentifier;
                    log::error!(
                        "Health check of unique global-variable identifier failed: {}",
                        error
                    );
                    return Err(error);
                }
            }
        }

        Ok(())
    }
}
