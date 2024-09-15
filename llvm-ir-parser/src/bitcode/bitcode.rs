//! Internal abstraction of LLVM bitcode.

use alloc::collections::btree_map::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::bitcode::asm;
use crate::bitcode::comdat;
use crate::bitcode::constant;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::instructions::instruction;
use crate::bitcode::metadata;
use crate::bitcode::r#type as ty;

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
    /// See [Asm](crate::bitcode::asm::Asm)
    pub assembler: Vec<asm::Asm>,
    /// Type table.
    ///
    /// See [TypeCode](crate::parser::codes::type_code::TypeCode) and [TYPE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#type-block-contents).
    pub types: Vec<ty::TypeRef>,
    /// List of global variables.
    ///
    /// See [GlobalVariable](crate::bitcode::global_variable::GlobalVariable) and
    /// [MODULE_CODE_GLOBALVAR Record](https://www.llvm.org/docs/BitCodeFormat.html#id43).
    pub global_variables: Vec<global_variable::GlobalVariableRef>,
    /// List of functions.
    ///
    /// See [Function](crate::bitcode::function::Function) and
    /// [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
    pub functions: Vec<function::FunctionRef>,
    /// List of functions including plain declarations.
    ///
    /// See [Function](crate::bitcode::function::Function) and
    pub declared_functions: Vec<function::FunctionRef>,
    /// Instruction sequence.
    pub instructions: Vec<instruction::InstructionRef>,
    /// List of constants.
    pub constants: Vec<constant::ConstantRef>,
    /// Metadata Table.
    ///
    /// See [Metadata](crate::bitcode::metadata::Metadata).
    pub metadata: Vec<metadata::MetadataRef>,
    /// Named Metadata Table.
    ///
    /// See [Metadata](crate::bitcode::metadata::Metadata).
    pub named_metadata: BTreeMap<String, metadata::MetadataRef>,
    /// Shallow copy of [`Metadata`](metadata::Metadata) indexed by
    /// [`MetadataID`](metadata::Metadata).
    pub(crate) metadata_by_id: BTreeMap<metadata::MetadataID, metadata::MetadataRef>,
    /// Comdat Entries.
    ///
    /// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
    pub comdats: Vec<comdat::ComdatRef>,
}

impl Bitcode {
    /// Get [`Metadata`](metadata::Metadata) by associated [`MetadataID`](metadata::MetadataID).
    pub fn get_metadata_by_id(&self, id: metadata::MetadataID) -> metadata::MetadataRef {
        self.metadata_by_id.get(&id).unwrap().clone()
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

        /* Dump Metadata */
        for metadata in self.metadata.iter() {
            metadata.dump_ir(writer);
        }
    }
}
