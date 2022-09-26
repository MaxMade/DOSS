use crate::error;

#[derive(Debug)]
pub struct BitReader {
    input: Vec<u8>,
    array_index: usize,
    bit_offset: usize,
}

impl BitReader {
    pub fn new(input: Vec<u8>) -> Self {
        return BitReader {
            input,
            array_index: 0,
            bit_offset: 0,
        };
    }

    fn get_next_bit(&mut self) -> Result<u8, error::JitError> {
        /* Bounds check */
        if self.array_index >= self.input.len() {
            let error = error::JitError::UnexpectedEOF;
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

    pub fn reached_eof(&self) -> bool {
        self.array_index >= self.input.len()
    }

    pub fn align(&mut self, alignment: usize) -> Result<(), error::JitError> {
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

    pub fn get_fixed_width_integer(&mut self, bits: usize) -> Result<usize, error::JitError> {
        /* Indicate an underflow situation if no bits should be read */
        if bits == 0 {
            let error = error::JitError::IntegerUnderflow;
            log::error!("Unable to read 0bit fixed width integer: {}", error);
            return Err(error);
        }

        /* All PrimitiveInteger are built upon the 'usize' type. Therefore, if more than
         * 'usize::BITS' are requested, this function will signal conversion overflow as there
         * might be a loss in precision.
         */
        if bits > usize::BITS as usize {
            let error = error::JitError::IntegerOverflow;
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

    pub fn get_variable_width_integer(&mut self, bits: usize) -> Result<usize, error::JitError> {
        /* Indicate an underflow situation if either no bits or only a single bit should be read */
        if bits == 0 || bits == 1 {
            let error = error::JitError::IntegerUnderflow;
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
            let error = error::JitError::IntegerOverflow;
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
                let error = error::JitError::IntegerOverflow;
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
