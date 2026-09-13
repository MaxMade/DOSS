#![cfg(test)]

extern crate std;

use std::format;
use std::fs;
use std::io;
use std::path;
use std::process;
use std::string::String;

use std::io::BufRead;

use crate::tests::common;

use crate::bitcode::bitcode::DumpIR;

use crate::parser;

macro_rules! compile_and_execute_ir {
    ($fn_name:ident,$test_name:ident,$version:expr,$args:expr,$exit_status:expr) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            let test_name: &str = stringify!($test_name);
            let args: &[&str] = $args;
            let version: Option<&str> = $version;
            let expected_exit_status: i32 = $exit_status;

            /* Read input file */
            let input = match version {
                Some(version) => {
                    std::fs::read(format!("./tests_inputs/{}/test-{}.bc", test_name, version))
                        .unwrap()
                }
                None => std::fs::read(format!("./tests_inputs/{}/test.bc", test_name)).unwrap(),
            };
            /* Create bitstream reader */
            let bitreader = parser::bit_reader::BitReader::new(&input[..]);

            /* Parse bitcode file */
            let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, true);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Dump parsed IR */
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_ll = match version {
                Some(version) => format!("./tests_outputs/{}_{}.ll", test_name, version),
                None => format!("./tests_outputs/{}.ll", test_name),
            };
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_elf = match version {
                Some(version) => format!("./tests_outputs/{}_{}.elf", test_name, version),
                None => format!("./tests_outputs/{}.elf", test_name),
            };
            let mut output_writer =
                common::WriteWrapper::new(fs::File::create(&output_ll).unwrap());
            bitcode.dump_ir(&mut output_writer);

            /* Try to compile output */
            let output = process::Command::new("clang")
                .args(&[output_ll.as_str(), "-o", output_elf.as_str()])
                .stderr(process::Stdio::piped())
                .output();
            assert!(output.is_ok());

            let output = output.unwrap();
            assert!(
                output.status.success(),
                "Compiling failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );

            /* Try to run binary */
            let output = process::Command::new(output_elf)
                .args(args)
                .stderr(process::Stdio::piped())
                .output();
            assert!(output.is_ok());
            let output = output.unwrap();

            /* Check exit status */
            let exit_status = output.status.code().unwrap();
            assert!(
                exit_status == expected_exit_status,
                "Expected exit status: {} - Got: {}",
                expected_exit_status,
                exit_status
            );

            /* Check output on stderr */
            let mut got_output = String::from_utf8(output.stdout.clone()).unwrap();
            if got_output.ends_with("\n") {
                got_output.pop();
            }
            let mut got_output = got_output.split('\n').into_iter();

            let expected_output_file = match version {
                Some(version) => fs::File::open(&path::Path::new(&format!(
                    "tests_inputs/{}_{}/stdout.txt",
                    test_name, version
                )))
                .unwrap(),
                None => fs::File::open(&path::Path::new(&format!(
                    "tests_inputs/{}/stdout.txt",
                    test_name
                )))
                .unwrap(),
            };
            let expected_output_file_reader = io::BufReader::new(expected_output_file);
            let mut expected_output = expected_output_file_reader.lines().map(|l| l.unwrap());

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
    };
}

macro_rules! parse_ir {
    ($fn_name:ident,$test_name:ident,$version:expr) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            let test_name: &str = stringify!($test_name);
            let version: Option<&str> = $version;

            /* Read input file */
            let name = match version {
                Some(version) => format!("./tests_inputs/{}/test_{}.bc", test_name, version),
                None => format!("./tests_inputs/{}/test.bc", test_name),
            };
            let input = std::fs::read(name).unwrap();
            /* Create bitstream reader */
            let bitreader = parser::bit_reader::BitReader::new(&input[..]);

            /* Parse bitcode file */
            let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, false);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Dump parsed IR */
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_ll = match version {
                Some(version) => format!("./tests_outputs/{}_{}.ll", test_name, version),
                None => format!("./tests_outputs/{}.ll", test_name),
            };
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_elf = match version {
                Some(version) => format!("./tests_outputs/{}_{}.elf", test_name, version),
                None => format!("./tests_outputs/{}.elf", test_name),
            };
            let mut output_writer =
                common::WriteWrapper::new(fs::File::create(&output_ll).unwrap());
            bitcode.dump_ir(&mut output_writer);

            /* Try to compile output */
            let output = process::Command::new("clang")
                .args(&[output_ll.as_str(), "-o", output_elf.as_str()])
                .stderr(process::Stdio::piped())
                .output();
            assert!(output.is_ok());

            let output = output.unwrap();
            assert!(
                output.status.success(),
                "Compiling failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    };
}

