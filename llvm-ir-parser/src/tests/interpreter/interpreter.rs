#![cfg(test)]

use std::io;
use std::io::BufRead;
use std::io::Write;

use std::fs;
use std::path;

use crate::bitcode;
use crate::bitcode::health_check::CheckHealth;
use crate::interpreter;
use crate::tests::common;

use libc;

const STACK_SIZE: usize = 16 * 1024 * 1024;

fn redirected_stdout_write(fd: i32, buf: *const u8, len: usize) -> i32 {
    if fd == libc::STDOUT_FILENO {
        for i in 0..len {
            let character = unsafe { *buf.add(i) };
            print!("{}", char::from(character));
        }
        return len as i32;
    }

    return unsafe { libc::write(fd, buf.cast(), len) } as i32;
}

fn compare_output(expected_output_file: &path::Path, got_output_file: &path::Path) {
    let expected_output_file = fs::File::open(expected_output_file).unwrap();
    let expected_output_file_reader = io::BufReader::new(expected_output_file);
    let mut expected_output = expected_output_file_reader.lines().map(|l| l.unwrap());

    let got_output_file = fs::File::open(got_output_file).unwrap();
    let got_output_file_reader = io::BufReader::new(got_output_file);
    let mut got_output = got_output_file_reader.lines().map(|l| l.unwrap());

    loop {
        match (expected_output.next(), got_output.next()) {
            (None, None) => break,
            (None, Some(got_output)) => {
                panic!("Output was too long! (Did not expecte \"{}\")", got_output)
            }
            (Some(expected_output), None) => {
                panic!("Output was too short! (Expected \"{}\")", expected_output)
            }
            (Some(expected_output), Some(got_output)) => assert_eq!(
                expected_output, got_output,
                "Output did not match: Expected \"{}\", Got \"{}\"!",
                expected_output, got_output
            ),
        }
    }
}

macro_rules! generate_redirected_write {
    ($fn_name:ident, $output_file:ident) => {
        fn $fn_name(fd: i32, buf: *const u8, len: usize) -> i32 {
            if fd == libc::STDOUT_FILENO {
                let path = format!("tests_outputs/{}.txt", stringify!($output_file));
                let path = std::path::Path::new(&path);

                let _ = std::fs::create_dir(path.parent().unwrap());
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .unwrap();
                for i in 0..len {
                    let character = unsafe { *buf.add(i) };
                    let character = char::from(character);
                    write!(file, "{}", character).unwrap();
                }
                return len as i32;
            }

            return unsafe { libc::write(fd, buf.cast(), len) } as i32;
        }
    };
}

#[test]
fn main_return_0() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_0/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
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
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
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
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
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
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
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
fn main_return_fn() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_fn/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_return_fn_debug() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_fn/test-debug.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_return_if_argc_with_one_arg() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_if_argc/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("1")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

// #[test]
// fn main_return_if_argc_with_one_arg_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_if_argc/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(input);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();
//
//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test"), String::from("1")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 0);
// }

#[test]
fn main_return_if_argc_with_two_args() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_if_argc/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![String::from("test"), String::from("1"), String::from("2")],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

// #[test]
// fn main_return_if_argc_with_two_args_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_if_argc/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(input);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();
//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test"), String::from("1"), String::from("2")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 1);
// }

#[test]
fn main_return_if_argc_with_three_args() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_if_argc/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

// #[test]
// fn main_return_if_argc_with_three_args_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_if_argc/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(input);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();
//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test"), String::from("1"), String::from("2"), String::from("3")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 0);
// }

#[test]
fn main_cmp_signed_eq_zero_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_eq_zero_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_eq_one_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_eq_one_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_eq_neg_one_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_eq_neg_one_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_eq_zero_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_eq_zero_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_eq_one_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_eq_one_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_eq_neg_one_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input =
        std::fs::read("./tests_inputs/main_cmp_unsigned_eq_neg_one_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_ne_zero_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_ne_zero_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_ne_zero_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_ne_zero_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_ne_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_ne_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_ne_one_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_ne_one_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_ne_neg_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_ne_neg_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_ne_neg_one_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_ne_neg_one_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_ne_zero_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_ne_zero_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_ne_zero_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_ne_zero_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_ne_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_ne_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_ne_one_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_ne_one_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_ne_neg_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_ne_neg_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_ne_neg_one_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_ne_neg_one_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_gt_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_gt_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_gt_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_gt_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_gt_neg_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_gt_neg_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_gt_neg_one_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_gt_neg_one_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_lt_zero_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_lt_zero_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_lt_neg_one_zero() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_lt_neg_one_zero/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_signed_lt_neg_one_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_signed_lt_neg_one_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_lt_zero_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_lt_zero_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_lt_zero_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_lt_zero_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_cmp_unsigned_lt_one_neg_one() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_cmp_unsigned_lt_one_neg_one/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_return_global_var() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_global_var/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 69);
}

#[test]
fn main_add_signed() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 18);
}

#[test]
fn main_add_unsigned() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_unsigned/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 66);
}

#[test]
fn main_add_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_err());
    let exit_value = exit_value.unwrap_err();
    assert_eq!(exit_value, crate::error::JitError::PoisonValue);
}

#[test]
fn main_add_signed_underflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed_underflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_err());
    let exit_value = exit_value.unwrap_err();
    assert_eq!(exit_value, crate::error::JitError::PoisonValue);
}

#[test]
fn main_add_unsigned_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_unsigned_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 254);
}

