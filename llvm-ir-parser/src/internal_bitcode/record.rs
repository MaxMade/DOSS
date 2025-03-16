//! Abstraction of a record within blocks of the LLVM 15 bitcode.

use alloc::vec::Vec;
use core::any::type_name;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode;
use crate::parser;

use super::bitcode::Bitcode;

/// Abbreviated Record.
///
/// An abbreviated record is an abbreviation ID followed by a set of fields that are encoded according to a [AbbreviationDefinition](crate::internal_bitcode::abbreviation_definition::AbbreviationDefinition).
/// The associated code is encoded as its first value.
/// Encoding: `[<abbrevid>, fields...]`.
///
/// See [Abbreviated Record Encoding](https://www.llvm.org/docs/BitCodeFormat.html#abbreviated-record-encoding).
#[derive(Debug, Clone)]
pub struct AbbreviatedRecord {
    /// List of abbreviated record operands.
    pub values: Vec<AbbreviatedRecordOperand>,
}

impl Display for AbbreviatedRecord {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "AbbreviatedRecord([")?;
        let values_len = self.values.len();
        for (i, value) in self.values.iter().enumerate() {
            write!(f, "{}", value)?;
            if i < values_len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "])")
    }
}

impl AbbreviatedRecord {
    /// Parse abbreviated record.
    ///
    /// Try to read record according to the provided abbreviation definition.
    ///
    /// * `defintion`: Abbreviation definition
    /// * `bitreader`: Bitstream reader
    pub(crate) fn parse(
        defintion: &internal_bitcode::abbreviation_definition::AbbreviationDefinition,
        bitreader: &mut parser::bit_reader::BitReader,
    ) -> Result<Self, error::ParserError> {
        let mut values = Vec::new();

        let mut i = 0;
        while i < defintion.operands.len() {
            let operand = &defintion.operands[i];
            match operand {
                internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::LiteralOperand(_) => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse literal operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::FixedEncodedOperand(_) => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse fixed-width operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::VariableEncodedOperand(_) => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse variable-width operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::ArrayEncodedOperand => {
                    /* Try to read length (as the first array entry) */
                    let length = match bitreader.get_variable_width_integer(6) {
                        Ok(length) => length,
                        Err(error) => {
                            log::error!("Unable to read length of array abbreviated record operand: {}", error);
                            return Err(error)
                        }
                    };

                    /* Try to get array type */
                    i += 1;
                    let next_operand = match defintion.operands.get(i) {
                        Some(next_operand) => next_operand,
                        None => {
                            let error = error::ParserError::InvalidAbbrevationDefinitionOperand;
                            log::error!("Missing array abbreviated record operand type: {}", error);
                            return Err(error);
                        }
                    };

                    /* Sanity check of next_operand */
                    match next_operand {
                        internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::FixedEncodedOperand(_)
                            | internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::VariableEncodedOperand(_)
                            | internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::Char6EncodedOperand => { /* Nothing to do here */ }
                        _ => {
                            let error = error::ParserError::InvalidAbbrevationDefinitionOperand;
                            log::error!("Invalid array abbreviated record operand type: {}", error);
                            return Err(error);
                        }
                    }


                    let mut elements = Vec::with_capacity(length);
                    for _i in 0..length {
                        let element = match AbbreviatedRecordOperand::parse(next_operand, bitreader) {
                            Ok(element) => element,
                            Err(error) => {
                                log::error!("Unable to parse array element within abbreviated record: {}", error);
                                return Err(error);
                            }
                        };

                        elements.push(element);
                    }

                    values.push(AbbreviatedRecordOperand::ArrayOperand { values: elements });
                }

                internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::Char6EncodedOperand => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse char6 operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::BlobEncodedOperand => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse blob operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
            }

            i += 1;
        }

        return Ok(Self { values });
    }
}

/// Operand of abbreviated record.
///
/// An abbreviation definition consists of the DEFINE_ABBREV followed by a VBR that specifies the number of abbrev operands, then the abbrev operands themselves.
/// Abbreviation operands come in three basic forms:
/// 1. Literal operands
/// 2. Encoded info without data
/// 3. Encoded info with extra data
/// Hereby, the encoded info can be further categorized by its ID:
/// 1. Fixed-Width
/// 2. Variable-Width
/// 3. Array
/// 4. Char6
/// 5. Blob
///
/// See [DEFINE_ABBREV Encoding](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
#[derive(Debug, Clone)]
pub enum AbbreviatedRecordOperand {
    /// The `LiteralOperand` specifies a single value.
    LiteralOperand {
        /// Underlying value.
        value: usize,
    },
    /// The `FixedWidthOperand` specifies a fixed-width integer value.
    FixedWidthOperand {
        /// Underlying value.
        value: usize,
    },
    /// The `VariableWidthOperand` specifies a variable-width integer value.
    VariableWidthOperand {
        /// Underlying value.
        value: usize,
    },
    /// The `ArrayOperand` specifies an array of values. The type of each element is indicate by the
    /// its following operand.
    ArrayOperand {
        /// Underlying value.
        values: Vec<AbbreviatedRecordOperand>,
    },
    /// The `Char6Operand` specifies an `Char6` encoded value.
    Char6Operand {
        /// Underlying value.
        value: char,
    },
    /// The `BlobOperand` specifies an arbitrary object consisting of an array of bytes.
    BlobOperand {
        /// Underlying value.
        values: Vec<usize>,
    },
}