compile_and_execute_ir!(validate_ir_main_return_0, main_return_0, None, &[], 0);
parse_ir!(parse_ir_main_return_0, main_return_0, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_add_signed_overflow,
    main_add_signed_overflow,
    None,
    &[],
    254
);
parse_ir!(
    parse_ir_main_add_signed_overflow,
    main_add_signed_overflow,
    Some("dbg")
);

compile_and_execute_ir!(validate_ir_main_add_signed, main_add_signed, None, &[], 18);
parse_ir!(parse_ir_main_add_signed, main_add_signed, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_add_signed_underflow,
    main_add_signed_underflow,
    None,
    &[],
    0
);
parse_ir!(
    parse_ir_main_add_signed_underflow,
    main_add_signed_underflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_add_unsigned_overflow,
    main_add_unsigned_overflow,
    None,
    &[],
    254
);
parse_ir!(
    parse_main_add_unsigned_overflow,
    main_add_unsigned_overflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_add_unsigned,
    main_add_unsigned,
    None,
    &[],
    66
);
parse_ir!(parse_ir_main_add_unsigned, main_add_unsigned, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_and, main_and, None, &[], 2);
parse_ir!(parse_ir_main_and, main_and, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_array_sum, main_array_sum, None, &[], 10);
parse_ir!(parse_ir_main_array_sum, main_array_sum, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_ashr_signed, main_ashr_signed, None, &[], 2);
parse_ir!(parse_ir_main_ashr_signed, main_ashr_signed, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_bubble_sort, main_bubble_sort, None, &[], 3);
parse_ir!(parse_ir_main_bubble_sort, main_bubble_sort, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_eq_neg_one_neg_one,
    main_cmp_signed_eq_neg_one_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_eq_neg_one_neg_one,
    main_cmp_signed_eq_neg_one_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_eq_one_one,
    main_cmp_signed_eq_one_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_eq_one_one,
    main_cmp_signed_eq_one_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_eq_zero_zero,
    main_cmp_signed_eq_zero_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_eq_zero_zero,
    main_cmp_signed_eq_zero_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_gt_one_zero,
    main_cmp_signed_gt_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_gt_one_zero,
    main_cmp_signed_gt_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_lt_neg_one_one,
    main_cmp_signed_lt_neg_one_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_lt_neg_one_one,
    main_cmp_signed_lt_neg_one_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_lt_neg_one_zero,
    main_cmp_signed_lt_neg_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_lt_neg_one_zero,
    main_cmp_signed_lt_neg_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_lt_zero_one,
    main_cmp_signed_lt_zero_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_lt_zero_one,
    main_cmp_signed_lt_zero_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_neg_one_one,
    main_cmp_signed_ne_neg_one_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_ne_neg_one_one,
    main_cmp_signed_ne_neg_one_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_neg_one_zero,
    main_cmp_signed_ne_neg_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_ne_neg_one_zero,
    main_cmp_signed_ne_neg_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_one_neg_one,
    main_cmp_signed_ne_one_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_ne_one_neg_one,
    main_cmp_signed_ne_one_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_one_zero,
    main_cmp_signed_ne_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_ne_one_zero,
    main_cmp_signed_ne_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_zero_neg_one,
    main_cmp_signed_ne_zero_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_ne_zero_neg_one,
    main_cmp_signed_ne_zero_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_zero_one,
    main_cmp_signed_ne_zero_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_signed_ne_zero_one,
    main_cmp_signed_ne_zero_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_eq_neg_one_neg_one,
    main_cmp_unsigned_eq_neg_one_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_eq_neg_one_neg_one,
    main_cmp_unsigned_eq_neg_one_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_eq_one_one,
    main_cmp_unsigned_eq_one_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_eq_one_one,
    main_cmp_unsigned_eq_one_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_eq_zero_zero,
    main_cmp_unsigned_eq_zero_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_eq_zero_zero,
    main_cmp_unsigned_eq_zero_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_gt_neg_one_one,
    main_cmp_unsigned_gt_neg_one_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_gt_neg_one_one,
    main_cmp_unsigned_gt_neg_one_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_gt_neg_one_zero,
    main_cmp_unsigned_gt_neg_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_gt_neg_one_zero,
    main_cmp_unsigned_gt_neg_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_gt_one_zero,
    main_cmp_unsigned_gt_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_gt_one_zero,
    main_cmp_unsigned_gt_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_lt_one_neg_one,
    main_cmp_unsigned_lt_one_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_lt_one_neg_one,
    main_cmp_unsigned_lt_one_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_lt_zero_neg_one,
    main_cmp_unsigned_lt_zero_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_lt_zero_neg_one,
    main_cmp_unsigned_lt_zero_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_lt_zero_one,
    main_cmp_unsigned_lt_zero_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_lt_zero_one,
    main_cmp_unsigned_lt_zero_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_neg_one_one,
    main_cmp_unsigned_ne_neg_one_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_ne_neg_one_one,
    main_cmp_unsigned_ne_neg_one_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_neg_one_zero,
    main_cmp_unsigned_ne_neg_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_ne_neg_one_zero,
    main_cmp_unsigned_ne_neg_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_one_neg_one,
    main_cmp_unsigned_ne_one_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_ne_one_neg_one,
    main_cmp_unsigned_ne_one_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_one_zero,
    main_cmp_unsigned_ne_one_zero,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_ne_one_zero,
    main_cmp_unsigned_ne_one_zero,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_zero_neg_one,
    main_cmp_unsigned_ne_zero_neg_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_ne_zero_neg_one,
    main_cmp_unsigned_ne_zero_neg_one,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_zero_one,
    main_cmp_unsigned_ne_zero_one,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_cmp_unsigned_ne_zero_one,
    main_cmp_unsigned_ne_zero_one,
    Some("dbg")
);

