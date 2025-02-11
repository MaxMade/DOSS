//! Transformation pass to generation GNU assembly file

extern crate std;

use std::fs::File;
use std::io::Write;
use std::sync::Mutex;

use alloc::sync::Arc;

use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::operand::Operand;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerFnState;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct AssemblyPass {
    file: Arc<Mutex<File>>,
}

impl AssemblyPass {
    /// Generate a new [`AssemblyPass`] instance.
    pub fn new(file: Arc<Mutex<File>>) -> Self {
        Self { file }
    }

    /// Output global variables to GNU assembly file
    pub fn output_global_variables(
        compiler: &Compiler,
        file: Arc<Mutex<File>>,
    ) -> Result<(), PassError> {
        let mut guard = file.lock().unwrap();
        let file = &mut *guard;
        for symbol in compiler.symbols.iter() {
            // Skip all non global variables
            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Skip all external global variables
            if symbol.external() {
                continue;
            }

            let global_var = compiler
                .assembly_gloabl_variables
                .get(&symbol.id())
                .unwrap();

            // Adjust visibility
            if symbol.global() {
                writeln!(file, ".global {}", symbol.identifier())
                    .map_err(|err| PassError::IO(err))?;
            }

            // Check if symbol belongs to .rodata
            if symbol.constant() {
                writeln!(file, ".section .rodata").map_err(|err| PassError::IO(err))?;
                writeln!(file, ".align {}", symbol.alignment())
                    .map_err(|err| PassError::IO(err))?;
                writeln!(file, "{}:", symbol.identifier()).map_err(|err| PassError::IO(err))?;
                Self::output_operand(compiler, file, global_var.initializer())?;
                continue;
            }

            // Check if symbol belongs to .bss
            if matches!(global_var.initializer(), Operand::Null(_)) {
                writeln!(file, ".section .bss").map_err(|err| PassError::IO(err))?;
                writeln!(file, ".align {}", symbol.alignment())
                    .map_err(|err| PassError::IO(err))?;
                writeln!(file, "{}:", symbol.identifier()).map_err(|err| PassError::IO(err))?;
                Self::output_operand(compiler, file, global_var.initializer())?;
                continue;
            }

            // Symbol must belong to .data
            writeln!(file, ".section .data").map_err(|err| PassError::IO(err))?;
            writeln!(file, ".align {}", symbol.alignment()).map_err(|err| PassError::IO(err))?;
            writeln!(file, "{}:", symbol.identifier()).map_err(|err| PassError::IO(err))?;
            Self::output_operand(compiler, file, global_var.initializer())?;
            continue;
        }

        Ok(())
    }

    fn output_operand(
        compiler: &Compiler,
        file: &mut File,
        operand: &Operand,
    ) -> Result<(), PassError> {
        match operand {
            crate::assembly::operand::Operand::Immediate(immediate) => match immediate {
                crate::assembly::operand::Immediate::Immediate8(immediate) => {
                    writeln!(file, ".byte {}", immediate).map_err(|err| PassError::IO(err))?;
                }
                crate::assembly::operand::Immediate::Immediate16(immediate) => {
                    writeln!(file, ".value {}", immediate).map_err(|err| PassError::IO(err))?;
                }
                crate::assembly::operand::Immediate::Immediate32(immediate) => {
                    writeln!(file, ".long {}", immediate).map_err(|err| PassError::IO(err))?;
                }
                crate::assembly::operand::Immediate::Immediate64(immediate) => {
                    writeln!(file, ".quad {}", immediate).map_err(|err| PassError::IO(err))?;
                }
            },
            crate::assembly::operand::Operand::Memory(memory) => {
                match (&memory.symbol, &memory.displacement) {
                    (Some(symbol), Some(displacement)) => {
                        let displacement: i64 = (*displacement).try_into().unwrap();
                        writeln!(file, ".quad {}{:+}", symbol.identifier(), displacement)
                            .map_err(|err| PassError::IO(err))?;
                    }
                    (Some(symbol), None) => {
                        writeln!(file, ".quad {}", symbol).map_err(|err| PassError::IO(err))?;
                    }
                    _ => todo!(),
                };
            }
            crate::assembly::operand::Operand::Symbol(symbol) => {
                writeln!(file, ".quad {}", symbol.identifier())
                    .map_err(|err| PassError::IO(err))?;
            }
            crate::assembly::operand::Operand::String(string) => {
                write!(file, ".byte ").map_err(|err| PassError::IO(err))?;
                let len = string.len();
                assert!(len != 0);
                let mut characters = string.iter().peekable();
                while let Some(character) = characters.next() {
                    write!(file, "0x{:02x}", character).map_err(|err| PassError::IO(err))?;
                    if characters.peek().is_some() {
                        write!(file, ", ").map_err(|err| PassError::IO(err))?;
                    }
                }

                write!(file, " // \"").map_err(|err| PassError::IO(err))?;

                for value in string {
                    if value.is_ascii_alphanumeric() {
                        write!(file, "{}", *value as char).map_err(|err| PassError::IO(err))?;
                    } else {
                        write!(file, "\\{:02x}", value).map_err(|err| PassError::IO(err))?;
                    }
                }

                writeln!(file, "\"").map_err(|err| PassError::IO(err))?;
                writeln!(file, "").map_err(|err| PassError::IO(err))?;
            }
            crate::assembly::operand::Operand::Null(size) => {
                if *size > 0 {
                    writeln!(file, ".zero {}", size).map_err(|err| PassError::IO(err))?;
                }
            }
            crate::assembly::operand::Operand::Blob(operands) => {
                for operand in operands {
                    Self::output_operand(compiler, file, operand)?;
                }
            }
            _ => panic!("Expected immediate, memory, or symbol as initializer of global variable"),
        }

        Ok(())
    }
}

impl Pass for AssemblyPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Assembly]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CodeGeneration]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CFG]
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerFnState,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);
        let function = compiler_state.assembly_function();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::Assembly,
            function.identifier()
        );

        let mut file = self.file.lock().unwrap();

        // Adjust visibility
        if symbol.global() {
            writeln!(file, ".global {}", symbol.identifier()).map_err(|err| PassError::IO(err))?;
        }

        writeln!(file, ".section .text").map_err(|err| PassError::IO(err))?;

        // Dump debug locations
        if let Some(debug_info) = function.get_debug_info() {
            for (file_name, file_no) in debug_info.files() {
                writeln!(file, ".file {} \"{}\"", file_no, file_name)
                    .map_err(|err| PassError::IO(err))?;
            }
        }

        if let Some(debug_loc) = function.get_debug_loc() {
            writeln!(file, "{}", debug_loc).map_err(|err| PassError::IO(err))?;
        }
        writeln!(file, "{}:", function.identifier()).map_err(|err| PassError::IO(err))?;

        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                match instruction {
                    Instruction::Label(_) => {
                        writeln!(file, "  {}:", instruction).map_err(|err| PassError::IO(err))?;
                    }
                    instruction => {
                        if let Some(debug_loc) = instruction.get_debug_loc() {
                            writeln!(file, "    {}", debug_loc)
                                .map_err(|err| PassError::IO(err))?;
                        }
                        writeln!(file, "    {}", instruction).map_err(|err| PassError::IO(err))?;
                    }
                }
            }
        }

        writeln!(file, "").unwrap();

        Ok(target)
    }
}