#[test]
fn main_sub_signed() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sub_signed/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 18);
}

#[test]
fn main_sub_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sub_signed_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_err());
    let exit_value = exit_value.unwrap_err();
    assert_eq!(exit_value, crate::error::JitError::PoisonValue);
}

#[test]
fn main_sub_signed_underflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sub_signed_underflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_err());
    let exit_value = exit_value.unwrap_err();
    assert_eq!(exit_value, crate::error::JitError::PoisonValue);
}

#[test]
fn main_sub_unsigned() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sub_unsigned/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 18);
}

#[test]
fn main_sub_unsigned_underflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sub_unsigned_underflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 255);
}

#[test]
fn main_mul_signed() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_mul_signed/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_mul_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_mul_signed_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_err());
    let exit_value = exit_value.unwrap_err();
    assert_eq!(exit_value, crate::error::JitError::PoisonValue);
}

#[test]
fn main_mul_signed_underflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_mul_signed_underflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_err());
    let exit_value = exit_value.unwrap_err();
    assert_eq!(exit_value, crate::error::JitError::PoisonValue);
}

#[test]
fn main_mul_unsigned() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_mul_unsigned/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_mul_unsigned_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_mul_unsigned_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 254);
}

#[test]
fn main_udiv() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_udiv/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_sdiv() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sdiv/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_urem() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_urem/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_srem() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_srem/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_shl_unsigned() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_shl_unsigned/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 32);
}

#[test]
fn main_shl_signed() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_shl_signed/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 32);
}

#[test]
fn main_lshr_unsigned() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_lshr_unsigned/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_ashr_signed() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_ashr_signed/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_and() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_and/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_or() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_or/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 3);
}

#[test]
fn main_xor() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_xor/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 3);
}

#[test]
fn main_return_array_3() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_array_3/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 3);
}

#[test]
fn main_for_loop() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_for_loop/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 8);
}

#[test]
fn main_nested_for_loop() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_nested_for_loop/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 64);
}

#[test]
fn main_array_sum() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_array_sum/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 10);
}

#[test]
fn main_bubble_sort() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_bubble_sort/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 3);
}

#[test]
fn main_fake_init() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_fake_init/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_recursive_add() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_recursive_add/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 66);
}

#[test]
fn main_fibonacci() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_fibonacci/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 55);
}

#[test]
fn main_struct_sum() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_struct_sum/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 10);
}

#[test]
fn main_fn_ptr() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_fn_ptr/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_phi_single_argument() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_phi/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_phi_multiple_arguments() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_phi/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 2);
}

#[test]
fn main_variadic_fn() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_variadic_fn/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 36);
}

#[test]
fn strlen() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/strlen/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 12);
}

#[test]
fn main_switch() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_switch/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 42);
}

#[test]
fn main_switch_default() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_switch/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 64);
}

#[test]
fn strcmp_eq() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/strcmp_eq/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

#[test]
fn strcmp_ne() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/strcmp_ne/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 1);
}

#[test]
fn main_variadic_add_mul() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_variadic_add_mul/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 15);
}

#[test]
fn sprintf_hello_world() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/sprintf_hello_world/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Create interpreter */
    let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, None);
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    let exit_value = interpreter.interpret(
        String::from("main"),
        vec![
            String::from("test"),
            String::from("1"),
            String::from("2"),
            String::from("3"),
        ],
    );
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);
}

#[test]
fn write_shared_library() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/write_shared_library/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Read shared library */
    let lib_data = std::fs::read("./shared_library/jit.so").unwrap();

    /* Create interpreter */
    let interpreter =
        interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, Some(lib_data));
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    interpreter.write_callback = Some(redirected_stdout_write);
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 13);
}

generate_redirected_write!(
    generate_redirected_write_printf_hello_world,
    printf_hello_world
);
#[test]
fn printf_hello_world() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/printf_hello_world/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Read shared library */
    let lib_data = std::fs::read("./shared_library/jit.so").unwrap();

    /* Delete output of old test-runs */
    let _ = std::fs::remove_file("tests_outputs/printf_hello_world.txt");

    /* Create interpreter */
    let interpreter =
        interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, Some(lib_data));
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    interpreter.write_callback = Some(generate_redirected_write_printf_hello_world);
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);

    /* Compare output */
    compare_output(
        &path::Path::new("tests_outputs/printf_hello_world.txt"),
        &path::Path::new("tests_inputs/printf_hello_world/stdout.txt"),
    );
}

generate_redirected_write!(generate_redirected_write_printf_integer, printf_integer);
#[test]
fn printf_integer() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/printf_integer/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Read shared library */
    let lib_data = std::fs::read("./shared_library/jit.so").unwrap();

    /* Delete output of old test-runs */
    let _ = std::fs::remove_file("tests_outputs/printf_integer.txt");

    /* Create interpreter */
    let interpreter =
        interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, Some(lib_data));
    assert!(interpreter.is_ok());
    let mut interpreter = interpreter.unwrap();
    interpreter.write_callback = Some(generate_redirected_write_printf_integer);
    let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test")]);
    assert!(exit_value.is_ok());
    let exit_value = exit_value.unwrap();
    assert_eq!(exit_value, 0);

    /* Compare output */
    compare_output(
        &path::Path::new("tests_outputs/printf_integer.txt"),
        &path::Path::new("tests_inputs/printf_integer/stdout.txt"),
    );
}