compile_and_execute_ir!(validate_ir_main_fake_init, main_fake_init, None, &[], 2);
parse_ir!(parse_ir_main_fake_init, main_fake_init, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_fibonacci, main_fibonacci, None, &[], 55);
parse_ir!(parse_ir_main_fibonacci, main_fibonacci, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_fn_ptr, main_fn_ptr, None, &[], 42);
parse_ir!(parse_ir_main_fn_ptr, main_fn_ptr, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_for_loop, main_for_loop, None, &[], 8);
parse_ir!(parse_ir_main_for_loop, main_for_loop, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_lshr_unsigned,
    main_lshr_unsigned,
    None,
    &[],
    2
);
parse_ir!(parse_ir_main_lshr_unsigned, main_lshr_unsigned, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_mul_signed, main_mul_signed, None, &[], 42);
parse_ir!(parse_ir_main_mul_signed, main_mul_signed, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_mul_signed_overflow,
    main_mul_signed_overflow,
    None,
    &[],
    254
);
parse_ir!(
    parse_main_mul_signed_overflow,
    main_mul_signed_overflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_mul_signed_underflow,
    main_mul_signed_underflow,
    None,
    &[],
    0
);
parse_ir!(
    parse_main_mul_signed_underflow,
    main_mul_signed_underflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_mul_unsigned,
    main_mul_unsigned,
    None,
    &[],
    42
);
parse_ir!(parse_ir_main_mul_unsigned, main_mul_unsigned, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_mul_unsigned_overflow,
    main_mul_unsigned_overflow,
    None,
    &[],
    254
);
parse_ir!(
    parse_main_mul_unsigned_overflow,
    main_mul_unsigned_overflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_nested_for_loop,
    main_nested_for_loop,
    None,
    &[],
    64
);
parse_ir!(
    parse_main_nested_for_loop,
    main_nested_for_loop,
    Some("dbg")
);

