//! Section name.

use alloc::string::String;
use alloc::string::ToString;
use core::fmt;
use core::marker::PhantomData;

use crate::internal_bitcode::bitcode::DumpIR;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference::InternalReference;
use crate::parser::bitcode_reader;

/// Section name.
#[derive(Debug, Clone)]
pub struct SectionName {
    name: String,
}

impl SectionName {
    /// Create a new section name.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::blocks::section_name::SectionName;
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

impl<'a> ProcessRecord<SectionName> for bitcode_reader::BitcodeReader<'a> {
    fn process_unabbrev_record(
        &mut self,
        record: crate::internal_bitcode::record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<SectionName>, crate::error::ParserError> {
        /* Try to parse assembler string */
        let assembler =
            String::from_utf8(record.operands.iter().map(|c| *c as u8).collect()).unwrap();

        let section_name = SectionNameRef::new(SectionName::new(assembler.to_string()));
        log::info!("{}", section_name);
        self.section_names.push(section_name);

        return Ok(PhantomData::default());
    }
}

impl DumpIR for SectionName {
    fn dump_ir(&self, writer: &mut dyn fmt::Write) {
        write!(writer, "{}", self).unwrap();
    }
}

/// Mutable-shared section name referene.
pub type SectionNameRef = InternalReference<SectionName>;
