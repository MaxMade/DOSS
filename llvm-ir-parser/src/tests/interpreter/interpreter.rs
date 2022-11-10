#![cfg(test)]

use crate::bitcode;
use crate::interpreter;
use crate::tests::common;

const STACK_SIZE: usize = 16 * 1024 * 1024;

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
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

#[test]
fn main_return_0_debug() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_0/test-debug.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

#[test]
fn main_return_argc() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_argc/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![String::from("test"), "2".to_string(), "3".to_string()],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 3);
}

#[test]
fn main_return_argc_debug() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_argc/test-debug.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![String::from("test"), "2".to_string(), "3".to_string()],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 3);
}

// #[test]
// fn main_return_fn_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_fn/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(input);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();

//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 0);
// }
