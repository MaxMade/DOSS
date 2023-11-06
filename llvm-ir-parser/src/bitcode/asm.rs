//! Module-level assembler statements

use alloc::string::String;
use core::fmt;

use crate::internal_bitcode::bitcode::DumpIR;

/// Module-level assembler statements
#[derive(Debug, Clone)]
pub struct Asm {
    /// Inline Assembly snippet.
    pub assembler: String,
}

impl Asm {
    /// Create a new module-level assembly code.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::asm::Asm;
    ///
    /// let asm = Asm::new(".text".to_string());
    /// assert!(asm.to_string() == "module asm \".text\"");
    /// ```
    pub fn new(assembler: String) -> Self {
        Self { assembler }
    }
}

impl fmt::Display for Asm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "module asm \"{}\"", self.assembler)
    }
}

impl DumpIR for Asm {
    fn dump_ir(&self, writer: &mut dyn fmt::Write) {
        write!(writer, "{}", self).unwrap();
    }
}
