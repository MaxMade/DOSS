//! (Internal) Abstraction of LLVM bitcode.

use alloc::collections::btree_map::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::mem;

use crate::error;
use crate::internal_bitcode::blocks::asm;
use crate::internal_bitcode::blocks::comdat;
use crate::internal_bitcode::blocks::constant;
use crate::internal_bitcode::blocks::function;
use crate::internal_bitcode::blocks::global_variable;
use crate::internal_bitcode::blocks::metadata;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::section_name;
use crate::internal_bitcode::instructions::instruction;

use crate::internal_bitcode::program_counter::ProgramCounter;

/// 'Rusty' Abstraction of LLVM bitcode.
#[derive(Debug)]
pub struct Bitcode {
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
    #[allow(missing_docs)] // TODO: Add documentation for Bitcode::vstoffset.
    pub vstoffset: Option<usize>,
    /// List of module assmbler statements.
    ///
    /// See [Asm](crate::internal_bitcode::blocks::asm::Asm)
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
    /// List of constants.
    pub constants: Vec<constant::ConstantInternalRef>,
    /// Metadata Table.
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub metadata: Vec<metadata::MetadataInternalRef>,
    /// Named Metadata Table.
    ///
    /// See [Metadata](crate::internal_bitcode::blocks::metadata::Metadata).
    pub named_metadata: BTreeMap<String, metadata::MetadataInternalRef>,
    /// Comdat Entries.
    ///
    /// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
    pub comdats: Vec<comdat::ComdatInternalRef>,
    /// Section names.
    ///
    /// See [SectionName](crate::internal_bitcode::blocks::section_name::SectionName).
    pub section_names: Vec<section_name::SectionNameInternalRef>,
}

impl Bitcode {
    /// Create empty [`Bitcode`] instance.
    pub const fn new() -> Self {
        Self {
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
            section_names: Vec::new(),
        }
    }
}

impl Bitcode {
    /// Add function to bitcode module.
    ///
    /// * `func`: Function reference.
    pub fn add_function(
        &mut self,
        func: function::FunctionInternalRef,
    ) -> Result<(), error::ParserError> {
        /* Update list of instructions */
        let mut pc = self.instructions.len();

        for instruction in func.as_ref().instructions.iter() {
            /* Update program counter */
            instruction.as_mut().set_pc(pc);
            pc += 1;

            /* Add instruction to list of instructions */
            self.instructions.push(instruction.clone());
        }

        /* Check if function already exists */
        let previous_definition = self
            .declared_functions
            .iter()
            .find(|f| f.as_ref().identifier == func.as_ref().identifier);

        if let Some(old_func) = previous_definition {
            /* If function already exists, swap both definitions */
            mem::swap(&mut old_func.as_mut(), &mut func.as_mut());
        } else {
            /* Otherwise, add to list of functions */
            self.functions.push(func.clone());
            self.declared_functions.push(func.clone());
        }

        Ok(())
    }
}
