#![cfg(test)]

use std::io;
use std::io::BufRead;
use std::io::Write;

use std::path;

use crate::tests::common;

use std::{fs, process};

use crate::bitcode;
use crate::bitcode::health_check::CheckHealth;
use crate::parser;

macro_rules! compile_ir {
    ($fn_name:ident,$test_name:ident) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            /* Read input file */
            let input = std::fs::read(format!("./tests_inputs/{}/test.bc", stringify!($test_name)))
                .unwrap();
            /* Create bitstream reader */
            let mut bitreader = parser::bit_reader::BitReader::new(input);

            /* Parse bitcode file */
            let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Check health */
            assert!(bitcode.check_health().is_ok());

            /* Dump parsed IR */
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_path = format!("./tests_outputs/{}.ll", stringify!($test_name));
            let mut output_writer = fs::File::create(&output_path).unwrap();
            bitcode.dump_ir(&mut output_writer);
            output_writer.flush().unwrap();

            /* Try to compile output */
            let output = process::Command::new("clang")
                .args(vec![
                    "-emit-llvm",
                    "-c",
                    output_path.as_str(),
                    "-o",
                    "/dev/null",
                ])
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

macro_rules! compile_and_execute_ir {
    ($fn_name:ident,$test_name:ident,$args:expr, $exit_status:expr) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            /* Read input file */
            let input = std::fs::read(format!("./tests_inputs/{}/test.bc", stringify!($test_name)))
                .unwrap();
            /* Create bitstream reader */
            let mut bitreader = parser::bit_reader::BitReader::new(input);

            /* Parse bitcode file */
            let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Check health */
            assert!(bitcode.check_health().is_ok());

            /* Dump parsed IR */
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_ll = format!("./tests_outputs/{}.ll", stringify!($test_name));
            let output_elf = format!("./tests_outputs/{}", stringify!($test_name));
            let mut output_writer = fs::File::create(&output_ll).unwrap();
            bitcode.dump_ir(&mut output_writer);
            output_writer.flush().unwrap();

            /* Try to compile output */
            let output = process::Command::new("clang")
                .args(vec![output_ll.as_str(), "-o", output_elf.as_str()])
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
                .args($args)
                .stderr(process::Stdio::piped())
                .output();
            assert!(output.is_ok());
            let output = output.unwrap();

            /* Check exit status */
            assert!(
                output.status.code().unwrap() == $exit_status,
                "Expected exit status: {} - Got: {}",
                $exit_status,
                output.status.code().unwrap()
            );

            /* Check output on stderr */
            let got_output = String::from_utf8(output.stdout.clone()).unwrap();
            let mut got_output = got_output.split('\n');

            let expected_output_file = fs::File::open(&path::Path::new(
                format!("tests_inputs/{}/stdout.txt", stringify!($test_name)).as_str(),
            ))
            .unwrap();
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

compile_and_execute_ir!(validate_ir_main_and, main_and, Vec::<String>::new(), 2);
compile_and_execute_ir!(
    validate_ir_main_array_sum,
    main_array_sum,
    Vec::<String>::new(),
    10
);
compile_and_execute_ir!(
    validate_ir_main_ashr_signed,
    main_ashr_signed,
    Vec::<String>::new(),
    2
);
compile_and_execute_ir!(
    validate_ir_main_bubble_sort,
    main_bubble_sort,
    Vec::<String>::new(),
    3
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_eq_neg_one_neg_one,
    main_cmp_signed_eq_neg_one_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_eq_one_one,
    main_cmp_signed_eq_one_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_eq_zero_zero,
    main_cmp_signed_eq_zero_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_gt_one_zero,
    main_cmp_signed_gt_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_lt_neg_one_one,
    main_cmp_signed_lt_neg_one_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_lt_neg_one_zero,
    main_cmp_signed_lt_neg_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_lt_zero_one,
    main_cmp_signed_lt_zero_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_neg_one_one,
    main_cmp_signed_ne_neg_one_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_neg_one_zero,
    main_cmp_signed_ne_neg_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_one_neg_one,
    main_cmp_signed_ne_one_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_one_zero,
    main_cmp_signed_ne_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_zero_neg_one,
    main_cmp_signed_ne_zero_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_signed_ne_zero_one,
    main_cmp_signed_ne_zero_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_eq_neg_one_neg_one,
    main_cmp_unsigned_eq_neg_one_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_eq_one_one,
    main_cmp_unsigned_eq_one_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_eq_zero_zero,
    main_cmp_unsigned_eq_zero_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_gt_neg_one_one,
    main_cmp_unsigned_gt_neg_one_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_gt_neg_one_zero,
    main_cmp_unsigned_gt_neg_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_gt_one_zero,
    main_cmp_unsigned_gt_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_lt_one_neg_one,
    main_cmp_unsigned_lt_one_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_lt_zero_neg_one,
    main_cmp_unsigned_lt_zero_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_lt_zero_one,
    main_cmp_unsigned_lt_zero_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_neg_one_one,
    main_cmp_unsigned_ne_neg_one_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_neg_one_zero,
    main_cmp_unsigned_ne_neg_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_one_neg_one,
    main_cmp_unsigned_ne_one_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_one_zero,
    main_cmp_unsigned_ne_one_zero,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_zero_neg_one,
    main_cmp_unsigned_ne_zero_neg_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_cmp_unsigned_ne_zero_one,
    main_cmp_unsigned_ne_zero_one,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_fake_init,
    main_fake_init,
    Vec::<String>::new(),
    2
);
compile_and_execute_ir!(
    validate_ir_main_fibonacci,
    main_fibonacci,
    Vec::<String>::new(),
    55
);
compile_and_execute_ir!(
    validate_ir_main_fn_ptr,
    main_fn_ptr,
    Vec::<String>::new(),
    42
);
compile_and_execute_ir!(
    validate_ir_main_for_loop,
    main_for_loop,
    Vec::<String>::new(),
    8
);
compile_and_execute_ir!(
    validate_ir_main_lshr_unsigned,
    main_lshr_unsigned,
    Vec::<String>::new(),
    2
);
compile_and_execute_ir!(
    validate_ir_main_mul_signed,
    main_mul_signed,
    Vec::<String>::new(),
    42
);
compile_and_execute_ir!(
    validate_ir_main_mul_signed_overflow,
    main_mul_signed_overflow,
    Vec::<String>::new(),
    254
);
compile_and_execute_ir!(
    validate_ir_main_mul_signed_underflow,
    main_mul_signed_underflow,
    Vec::<String>::new(),
    0
);
compile_and_execute_ir!(
    validate_ir_main_mul_unsigned,
    main_mul_unsigned,
    Vec::<String>::new(),
    42
);
compile_and_execute_ir!(
    validate_ir_main_mul_unsigned_overflow,
    main_mul_unsigned_overflow,
    Vec::<String>::new(),
    254
);
compile_and_execute_ir!(
    validate_ir_main_nested_for_loop,
    main_nested_for_loop,
    Vec::<String>::new(),
    64
);
compile_and_execute_ir!(validate_ir_main_or, main_or, Vec::<String>::new(), 3);
compile_and_execute_ir!(validate_ir_main_phi, main_phi, vec!["1"], 2);
compile_and_execute_ir!(
    validate_ir_main_recursive_add,
    main_recursive_add,
    Vec::<String>::new(),
    66
);
compile_and_execute_ir!(
    validate_ir_main_return_argc,
    main_return_argc,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_return_array_3,
    main_return_array_3,
    vec!["1", "2", "3"],
    3
);
compile_and_execute_ir!(
    validate_ir_main_return_fn,
    main_return_fn,
    Vec::<String>::new(),
    42
);
compile_and_execute_ir!(
    validate_ir_main_return_global_var,
    main_return_global_var,
    Vec::<String>::new(),
    69
);
compile_and_execute_ir!(
    validate_ir_main_return_if_argc,
    main_return_if_argc,
    Vec::<String>::new(),
    0
);
compile_and_execute_ir!(validate_ir_main_sdiv, main_sdiv, Vec::<String>::new(), 42);
compile_and_execute_ir!(
    validate_ir_main_shl_signed,
    main_shl_signed,
    Vec::<String>::new(),
    32
);
compile_and_execute_ir!(
    validate_ir_main_shl_unsigned,
    main_shl_unsigned,
    Vec::<String>::new(),
    32
);
compile_and_execute_ir!(validate_ir_main_srem, main_srem, Vec::<String>::new(), 2);
compile_and_execute_ir!(
    validate_ir_main_struct_sum,
    main_struct_sum,
    Vec::<String>::new(),
    10
);
compile_and_execute_ir!(
    validate_ir_main_sub_signed,
    main_sub_signed,
    Vec::<String>::new(),
    18
);
compile_and_execute_ir!(
    validate_ir_main_sub_signed_overflow,
    main_sub_signed_overflow,
    Vec::<String>::new(),
    1
);
compile_and_execute_ir!(
    validate_ir_main_sub_signed_underflow,
    main_sub_signed_underflow,
    Vec::<String>::new(),
    255
);
compile_and_execute_ir!(
    validate_ir_main_sub_unsigned,
    main_sub_unsigned,
    Vec::<String>::new(),
    18
);
compile_and_execute_ir!(
    validate_ir_main_sub_unsigned_underflow,
    main_sub_unsigned_underflow,
    Vec::<String>::new(),
    255
);
compile_and_execute_ir!(
    validate_ir_main_switch,
    main_switch,
    Vec::<String>::new(),
    42
);
compile_and_execute_ir!(validate_ir_main_udiv, main_udiv, Vec::<String>::new(), 42);
compile_and_execute_ir!(validate_ir_main_urem, main_urem, Vec::<String>::new(), 2);
compile_and_execute_ir!(
    validate_ir_main_variadic_add_mul,
    main_variadic_add_mul,
    Vec::<String>::new(),
    15
);
compile_and_execute_ir!(
    validate_ir_main_variadic_fn,
    main_variadic_fn,
    Vec::<String>::new(),
    36
);
compile_and_execute_ir!(validate_ir_main_xor, main_xor, Vec::<String>::new(), 3);
compile_and_execute_ir!(
    validate_ir_printf_hello_world,
    printf_hello_world,
    Vec::<String>::new(),
    0
);
compile_and_execute_ir!(
    validate_ir_printf_integer,
    printf_integer,
    Vec::<String>::new(),
    0
);
compile_and_execute_ir!(
    validate_ir_sprintf_hello_world,
    sprintf_hello_world,
    Vec::<String>::new(),
    0
);
compile_and_execute_ir!(validate_ir_strcmp_eq, strcmp_eq, Vec::<String>::new(), 0);
compile_and_execute_ir!(validate_ir_strcmp_ne, strcmp_ne, Vec::<String>::new(), 1);
compile_and_execute_ir!(validate_ir_strlen, strlen, Vec::<String>::new(), 12);
compile_and_execute_ir!(
    validate_ir_write_shared_library,
    write_shared_library,
    Vec::<String>::new(),
    13
);
compile_and_execute_ir!(
    validate_ir_external_var,
    external_var,
    Vec::<String>::new(),
    0
);

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
compile_and_execute_ir!(
    validate_ir_main_x86_inline_assembler,
    main_x86_inline_assembler,
    Vec::<String>::new(),
    42
);
