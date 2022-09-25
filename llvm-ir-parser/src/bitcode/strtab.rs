use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

#[derive(Debug)]
pub enum Strtab {}

impl ProcessRecord<Strtab> for bitcode::Bitcode {
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Strtab>, error::JitError> {
        let mut entry = String::new();
        for character in record.operands.iter() {
            let chararcter = char::from_u32(*character as u32).unwrap_or('�');
            entry.push(chararcter);
        }
        log::info!("\"{}\"", entry.trim());

        self.strtab.push(entry);
        return Ok(PhantomData::default());
    }
}
