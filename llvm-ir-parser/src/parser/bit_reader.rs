//! Bit-Reader.
//!
//! The LLVM bitcode operates at the granularity level of individual bits bit - e.g. a boolean type
//! (like `bool` in the C programming language) may be represented as a single bit instead of a
//! byte containing either `0` or `1`. Therefore, the parser make use of the `BitReader` for
//! accessing individual bits.

use crate::error;

/// Bit-Reader.
#[derive(Debug)]
pub struct BitReader<'a> {
    input: &'a [u8],
    array_index: usize,
    bit_offset: usize,
}

impl<'a> BitReader<'a> {
    /// Create a new `BitReader` from byte slice.
    ///
    /// * `input`: Input slice.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::parser::bit_reader::BitReader;
    ///
    /// let input = vec![0b1010_1010, 0b1010_1010];
    /// let mut bit_reader = BitReader::new(input.as_slice());
    /// ```
    pub fn new(input: &'a [u8]) -> Self {
        return BitReader {
            input,
            array_index: 0,
            bit_offset: 0,
        };
    }

    fn get_next_bit(&mut self) -> Result<u8, error::ParserError> {
        /* Bounds check */
        if self.array_index >= self.input.len() {
            let error = error::ParserError::UnexpectedEOF;
            log::error!("Unable to get next bit from bitstream: {}", error);
            return Err(error);
        }

        /* Get next bit */
        let ret = (self.input[self.array_index] >> self.bit_offset) & 0x1;

        /* Advance index/offset */
        self.bit_offset += 1;
        if self.bit_offset >= u8::BITS as usize {
            self.bit_offset = 0;
            self.array_index += 1;
        }

        return Ok(ret);
    }

    fn get_bit_offset(&self) -> usize {
        return (u8::BITS as usize) * self.array_index + self.bit_offset;
    }

    pub(crate) fn reached_eof(&self) -> bool {
        self.array_index >= self.input.len()
    }

    pub(crate) fn align(&mut self, alignment: usize) -> Result<(), error::ParserError> {
        while self.get_bit_offset() % alignment != 0 {
            match self.get_next_bit() {
                Ok(_) => { /* Nothing to do here */ }
                Err(error) => {
                    log::error!("Unable to align curser to required alignment: {}", error);
                    return Err(error);
                }
            }
        }

        log::trace!("Aliging cursor to multiple of {}bit", alignment);
        return Ok(());
    }

    pub(crate) fn get_fixed_width_integer(
        &mut self,
        bits: usize,
    ) -> Result<usize, error::ParserError> {
        /* Zero-width interger are always zero */
        if bits == 0 {
            return Ok(0);
        }

        /* All PrimitiveInteger are built upon the 'usize' type. Therefore, if more than
         * 'usize::BITS' are requested, this function will signal conversion overflow as there
         * might be a loss in precision.
         */
        if bits > usize::BITS as usize {
            let error = error::ParserError::IntegerOverflow;
            log::error!("Unable to parse {}bit fixed width integer: ", error);
            return Err(error);
        }

        /* Combine bits */
        let mut value = 0usize;
        for i in 0..bits {
            let bit: usize = match self.get_next_bit() {
                Ok(bit) => bit.into(),
                Err(error) => {
                    log::error!(
                        "Unable to read next bit for {}bit fixed width integer: {}",
                        bits,
                        error
                    );
                    return Err(error);
                }
            };

            value |= bit << i;
        }

        log::trace!("Reading {}bit fixed-width integer: {}", bits, value);
        return Ok(value);
    }

    pub(crate) fn get_variable_width_integer(
        &mut self,
        bits: usize,
    ) -> Result<usize, error::ParserError> {
        /* Indicate an underflow situation if either no bits or only a single bit should be read */
        if bits == 0 || bits == 1 {
            let error = error::ParserError::IntegerUnderflow;
            log::error!(
                "Unable to read {}bit variable width integer: {}",
                bits,
                error
            );
            return Err(error);
        }

        /* All PrimitiveInteger are built upon the 'usize' type. Therefore, if more than
         * 'usize::BITS' are requested, this function will signal conversion overflow as there
         * might be a loss in precision.
         */
        if bits > usize::BITS as usize {
            let error = error::ParserError::IntegerOverflow;
            log::error!(
                "Unable to parse {}bit variable width integer: {}",
                bits,
                error
            );
            return Err(error);
        }

        let mut value = 0usize;
        let mut highest_bit_set = 0;
        for i in 0..usize::MAX {
            /* Read chunk ('bits' bits) */
            let mut chunk = 0usize;
            for j in 0..bits - 1 {
                let bit: usize = match self.get_next_bit() {
                    Ok(bit) => bit.into(),
                    Err(error) => {
                        log::error!(
                            "Unable to read next bit for {}bit variable width integer: {}",
                            bits,
                            error
                        );
                        return Err(error);
                    }
                };

                /* Determine highest bit set */
                if bit == 1 {
                    highest_bit_set = j;
                }

                /* Combine chunk and bit */
                chunk |= bit << j;
            }

            /* Read has_next bit */
            let has_next: usize = match self.get_next_bit() {
                Ok(bit) => bit.into(),
                Err(error) => {
                    log::error!(
                        "Unable to read next bit for {}bit variable width integer: {}",
                        bits,
                        error
                    );
                    return Err(error);
                }
            };

            /* Indicate an overflow situation if the variable width exceeds 'usize::BITs' */
            if (bits - 1) * i + highest_bit_set > usize::BITS as usize {
                let error = error::ParserError::IntegerOverflow;
                log::error!("Unable to parse {}bit variable width integer (consisting of {}bits in total): {}", bits, (bits - 1) * (i + 1), error);
                return Err(error);
            }

            /* Combine value and chunk */
            value |= chunk << ((bits - 1) * i);

            /* Exit outer loop, if no next chunk is available */
            if has_next == 0 {
                break;
            }
        }

        log::trace!("Reading {}bit variable-width integer: {}", bits, value);
        return Ok(value);
    }
}