impl Display for AbbreviatedRecordOperand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::LiteralOperand { value } => {
                write!(f, "LiteralOperand({})", value)
            }
            Self::FixedWidthOperand { value } => {
                write!(f, "FixedWidthOperand({})", value)
            }
            Self::VariableWidthOperand { value } => {
                write!(f, "VariableWidthOperand({})", value)
            }
            Self::ArrayOperand { values } => {
                write!(f, "ArrayOperand([")?;
                let values_len = values.len();
                for (i, value) in values.iter().enumerate() {
                    write!(f, "{}", value)?;
                    if i < values_len - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "])")
            }
            Self::Char6Operand { value } => {
                write!(f, "Char6Operand({})", value)
            }
            Self::BlobOperand { values } => {
                write!(f, "BlobOperand([")?;
                let values_len = values.len();
                for (i, value) in values.iter().enumerate() {
                    write!(f, "{:02x}", value)?;
                    if i < values_len - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "])")
            }
        }
    }
}

impl AbbreviatedRecordOperand {
    /// Return the corresponding `AbbreviatedRecordOperand` for the provided
    /// `AbbreviationDefinitionOperand`.
    ///
    /// * `operand`: Operand of the abbreviation definition.
    /// * `bitreader`: Bitstream reader.
    pub(crate) fn parse(
        operand: &internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand,
        bitreader: &mut parser::bit_reader::BitReader,
    ) -> Result<Self, error::ParserError> {
        match operand {
            internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::LiteralOperand(value) => {
                return Ok(Self::LiteralOperand { value: *value });
            }

            internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::FixedEncodedOperand(width) => {
                /* Try to read fixed-width abbreviated record operand */
                let value = match bitreader.get_fixed_width_integer(*width) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to read fixed-width abbreviated record operand: {}", error);
                        return Err(error);
                    }
                };

                return Ok(Self::FixedWidthOperand { value });
            }

            internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::VariableEncodedOperand(width) => {
                /* Try to read variable-width abbreviated record operand */
                let value = match bitreader.get_variable_width_integer(*width) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to read variable-width abbreviated record operand: {}", error);
                        return Err(error);
                    }
                };

                return Ok(Self::VariableWidthOperand { value });
            }

            internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::ArrayEncodedOperand => {
                panic!("AbbreviatedRecordOperand::parse(...) must *not* be invoked with ArrayEncodedOperand");
            }

            internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::Char6EncodedOperand => {
                /* Try to read char6 abbreviated record operand */
                let value = match bitreader.get_fixed_width_integer(6) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to read char6 abbreviated record operand: {}", error);
                        return Err(error);
                    }
                };

                /* Sanity check of value */
                const COMMON_CHARACTERS: [char; 64] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '_'];
                if value >= COMMON_CHARACTERS.len() {
                    let error = error::ParserError::IntegerOverflow;
                    log::error!("Unable to convert value to char6 abbreviated record operand: {}", error);
                    return Err(error);
                }

                return Ok(Self::Char6Operand { value: COMMON_CHARACTERS[value] });
            }

            internal_bitcode::abbreviation_definition::AbbreviationDefinitionOperand::BlobEncodedOperand => {
                    /* Try to read length (as the first blob entry) */
                    let length = match bitreader.get_variable_width_integer(6) {
                        Ok(length) => length,
                        Err(error) => {
                            log::error!("Unable to read length of blob abbreviated record operand: {}", error);
                            return Err(error)
                        }
                    };

                    /* Try to align to multiple of 32bits */
                    if let Err(error) = bitreader.align(32) {
                        log::error!("Unable to align to multiple of 32bits within blob abbreviated record operand: {}", error);
                        return Err(error);
                    }

                    /* Try to read blob data */
                    let mut values = Vec::with_capacity(length);
                    for _i in 0..length {
                        /* Try to read next byte */
                        let byte = match bitreader.get_fixed_width_integer(8) {
                            Ok(byte) => byte,
                            Err(error) => {
                                log::error!("Unable to next byte of blob abbreviated record operand: {}", error);
                                return Err(error)
                            }
                        };

                        values.push(byte);
                    }

                    /* Try to align to multiple of 32bits */
                    if let Err(error) = bitreader.align(32) {
                        log::error!("Unable to align to multiple of 32bits within blob abbreviated record operand: {}", error);
                        return Err(error);
                    }

                    return Ok(Self::BlobOperand { values });
            }
        }
    }
}

