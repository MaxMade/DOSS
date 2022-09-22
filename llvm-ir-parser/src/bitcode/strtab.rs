use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::record;
use crate::error;

#[derive(Debug)]
pub struct Strtab {
    pub value: String,
}

impl Display for Strtab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"{}\"", self.value)
    }
}

impl TryFrom<record::Record> for Strtab {
    type Error = error::JitError;

    fn try_from(record: record::Record) -> Result<Self, Self::Error> {
        match record {
            record::Record::AbbreviatedRecord(record) => Self::try_from(record),
            record::Record::UnabbreviatedRecord(record) => Self::try_from(record),
        }
    }
}

impl TryFrom<record::AbbreviatedRecord> for Strtab {
    type Error = error::JitError;

    fn try_from(record: record::AbbreviatedRecord) -> Result<Self, Self::Error> {
        todo!("TODO: Implement Strtab::try_from({})", record);
    }
}

impl TryFrom<record::UnabbreviatedRecord> for Strtab {
    type Error = error::JitError;

    fn try_from(record: record::UnabbreviatedRecord) -> Result<Self, Self::Error> {
        let mut strtab = String::new();
        for character in record.operands.iter() {
            let chararcter = char::from_u32(*character as u32).unwrap_or('�');
            strtab.push(chararcter);
        }

        Ok(Self { value: strtab })
    }
}
