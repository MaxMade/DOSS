//! Section name.

use alloc::string::String;
use core::fmt;

use crate::bitcode::reference;
use crate::internal_bitcode::bitcode::DumpIR;

/// Section name.
#[derive(Debug, Clone)]
pub struct SectionName {
    /// Name of the section.
    pub name: String,
}

impl SectionName {
    /// Create a new section name.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::section_name::SectionName;
    ///
    /// let asm = SectionName::new(".text".to_string());
    /// ```
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

impl fmt::Display for SectionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl DumpIR for SectionName {
    fn dump_ir(&self, writer: &mut dyn fmt::Write) {
        write!(writer, "{}", self).unwrap();
    }
}

/// Mutable-shared section name referene.
pub type SectionNameRef = reference::Reference<SectionName>;
