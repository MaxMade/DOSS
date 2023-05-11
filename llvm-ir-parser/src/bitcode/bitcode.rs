use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt;

use crate::bitcode::blocks::comdat;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::blocks::metadata;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::instructions::instruction;
use crate::error;

use crate::bitcode::health_check::CheckHealth;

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
    // TODO: Add documentation for Bitcode::vstoffset.
    pub vstoffset: Option<usize>,
    /// Type table.
    ///
    /// See [TypeCode](crate::parser::codes::type_code::TypeCode) and [TYPE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#type-block-contents).
    pub types: Vec<ty::TypeRef>,
    /// List of global variables.
    ///
    /// See [GlobalVariable](crate::bitcode::blocks::global_variable::GlobalVariable) and
    /// [MODULE_CODE_GLOBALVAR Record](https://www.llvm.org/docs/BitCodeFormat.html#id43).
    pub global_variables: Vec<global_variable::GlobalVariableRef>,
    /// List of functions.
    ///
    /// See [Function](crate::bitcode::blocks::function::Function) and
    /// [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
    pub functions: Vec<function::FunctionRef>,
    /// List of functions including plain declarations.
    ///
    /// See [Function](crate::bitcode::blocks::function::Function) and
    pub declared_functions: Vec<function::FunctionRef>,
    /// Instruction sequence.
    pub instructions: Vec<instruction::InstructionRef>,
    /// Metadata Table.
    ///
    /// See [Metadata](crate::bitcode::blocks::metadata::Metadata).
    pub metadata: Vec<metadata::MetadataRef>,
    /// Named Metadata Table.
    ///
    /// See [Metadata](crate::bitcode::blocks::metadata::Metadata).
    pub named_metadata: BTreeMap<String, metadata::MetadataRef>,
    /// Comdat Entries.
    ///
    /// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
    pub comdats: Vec<comdat::ComdatRef>,
}

