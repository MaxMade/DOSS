use crate::interpreter;
use crate::parser;

use alloc::string::ToString;
use alloc::vec;

use core::slice;

/// `main` function in standard enviroment.
pub fn initialize(ptr: *const u8, size: usize) {
    let bitcode = unsafe { slice::from_raw_parts(ptr, size) };

    /* Create bitcode reader */
    let bitreader = parser::bit_reader::BitReader::new(bitcode);

    /* Create bitcode abstraction */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, true);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            panic!("Unable to create module from bitcode reader: {}", error);
        }
    };

    /* Prepare interpreter */
    let mut interpreter =
        match interpreter::interpreter::Interpreter::new(bitcode, 10 * 1024 * 1024, None) {
            Ok(interpreter) => interpreter,
            Err(error) => {
                panic!("Unable to create interpreter: {}", error);
            }
        };

    /* Start interpretation */
    let exit_status = match interpreter.interpret("main".to_string(), vec![]) {
        Ok(exit_status) => exit_status,
        Err(error) => {
            panic!("Unable to interpret LLVM IR: {}", error);
        }
    };

    todo!("TODO: Handle exit status");
}
