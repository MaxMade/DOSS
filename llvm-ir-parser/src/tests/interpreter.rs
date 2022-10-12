#![cfg(test)]

use crate::bitcode;
use crate::interpreter;
use crate::tests::common;

#[test]
fn main_return_0() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_0/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Create interpreter */
    let mut interpreter = interpreter::interpreter::Interpreter::new(bitcode);
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

#[test]
fn main_return_fn() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_fn/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Create interpreter */
    let mut interpreter = interpreter::interpreter::Interpreter::new(bitcode);
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}