compile_and_execute_ir!(validate_ir_main_or, main_or, None, &[], 3);
parse_ir!(parse_ir_main_or, main_or, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_phi, main_phi, None, &["1"], 2);

compile_and_execute_ir!(
    validate_ir_main_recursive_add,
    main_recursive_add,
    None,
    &[],
    66
);
parse_ir!(parse_ir_main_recursive_add, main_recursive_add, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_return_argc, main_return_argc, None, &[], 1);
parse_ir!(parse_ir_main_return_argc, main_return_argc, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_return_array_3,
    main_return_array_3,
    None,
    &["1", "2", "3"],
    3
);
parse_ir!(parse_main_return_array_3, main_return_array_3, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_return_fn, main_return_fn, None, &[], 42);
parse_ir!(parse_ir_main_return_fn, main_return_fn, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_return_global_var,
    main_return_global_var,
    None,
    &[],
    69
);
parse_ir!(
    parse_main_return_global_var,
    main_return_global_var,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_return_if_argc,
    main_return_if_argc,
    None,
    &[],
    0
);
parse_ir!(
    parse_ir_main_return_if_argc,
    main_return_if_argc,
    Some("dbg")
);

compile_and_execute_ir!(validate_ir_main_sdiv, main_sdiv, None, &[], 42);
parse_ir!(parse_ir_main_sdiv, main_sdiv, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_shl_signed, main_shl_signed, None, &[], 32);
parse_ir!(parse_ir_main_shl_signed, main_shl_signed, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_shl_unsigned,
    main_shl_unsigned,
    None,
    &[],
    32
);
parse_ir!(parse_ir_main_shl_unsigned, main_shl_unsigned, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_srem, main_srem, None, &[], 2);
parse_ir!(parse_ir_main_srem, main_srem, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_struct_sum, main_struct_sum, None, &[], 10);
parse_ir!(parse_ir_main_struct_sum, main_struct_sum, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_sub_signed, main_sub_signed, None, &[], 18);
parse_ir!(parse_ir_main_sub_signed, main_sub_signed, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_sub_signed_overflow,
    main_sub_signed_overflow,
    None,
    &[],
    1
);
parse_ir!(
    parse_main_sub_signed_overflow,
    main_sub_signed_overflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_sub_signed_underflow,
    main_sub_signed_underflow,
    None,
    &[],
    255
);
parse_ir!(
    parse_main_sub_signed_underflow,
    main_sub_signed_underflow,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_sub_unsigned,
    main_sub_unsigned,
    None,
    &[],
    18
);
parse_ir!(parse_ir_main_sub_unsigned, main_sub_unsigned, Some("dbg"));
compile_and_execute_ir!(
    validate_ir_main_sub_unsigned_underflow,
    main_sub_unsigned_underflow,
    None,
    &[],
    255
);
parse_ir!(
    parse_main_sub_unsigned_underflow,
    main_sub_unsigned_underflow,
    Some("dbg")
);

compile_and_execute_ir!(validate_ir_main_switch, main_switch, None, &[], 42);
parse_ir!(parse_ir_main_switch, main_switch, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_udiv, main_udiv, None, &[], 42);
parse_ir!(parse_ir_main_udiv, main_udiv, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_urem, main_urem, None, &[], 2);
parse_ir!(parse_ir_main_urem, main_urem, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_variadic_add_mul,
    main_variadic_add_mul,
    None,
    &[],
    15
);
parse_ir!(
    parse_main_variadic_add_mul,
    main_variadic_add_mul,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_variadic_fn,
    main_variadic_fn,
    None,
    &[],
    36
);
parse_ir!(parse_ir_main_variadic_fn, main_variadic_fn, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_xor, main_xor, None, &[], 3);
parse_ir!(parse_ir_main_xor, main_xor, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_printf_hello_world,
    printf_hello_world,
    None,
    &[],
    0
);
parse_ir!(parse_ir_printf_hello_world, printf_hello_world, Some("dbg"));