impl Bitcode {
    /// Dump parsed LLVM IR
    ///
    /// * `bitreader`: Bitstream reader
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
    pub fn dump_ir(&self, writer: &mut dyn fmt::Write) {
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

        /* Dump Struct Definitions */
        for struct_ty in self.types.iter() {
            if let ty::Type::Struct {
                name,
                packed: _,
                tys,
            } = &*struct_ty.as_ref()
            {
                if let Some(name) = name {
                    writeln!(
                        writer,
                        "%{} = type {{ {} }}",
                        name,
                        tys.iter()
                            .map(|e| e.to_string())
                            .collect::<Vec<String>>()
                            .join(", ")
                    )
                    .unwrap();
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
            let ty = global_variable.explicit_ty.clone();

            write!(writer, "{} =", global_variable).unwrap();

            if !global_variable.constant {
                /* XXX */
                if global_variable.initializer.is_none() {
                    write!(writer, " {}", global_variable.linkage).unwrap();
                }

                if let Some(preemption_specifier) = &global_variable.preemption_specifier {
                    write!(writer, " {}", preemption_specifier).unwrap();
                }

                write!(writer, " global").unwrap();
            } else {
                /* XXX */
                if global_variable.initializer.is_none() {
                    write!(writer, " {}", global_variable.linkage).unwrap();
                }

                write!(writer, " constant").unwrap();
            }

            if let Some(initializer) = &global_variable.initializer {
                write!(writer, " {} {}", ty, initializer).unwrap();
            } else {
                write!(writer, " {}", ty).unwrap();
            }

            write!(
                writer,
                ", align {}\n",
                usize::max(global_variable.alignment, ty.as_ref().alignment())
            )
            .unwrap();
        }

        writer.write_char('\n').unwrap();

        /* Dump Functions */
        for function in self.declared_functions.iter().map(|e| e.as_ref()) {
            /* Dump Function Attributes */
            let attributes: Vec<String> =
                function.attributes.iter().map(|e| e.to_string()).collect();
            writer
                .write_fmt(format_args!("; Function Attrs: {}", attributes.join(", ")))
                .unwrap();

            writer.write_char('\n').unwrap();

            /* Dump Function Signature */
            let parameters: Vec<String> = function
                .parameters
                .iter()
                .map(|e| {
                    let e = e.as_ref();
                    let parameter_attributes: Vec<String> =
                        e.attributes.iter().map(|e| e.clone().to_string()).collect();
                    alloc::fmt::format(core::format_args!(
                        "{} {} {}",
                        e.ty,
                        parameter_attributes.join(" "),
                        e
                    ))
                })
                .collect();

            if function.prototype {
                writer.write_str("declare ").unwrap();
            } else {
                writer.write_str("define ").unwrap();
            }
            writer
                .write_fmt(format_args!(
                    "{} {} {}({}",
                    function.preemption_specifier,
                    function.ret_ty,
                    function,
                    parameters.join(", ")
                ))
                .unwrap();

            if function.variadic {
                if function.parameters.len() > 0 {
                    writer.write_str(", ").unwrap();
                }
                writer.write_str("...").unwrap();
            }

            writer.write_char(')').unwrap();

            /* Dump IR Code (if possible) */
            if function.prototype {
                writer.write_str(";\n").unwrap();
            } else {
                writer.write_str(" {\n").unwrap();
                for basic_block in function.basic_blocks.iter() {
                    match basic_block.as_ref().get_id() {
                        0 => { /* Nothing to do here */ }
                        x => {
                            writer.write_fmt(format_args!("  {}:\n", x)).unwrap();
                        }
                    }
                    for instruction in basic_block.as_ref().instructions.iter().map(|e| e.as_ref())
                    {
                        writer
                            .write_fmt(format_args!("    {}\n", instruction))
                            .unwrap();
                    }
                }
                writer.write_str("}\n").unwrap();
            }

            writer.write_char('\n').unwrap();
        }
    }

    /// Add function to bitcode module.
    ///
    /// * `func`: Function reference.
    pub fn add_function(&mut self, func: function::FunctionRef) -> Result<(), error::ParserError> {
        /* Check if function already exists */
        if self
            .declared_functions
            .iter()
            .find(|f| f.as_ref().identifier == func.as_ref().identifier)
            .is_some()
        {
            return Err(error::ParserError::InvalidIdentifier);
        }

        /* Add to list of functions */
        self.functions.push(func.clone());
        self.declared_functions.push(func.clone());

        /* Update list of instructions */
        let mut pc = self.instructions.len();

        for instruction in func.as_ref().instructions.iter() {
            /* Update program counter */
            match &mut *instruction.as_mut() {
                instruction::Instruction::Alloca(instruction) => instruction.pc = pc,
                instruction::Instruction::Store(instruction) => instruction.pc = pc,
                instruction::Instruction::Load(instruction) => instruction.pc = pc,
                instruction::Instruction::Ret(instruction) => instruction.pc = pc,
                instruction::Instruction::Call(instruction) => instruction.pc = pc,
                instruction::Instruction::DebugLoc(instruction) => instruction.pc = pc,
                instruction::Instruction::ICmp(instruction) => instruction.pc = pc,
                instruction::Instruction::Br(instruction) => instruction.pc = pc,
                instruction::Instruction::BinOp(instruction) => instruction.pc = pc,
                instruction::Instruction::CastOp(instruction) => instruction.pc = pc,
                instruction::Instruction::Gep(instruction) => instruction.pc = pc,
                instruction::Instruction::Phi(instruction) => instruction.pc = pc,
                instruction::Instruction::Switch(instruction) => instruction.pc = pc,
                instruction::Instruction::Unreachable(instruction) => instruction.pc = pc,
                instruction::Instruction::Select(instruction) => instruction.pc = pc,
                instruction::Instruction::ExtractValue(instruction) => instruction.pc = pc,
                instruction::Instruction::CompareExchange(instruction) => instruction.pc = pc,
                instruction::Instruction::AtomicRMW(instruction) => instruction.pc = pc,
            }
            pc += 1;

            /* Add instruction to list of instructions */
            self.instructions.push(instruction.clone());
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
