//! x86_64 Assembler to produce GNU `as` output

extern crate std;

use std::fs::File;
use std::io::Error;
use std::io::Write;

use crate::assembly::function::Function;
use crate::assembly::global_variable::GlobalVariable;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::operand::Operand;
use crate::compiler::compiler::Compiler;

/// x86_64 Assembler to produce GNU `as` output
pub struct GNUAssembler {
    file: File,
}

impl GNUAssembler {
    /// Create new [`GNUAssembler`].
    pub const fn new(file: File) -> Self {
        Self { file }
    }

    fn output_operand(&mut self, operand: &Operand) -> Result<(), Error> {
        match operand {
            crate::assembly::operand::Operand::Immediate(immediate) => match immediate {
                crate::assembly::operand::Immediate::Immediate8(immediate) => {
                    writeln!(self.file, ".byte {}", immediate)?;
                }
                crate::assembly::operand::Immediate::Immediate16(immediate) => {
                    writeln!(self.file, ".value {}", immediate)?;
                }
                crate::assembly::operand::Immediate::Immediate32(immediate) => {
                    writeln!(self.file, ".long {}", immediate)?;
                }
                crate::assembly::operand::Immediate::Immediate64(immediate) => {
                    writeln!(self.file, ".quad {}", immediate)?;
                }
            },
            crate::assembly::operand::Operand::Memory(memory) => {
                match (&memory.symbol, &memory.displacement) {
                    (Some(symbol), Some(displacement)) => {
                        let displacement: i64 = (*displacement).try_into().unwrap();
                        writeln!(self.file, ".quad {}{:+}", symbol.identifier(), displacement)?;
                    }
                    (Some(symbol), None) => {
                        writeln!(self.file, ".quad {}", symbol)?;
                    }
                    _ => todo!(),
                };
            }
            crate::assembly::operand::Operand::Symbol(symbol) => {
                writeln!(self.file, ".quad {}", symbol.identifier())?;
            }
            crate::assembly::operand::Operand::String(string) => {
                write!(self.file, ".byte ")?;
                let len = string.len();
                assert!(len != 0);
                let mut characters = string.iter().peekable();
                while let Some(character) = characters.next() {
                    write!(self.file, "0x{:02x}", character)?;
                    if characters.peek().is_some() {
                        write!(self.file, ", ")?;
                    }
                }

                write!(self.file, " // \"")?;

                for value in string {
                    if value.is_ascii_alphanumeric() {
                        write!(self.file, "{}", *value as char)?;
                    } else {
                        write!(self.file, "\\{:02x}", value)?;
                    }
                }

                writeln!(self.file, "\"")?;
                writeln!(self.file, "")?;
            }
            crate::assembly::operand::Operand::Null(size) => {
                if *size > 0 {
                    writeln!(self.file, ".zero {}", size)?;
                }
            }
            crate::assembly::operand::Operand::Blob(operands) => {
                for operand in operands {
                    self.output_operand(operand)?;
                }
            }
            _ => panic!("Expected immediate, memory, or symbol as initializer of global variable"),
        }

        Ok(())
    }

    /// Process all registered [`GlobalVariable`s](crate::assembly::global_variable::GlobalVariable).
    pub fn process_global_variable(
        &mut self,
        compiler: &Compiler,
        global_var: &GlobalVariable,
    ) -> Result<(), Error> {
        let symbol = compiler.symbols.get_by_id(global_var.id());

        writeln!(self.file, "")?;

        // Adjust visibility
        if symbol.global() {
            writeln!(self.file, ".global {}", symbol.identifier())?;
        }

        // Check if symbol belongs to .rodata
        if symbol.constant() {
            writeln!(self.file, ".section .rodata")?;
            writeln!(self.file, ".align {}", symbol.alignment())?;
            writeln!(self.file, "{}:", symbol.identifier())?;
            return self.output_operand(global_var.initializer());
        }

        // Check if symbol belongs to .bss
        if matches!(global_var.initializer(), Operand::Null(_)) {
            writeln!(self.file, ".section .bss")?;
            writeln!(self.file, ".align {}", symbol.alignment())?;
            writeln!(self.file, "{}:", symbol.identifier())?;
            return self.output_operand(global_var.initializer());
        }

        // Symbol must belong to .data
        writeln!(self.file, ".section .data")?;
        writeln!(self.file, ".align {}", symbol.alignment())?;
        writeln!(self.file, "{}:", symbol.identifier())?;
        self.output_operand(global_var.initializer())
    }

    /// Process [`Function`].
    pub fn process_function(&mut self, function: &Function) -> Result<(), Error> {
        let symbol = function.symbol();

        if symbol.global() {
            writeln!(self.file, ".global {}", symbol.identifier())?;
        }

        writeln!(self.file, ".section .text")?;

        // Dump debug locations
        if let Some(debug_info) = function.get_debug_info() {
            for (file_name, file_no) in debug_info.files() {
                writeln!(self.file, ".file {} \"{}\"", file_no, file_name)?;
            }
        }

        if let Some(debug_loc) = function.get_debug_loc() {
            writeln!(self.file, "{}", debug_loc)?;
        }
        writeln!(self.file, "{}:", function.identifier())?;

        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                match instruction {
                    Instruction::Label(_) => {
                        writeln!(self.file, "  {}:", instruction)?;
                    }
                    instruction => {
                        if let Some(debug_loc) = instruction.get_debug_loc() {
                            writeln!(self.file, "    {}", debug_loc)?;
                        }
                        writeln!(self.file, "    {}", instruction)?;
                    }
                }
            }
        }

        writeln!(self.file, "")?;

        Ok(())
    }
}