/// Unabbreviated record.
///
/// An `UNABBREV_RECORD` provides a default fallback encoding, which is both completely general and extremely inefficient.
/// It can describe an arbitrary record by emitting the code and operands as VBRs
///
/// Encoding: `[UNABBREV_RECORD, code (vbr6), numops (vbr6), op0 (vbr6), op1 (vbr6), ...]`.
///
/// See [UNABBREV_RECORD Encoding](UNABBREV_RECORD Encoding).
#[derive(Debug, Clone)]
pub struct UnabbreviatedRecord {
    /// Identifier for unabbreviated record.
    pub code: usize,
    /// List of unabbreviated record operands.
    pub operands: Vec<usize>,
}

impl Display for UnabbreviatedRecord {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "UnabbreviatedRecord(Code: {}, Operands: [", self.code)?;
        let operands_len = self.operands.len();
        for (i, operand) in self.operands.iter().enumerate() {
            write!(f, "{}", operand)?;
            if i < operands_len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "])",)
    }
}

impl UnabbreviatedRecord {
    /// Parse unabbreviated record.
    ///
    /// Try to read unabbreviated record.
    ///
    /// * `defintion`: Abbreviation definition
    /// * `bitreader`: Bitstream reader
    pub(crate) fn parse(
        bitreader: &mut parser::bit_reader::BitReader,
    ) -> Result<Self, error::ParserError> {
        /* Try to read code */
        let code = match bitreader.get_variable_width_integer(6) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to read code of unabbreviated record: {}", error);
                return Err(error);
            }
        };

        /* Try to read number of operands */
        let num_operands = match bitreader.get_variable_width_integer(6) {
            Ok(num_operands) => num_operands,
            Err(error) => {
                log::error!(
                    "Unable to read number of operands for unabbreviated record: {}",
                    error
                );
                return Err(error);
            }
        };

        let mut operands = Vec::new();
        for _i in 0..num_operands {
            /* Try to read next operand */
            let operand = match bitreader.get_variable_width_integer(6) {
                Ok(operand) => operand,
                Err(error) => {
                    log::error!(
                        "Unable to read operand within unabbreviated record: {}",
                        error
                    );
                    return Err(error);
                }
            };

            operands.push(operand);
        }

        let ret = Self { code, operands };
        return Ok(ret);
    }
}

/// Generic abstraction of abbreviated/unabbreviated records.
#[derive(Debug, Clone)]
pub enum Record {
    /// Abbreviated record.
    AbbreviatedRecord(AbbreviatedRecord),
    /// Unabbreviated record.
    UnabbreviatedRecord(UnabbreviatedRecord),
}

impl Display for Record {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Record::AbbreviatedRecord(record) => write!(f, "{}", record),
            Record::UnabbreviatedRecord(record) => write!(f, "{}", record),
        }
    }
}

/// Trait to recursively process records.
pub trait ProcessRecord<T> {
    /// Convenience helper to invoke `process_abbrev_record` or `process_unabbrev_record` depending
    /// on the provided record.
    ///
    /// * `record`: Generic record.
    fn process_record(
        &mut self,
        bitcode: &mut Bitcode,
        record: Record,
    ) -> Result<PhantomData<T>, error::ParserError> {
        match record {
            Record::AbbreviatedRecord(record) => self.process_abbrev_record(bitcode, record),
            Record::UnabbreviatedRecord(record) => self.process_unabbrev_record(bitcode, record),
        }
    }

    /// Process abbreviated record in the context of `T`.
    ///
    /// * `record`: Abbreviated record.
    fn process_abbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: AbbreviatedRecord,
    ) -> Result<PhantomData<T>, error::ParserError> {
        todo!("TODO: Implement {}::process_abbrev_record({}) -> Result<PhantomData<{}>, error::JitError>", type_name::<Self>(), record, type_name::<T>());
    }

    /// Process unabbreviated record in the context of `T`.
    ///
    /// * `record`: Unabbreviated record.
    fn process_unabbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: UnabbreviatedRecord,
    ) -> Result<PhantomData<T>, error::ParserError> {
        todo!("TODO: Implement {}::process_unabbrev_record({}) -> Result<PhantomData<{}>, error::JitError>", type_name::<Self>(), record, type_name::<T>());
    }
}
