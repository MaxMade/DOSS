//! Module-level assembler statements

use alloc::string::String;
use alloc::string::ToString;
use core::fmt;
use core::marker::PhantomData;

use crate::internal_bitcode::bitcode::DumpIR;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

/// Module-level assembler statements
#[derive(Debug, Clone)]
pub struct Asm {
    assembler: String,
}

impl Asm {
    /// Create a new function.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::blocks::asm::Asm;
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

impl<'a> ProcessRecord<Asm> for bitcode_reader::BitcodeReader<'a> {
    fn process_unabbrev_record(
        &mut self,
        record: crate::internal_bitcode::record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Asm>, crate::error::ParserError> {
        /* Try to parse assembler string */
        let assembler =
            String::from_utf8(record.operands.iter().map(|c| *c as u8).collect()).unwrap();

        for assembler in assembler.lines() {
            let asm = Asm::new(assembler.to_string());
            log::info!("{}", asm);
            self.assembler.push(asm);
        }

        return Ok(PhantomData::default());
    }
}

impl DumpIR for Asm {
    fn dump_ir(&self, writer: &mut dyn fmt::Write) {
        write!(writer, "{}", self).unwrap();
    }
}
