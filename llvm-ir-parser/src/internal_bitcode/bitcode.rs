//! (Internal) Abstraction of LLVM bitcode.

use alloc::collections::btree_map::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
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

/// Trait for outputting **valid** LLVM IR assembler.
pub trait DumpIR {
    /// Dump parsed LLVM IR
    ///
    /// * `writer`: Output Writer
    fn dump_ir(&self, writer: &mut dyn fmt::Write);
}

impl DumpIR for Bitcode {
    /// Dump parsed LLVM IR
    ///
    /// * `writer`: Output Writer
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use llvm_ir_parser::parser::bit_reader;
    /// use llvm_ir_parser::parser::bitcode_reader;
    ///
    /// // Read bitcode file into a bytes vector
    /// let input = std::fs::read("test.bc").unwrap();
    ///
    /// /* Create bit reader */
    /// let bitreader = bit_reader::BitReader::new(&input[..]);
    ///
    /// /* Parse bitcode file */
    /// let mut bitcode_reader = bitcode_reader::BitcodeReader::new(bitreader, false);
    /// let bitcode = bitcode_reader.parse();
    /// ```
    fn dump_ir(&self, writer: &mut dyn fmt::Write) {
        /* Dump Module Information */
        if let Some(source_file) = &self.source_filename {
            writer
                .write_fmt(format_args!("source_filename = \"{}\"\n", source_file))
                .unwrap();
        }
        if let Some(target_datalayout) = &self.data_layout {
            writer
                .write_fmt(format_args!(
                    "target datalayout = \"{}\"\n",
                    target_datalayout
                ))
                .unwrap();
        }
        if let Some(target_triple) = &self.triple {
            writer
                .write_fmt(format_args!("target triple = \"{}\"\n", target_triple))
                .unwrap();
        }

        writer.write_char('\n').unwrap();

        /* Dump module-level assembler */
        for asm in &self.assembler {
            writeln!(writer, "{}", asm).unwrap();
        }
        writeln!(writer, "").unwrap();

        /* Dump Struct Definitions */
        for struct_ty in self.types.iter() {
            if let ty::Type::Struct {
                name,
                packed: _,
                tys,
            } = &*struct_ty.as_ref()
            {
                if let Some(name) = name {
                    write!(writer, "%{} = type {{", name).unwrap();

                    let tys_len = tys.len();
                    for (i, ty) in tys.iter().enumerate() {
                        write!(writer, "{}", ty).unwrap();
                        if i < tys_len - 1 {
                            write!(writer, ", ").unwrap();
                        }
                    }

                    writeln!(writer, "}}",).unwrap();
                }
            };
        }

        writer.write_char('\n').unwrap();

        /* Dump Comdat entries */
        for comdat in self.comdats.iter() {
            write!(writer, "{}\n", comdat).unwrap();
        }

        writer.write_char('\n').unwrap();

        /* Dump Global Variables */
        for global_variable in self.global_variables.iter().map(|e| e.as_ref()) {
            global_variable.dump_ir(writer);
        }

        writer.write_char('\n').unwrap();

        /* Dump Functions */
        for function in self.declared_functions.iter().map(|e| e.as_ref()) {
            function.dump_ir(writer);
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
