#![cfg(test)]

use std::io;
use std::io::BufRead;
use std::io::Write;

use std::fs;
use std::path;

use crate::bitcode::health_check::CheckHealth;
use crate::interpreter;
use crate::parser;
use crate::tests::common;

const STACK_SIZE: usize = 16 * 1024 * 1024;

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
                panic!("Output was too long! (Did not expect \"{}\")", got_output)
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

macro_rules! run_interpreter {
    ($fn_name:ident, $test_name:ident, $args:expr, $exit_value:expr, $write_callback:expr) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            /* Read input file */
            let input = std::fs::read(format!("./tests_inputs/{}/test.bc", stringify!($test_name)))
                .unwrap();

            /* Create bitstream reader */
            let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

            /* Parse bitcode file */
            let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Check health */
            assert!(bitcode.check_health().is_ok());

            /* Delete output of old test-runs */
            if $write_callback.is_some() {
                let _ =
                    std::fs::remove_file(format!("tests_outputs/{}.txt", stringify!($test_name)));
                let _ =
                    std::fs::File::create(format!("tests_outputs/{}.txt", stringify!($test_name)));
            }

            /* Create interpreter */
            let interpreter =
                interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE, $write_callback);
            assert!(interpreter.is_ok());

            let mut interpreter = interpreter.unwrap();
            interpreter.write_callback = $write_callback;
            let exit_value = interpreter.interpret(
                String::from("main"),
                $args.iter().map(|e| e.to_string()).collect(),
            );
            assert!(exit_value.is_ok());
            let exit_value = exit_value.unwrap();
            assert_eq!(exit_value, $exit_value);

            /* Compare output */
            if $write_callback.is_some() {
                compare_output(
                    &path::Path::new(
                        format!("tests_outputs/{}.txt", stringify!($test_name)).as_str(),
                    ),
                    &path::Path::new(
                        format!("tests_inputs/{}/stdout.txt", stringify!($test_name)).as_str(),
                    ),
                );
            }
        }
    };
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

run_interpreter!(
    main_return_0,
    main_return_0,
    ["test"],
    0,
    None::<fn(i32, *const u8, usize) -> i32>
);

#[test]
fn main_return_0_debug() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_0/test-debug.bc").unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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

run_interpreter!(
    main_return_argc,
    main_return_argc,
    ["test", "0", "1"],
    3,
    None::<fn(i32, *const u8, usize) -> i32>
);

#[test]
fn main_return_argc_debug() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_argc/test-debug.bc").unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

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