compile_and_execute_ir!(validate_ir_printf_integer, printf_integer, None, &[], 0);
parse_ir!(parse_ir_printf_integer, printf_integer, Some("dbg"));

compile_and_execute_ir!(validate_ir_strcmp_eq, strcmp_eq, None, &[], 0);
parse_ir!(parse_ir_strcmp_eq, strcmp_eq, Some("dbg"));

compile_and_execute_ir!(validate_ir_strcmp_ne, strcmp_ne, None, &[], 1);
parse_ir!(parse_ir_strcmp_ne, strcmp_ne, Some("dbg"));

compile_and_execute_ir!(validate_ir_strlen, strlen, None, &[], 12);
parse_ir!(parse_ir_strlen, strlen, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_write_shared_library,
    write_shared_library,
    None,
    &[],
    13
);
compile_and_execute_ir!(validate_ir_external_var, external_var, None, &[], 0);
parse_ir!(parse_ir_external_var, external_var, Some("dbg"));

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
compile_and_execute_ir!(
    validate_ir_main_x86_inline_assembler,
    main_x86_inline_assembler,
    None,
    &[],
    42
);
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
parse_ir!(
    parse_main_x86_inline_assembler,
    main_x86_inline_assembler,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_store_ce_cast,
    main_store_ce_cast,
    None,
    &[],
    1
);
parse_ir!(parse_ir_main_store_ce_cast, main_store_ce_cast, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_ret_ce_cast, main_ret_ce_cast, None, &[], 1);
parse_ir!(parse_ir_main_ret_ce_cast, main_ret_ce_cast, Some("dbg"));

#[cfg(target_arch = "x86_64")]
compile_and_execute_ir!(validate_ir_main_x86_cpuid, main_x86_cpuid, None, &[], 1);
parse_ir!(parse_ir_main_x86_cpuid, main_x86_cpuid, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_spinlock, main_spinlock, None, &[], 1);
parse_ir!(parse_ir_main_spinlock, main_spinlock, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_atomic_add, main_atomic_add, None, &[], 1);
parse_ir!(parse_ir_main_atomic_add, main_atomic_add, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_global_zero_array,
    main_global_zero_array,
    None,
    &[],
    128
);
parse_ir!(
    parse_main_global_zero_array,
    main_global_zero_array,
    Some("dbg")
);

compile_and_execute_ir!(validate_ir_main_module_asm, main_module_asm, None, &[], 24);
parse_ir!(parse_ir_main_module_asm, main_module_asm, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_special_section,
    main_special_section,
    None,
    &[],
    42
);
parse_ir!(
    parse_main_special_section,
    main_special_section,
    Some("dbg")
);

compile_and_execute_ir!(
    validate_ir_main_atomic_store,
    main_atomic_store,
    None,
    &[],
    42
);
parse_ir!(parse_ir_main_atomic_store, main_atomic_store, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_main_atomic_load,
    main_atomic_load,
    None,
    &[],
    42 * 3
);
parse_ir!(parse_ir_main_atomic_load, main_atomic_load, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_enum, main_enum, None, &[], 0);
parse_ir!(parse_ir_main_enum, main_enum, Some("dbg"));

compile_and_execute_ir!(validate_ir_main_goto_label, main_goto_label, None, &[], 1);
parse_ir!(parse_ir_main_goto_label, main_goto_label, Some("dbg"));

// compile_and_execute_ir!(validate_ir_main_bool_0, main_bool, None, &[], 0);
// compile_and_execute_ir!(validate_ir_main_bool_1, main_bool, None, &["foo"], 1);
parse_ir!(parse_ir_main_bool, main_bool, Some("dbg"));

compile_and_execute_ir!(validate_ir_sections, sections, None, &[], 0);
parse_ir!(parse_ir_sections, sections, Some("dbg"));

compile_and_execute_ir!(
    validate_ir_function_alignment,
    function_alignment,
    None,
    &[],
    0
);
parse_ir!(parse_ir_function_alignment, function_alignment, Some("dbg"));
