use crate::{bitreader, error};

use crate::module::abbreviation_id;

const INITIAL_ABBREVIATION_ID_WIDTH: usize = 2;

pub struct Module {}

impl Module {
    pub fn new(bitreader: &mut bitreader::BitReader) -> Result<Self, error::JitError> {
        /* Check magic string */
        let mut magic_string: [usize; 4] = [0usize; 4];
        for i in 0..magic_string.len() {
            magic_string[i] = match bitreader.get_fixed_width_integer(8) {
                Ok(byte) => byte,
                Err(error) => {
                    log::error!("Unable to read magic string: {}", error);
                    return Err(error);
                }
            }
        }

        if magic_string[0] as u32 != u32::from('B')
            || magic_string[1] as u32 != u32::from('C')
            || magic_string[2] != 0xC0
            || magic_string[3] != 0xDE
        {
            let error = error::JitError::InvalidBitcodeFile;
            log::error!("{}", error);
            return Err(error);
        }

        /* Stack containing block-specific abbreviation ID width */
        let mut abbreviation_id_width_stack = vec![INITIAL_ABBREVIATION_ID_WIDTH];

        /* Try parsing bitcode */
        while !bitreader.reached_eof() {
            /* Get (current) abbreviation ID width */
            let abbreviation_id_width = match abbreviation_id_width_stack.last() {
                Some(abbreviation_id_width) => abbreviation_id_width,
                None => {
                    let error = error::JitError::UnexpectedAbbreviationDefinition;
                    log::error!("Unable to define abbreviation: {}", error);
                    return Err(error);
                }
            };

            /* Get abbreviation id */
            let abbreviation_id = match bitreader.get_fixed_width_integer(*abbreviation_id_width) {
                Ok(abbreviation_id) => abbreviation_id,
                Err(error) => {
                    log::error!("Unable to read abbreviation ID: {}", error);
                    return Err(error);
                }
            };
            let abbreviation_id = abbreviation_id::AbbreviationID::from(abbreviation_id);

            /* Process entry */
            match abbreviation_id {
                abbreviation_id::AbbreviationID::EndBlock => todo!(),
                abbreviation_id::AbbreviationID::EnterSubblock => todo!(),
                abbreviation_id::AbbreviationID::DefineAbbreviation => todo!(),
                abbreviation_id::AbbreviationID::UnabbreviatedRecord => todo!(),
                abbreviation_id::AbbreviationID::AbbreviatedRecord(_) => todo!(),
            }
        }

        let ret = Self {};
        Ok(ret)
    }
}
