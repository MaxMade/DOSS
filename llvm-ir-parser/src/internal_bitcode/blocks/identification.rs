//! `Identification` information (Producer and Epoch).

use alloc::string::String;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// `Identification` Marker
#[derive(Debug)]
pub enum Identification {}

impl<'a> ProcessRecord<Identification> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `Identification` record
    ///
    /// The `Identification` block contains information on the bitcode versioning. Hereby, the
    /// `procducer` and `epoch` records may be found which will be saved within the `Bitcode`
    /// structure.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [InvalidAttributeCode ](crate::error::ParserError::InvalidAttributeCode)
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Identification>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Sanity check: Abbreviated record must have two operands */
        if record.values.len() != 2 {
            let error = error::ParserError::InvalidRecordOperandNumber;
            log::error!(
                "Unable to parse {} as identification entry: {}",
                record,
                error
            );
            self.bitcode = Some(bitcode);
            return Err(error);
        }

        /* Parse record code */
        let code = match record.values[0] {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to parse {} as identification entry: {}",
                    record,
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let code = match codes::identification_code::IdentificationCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of identification entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            /* Process record as producer entry */
            codes::identification_code::IdentificationCode::String => {
                match &record.values[1] {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => {
                        let mut string = String::new();
                        for value in values {
                            match value {
                                record::AbbreviatedRecordOperand::Char6Operand { value } => {
                                    string.push(*value);
                                }
                                _ => {
                                    let error = error::ParserError::InvalidRecordOperandType;
                                    log::error!("Unable to parse value of identification procducer entry: {}", error);
                                    self.bitcode = Some(bitcode);
                                    return Err(error);
                                }
                            };
                        }

                        log::debug!("Producer: {}", string);
                        bitcode.producer = string;
                        self.bitcode = Some(bitcode);
                        return Ok(PhantomData::default());
                    }

                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse value of identification procducer entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
            }

            /* Process record as epoch entry */
            codes::identification_code::IdentificationCode::Epoch => match record.values[1] {
                record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                    log::debug!("Epoch: {}", value);
                    bitcode.epoch = Some(value);
                    self.bitcode = Some(bitcode);
                    return Ok(PhantomData::default());
                }
                _ => {
                    let error = error::ParserError::InvalidRecordOperandType;
                    log::error!(
                        "Unable to parse value of identification epoch entry: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            },
        }
    }
}