run_interpreter!(
    main_return_fn,
    main_return_fn,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

#[test]
fn main_return_fn_debug() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_fn/test-debug.bc").unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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

run_interpreter!(
    main_return_if_argc_with_one_arg,
    main_return_if_argc,
    ["test", "1"],
    0,
    None::<fn(i32, *const u8, usize) -> i32>
);

// #[test]
// fn main_return_if_argc_with_one_arg_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_if_argc/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(&input[..]);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();
//
//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test"), String::from("1")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 0);
// }
//
run_interpreter!(
    main_return_if_argc_with_two_args,
    main_return_if_argc,
    ["test", "1", "2"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

// #[test]
// fn main_return_if_argc_with_two_args_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_if_argc/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(&input[..]);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();
//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test"), String::from("1"), String::from("2")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 1);
// }

run_interpreter!(
    main_return_if_argc_with_three_args,
    main_return_if_argc,
    ["test", "1", "2,", "3"],
    0,
    None::<fn(i32, *const u8, usize) -> i32>
);

// #[test]
// fn main_return_if_argc_with_three_args_debug() {
//     /* Prepare (optional) logging */
//     common::init();

//     /* Read input file */
//     let input = std::fs::read("./tests_inputs/main_return_if_argc/test-debug.bc").unwrap();
//     /* Create bitstream reader */
//     let mut bitreader = bitcode::bitreader::BitReader::new(&input[..]);

//     /* Parse bitcode file */
//     let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
//     assert!(bitcode.is_ok());
//     let bitcode = bitcode.unwrap();
//     /* Create interpreter */
//     let interpreter = interpreter::interpreter::Interpreter::new(bitcode, STACK_SIZE);
//     assert!(interpreter.is_ok());
//     let mut interpreter = interpreter.unwrap();
//     let exit_value = interpreter.interpret(String::from("main"), vec![String::from("test"), String::from("1"), String::from("2"), String::from("3")]);
//     assert!(exit_value.is_ok());
//     let exit_value = exit_value.unwrap();
//     assert_eq!(exit_value, 0);
// }

run_interpreter!(
    main_cmp_signed_eq_zero_zero,
    main_cmp_signed_eq_zero_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_eq_one_one,
    main_cmp_signed_eq_one_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_eq_neg_one_neg_one,
    main_cmp_signed_eq_neg_one_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_eq_zero_zero,
    main_cmp_unsigned_eq_zero_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_eq_one_one,
    main_cmp_unsigned_eq_one_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_eq_neg_one_neg_one,
    main_cmp_unsigned_eq_neg_one_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_ne_zero_one,
    main_cmp_signed_ne_zero_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_ne_zero_neg_one,
    main_cmp_signed_ne_zero_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_ne_one_zero,
    main_cmp_signed_ne_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_ne_one_neg_one,
    main_cmp_signed_ne_one_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_ne_neg_one_zero,
    main_cmp_signed_ne_neg_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_ne_neg_one_one,
    main_cmp_signed_ne_neg_one_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_ne_zero_one,
    main_cmp_unsigned_ne_zero_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_ne_zero_neg_one,
    main_cmp_unsigned_ne_zero_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_ne_one_zero,
    main_cmp_unsigned_ne_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_ne_one_neg_one,
    main_cmp_unsigned_ne_one_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_ne_neg_one_zero,
    main_cmp_unsigned_ne_neg_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_ne_neg_one_one,
    main_cmp_unsigned_ne_neg_one_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_gt_one_zero,
    main_cmp_signed_gt_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_gt_one_zero,
    main_cmp_unsigned_gt_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_gt_neg_one_zero,
    main_cmp_unsigned_gt_neg_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_gt_neg_one_one,
    main_cmp_unsigned_gt_neg_one_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_lt_zero_one,
    main_cmp_signed_lt_zero_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_lt_neg_one_zero,
    main_cmp_signed_lt_neg_one_zero,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_signed_lt_neg_one_one,
    main_cmp_signed_lt_neg_one_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_lt_zero_one,
    main_cmp_unsigned_lt_zero_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_lt_zero_neg_one,
    main_cmp_unsigned_lt_zero_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_cmp_unsigned_lt_one_neg_one,
    main_cmp_unsigned_lt_one_neg_one,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_return_global_var,
    main_return_global_var,
    ["test"],
    69,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_add_signed,
    main_add_signed,
    ["test"],
    18,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_add_unsigned,
    main_add_unsigned,
    ["test"],
    66,
    None::<fn(i32, *const u8, usize) -> i32>
);

#[test]
fn main_add_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed_overflow/test.bc").unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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

run_interpreter!(
    main_add_unsigned_overflow,
    main_add_unsigned_overflow,
    ["test"],
    254,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_sub_signed,
    main_sub_signed,
    ["test"],
    18,
    None::<fn(i32, *const u8, usize) -> i32>
);

#[test]
fn main_sub_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_sub_signed_overflow/test.bc").unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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

run_interpreter!(
    main_sub_unsigned,
    main_sub_unsigned,
    ["test"],
    18,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_sub_unsigned_underflow,
    main_sub_unsigned_underflow,
    ["test"],
    255,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_mul_signed,
    main_mul_signed,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

#[test]
fn main_mul_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_mul_signed_overflow/test.bc").unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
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

run_interpreter!(
    main_mul_unsigned,
    main_mul_unsigned,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_mul_unsigned_overflow,
    main_mul_unsigned_overflow,
    ["test"],
    254,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_udiv,
    main_udiv,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_sdiv,
    main_sdiv,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_urem,
    main_urem,
    ["test"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_srem,
    main_srem,
    ["test"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_shl_unsigned,
    main_shl_unsigned,
    ["test"],
    32,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_shl_signed,
    main_shl_signed,
    ["test"],
    32,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_lshr_unsigned,
    main_lshr_unsigned,
    ["test"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_ashr_signed,
    main_ashr_signed,
    ["test"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_and,
    main_and,
    ["test"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_or,
    main_or,
    ["test"],
    3,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_xor,
    main_xor,
    ["test"],
    3,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_return_array_3,
    main_return_array_3,
    ["test"],
    3,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_for_loop,
    main_for_loop,
    ["test"],
    8,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_nested_for_loop,
    main_nested_for_loop,
    ["test"],
    64,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_array_sum,
    main_array_sum,
    ["test"],
    10,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_bubble_sort,
    main_bubble_sort,
    ["test"],
    3,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_fake_init,
    main_fake_init,
    ["test"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_recursive_add,
    main_recursive_add,
    ["test"],
    66,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_fibonacci,
    main_fibonacci,
    ["test"],
    55,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_struct_sum,
    main_struct_sum,
    ["test"],
    10,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_fn_ptr,
    main_fn_ptr,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_phi_single_argument,
    main_phi,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_phi_multiple_arguments,
    main_phi,
    ["test", "1", "2", "3"],
    2,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_variadic_fn,
    main_variadic_fn,
    ["test", "1", "2", "3"],
    36,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    strlen,
    strlen,
    ["test", "1", "2", "3"],
    12,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_switch,
    main_switch,
    ["test"],
    42,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_switch_default,
    main_switch,
    ["test", "1", "2", "3"],
    64,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    strcmp_eq,
    strcmp_eq,
    ["test", "1", "2", "3"],
    0,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    strcmp_ne,
    strcmp_ne,
    ["test", "1", "2", "3"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_variadic_add_mul,
    main_variadic_add_mul,
    ["test", "1", "2", "3"],
    15,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    sprintf_hello_world,
    sprintf_hello_world,
    ["test", "1", "2", "3"],
    0,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_atomic_add,
    main_atomic_add,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_global_zero_array,
    main_global_zero_array,
    ["test"],
    128,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_ret_ce_cast,
    main_ret_ce_cast,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_store_ce_cast,
    main_store_ce_cast,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

run_interpreter!(
    main_spinlock,
    main_spinlock,
    ["test"],
    1,
    None::<fn(i32, *const u8, usize) -> i32>
);

generate_redirected_write!(redirected_write_printf_hello_world, printf_hello_world);
run_interpreter!(
    printf_hello_world,
    printf_hello_world,
    ["test"],
    0,
    Some(redirected_write_printf_hello_world)
);

generate_redirected_write!(redirected_write_printf_integer, printf_integer);
run_interpreter!(
    printf_integer,
    printf_integer,
    ["test"],
    0,
    Some(redirected_write_printf_integer)
);
