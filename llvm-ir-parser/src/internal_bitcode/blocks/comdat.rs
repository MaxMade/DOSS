//! (Internal) Comdat Entry

use core::fmt::Display;

use alloc::string::String;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::{record, reference};
use crate::parser::bitcode_reader;
use crate::parser::codes::comdat_selection_kind_code;

/// Comdat Entry
///
/// Comdat IR provides access to object file COMDAT/section group functionality which represents interrelated sections.
///
/// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
#[derive(Debug, PartialEq, Eq)]
pub struct Comdat {
    /// **Internal** offset within string table.
    pub(crate) strtab_offset: usize,
    /// **Internal** size within string table.
    pub(crate) strtab_size: usize,

    /// Name of comdat.
    pub name: String,
    /// Selection kind.
    pub kind: comdat_selection_kind_code::ComdatSelectionKindCode,
}

impl Comdat {
    /// Set name of `Comdat`.
    ///
    /// * `name`: Target name
    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

impl Display for Comdat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "${} = comdat {}", self.name, self.kind)
    }
}

impl<'a> ProcessRecord<Comdat> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated record within `MODULE` block.
    ///
    /// * `record`: Unabbreviated record
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Comdat>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse strtab_offset */
        let strtab_offset = match record.operands.get(0) {
            Some(strtab_offset) => *strtab_offset,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table offset of comdat entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse strtab_size */
        let strtab_size = match record.operands.get(1) {
            Some(strtab_size) => *strtab_size,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table size of comdat entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse selection_kind */
        let selection_kind = match record.operands.get(2) {
            Some(selection_kind) => *selection_kind,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read selection kind of comdat entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let selection_kind =
            match comdat_selection_kind_code::ComdatSelectionKindCode::try_from(selection_kind) {
                Ok(selection_kind) => selection_kind,
                Err(error) => {
                    log::error!("Unable to parse selection kind of comdat entry: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        let comdat = Comdat {
            strtab_offset,
            strtab_size,
            name: String::new(),
            kind: selection_kind,
        };
        log::debug!("{}", comdat);

        let comdat = ComdatInternalRef::new(comdat);
        bitcode.comdats.push(comdat);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}

/// Type alias for shared (mutable) comdat references.
pub type ComdatInternalRef = reference::InternalReference<Comdat>;
