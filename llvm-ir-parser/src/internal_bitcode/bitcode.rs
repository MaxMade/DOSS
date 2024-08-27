//! (Internal) Abstraction of LLVM bitcode.

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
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
use crate::internal_bitcode::instructions::instruction;

use crate::internal_bitcode::health_check::CheckHealth;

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

impl CheckHealth for Bitcode {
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
                    ty::Type::__UNINITIALIZED => {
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
