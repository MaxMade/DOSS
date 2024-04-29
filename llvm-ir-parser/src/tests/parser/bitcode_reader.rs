#![cfg(test)]

extern crate std;

use std::format;
use std::fs;
use std::io;
use std::path;
use std::process;
use std::string::String;
use std::vec;
use std::vec::Vec;

use std::io::BufRead;

use crate::tests::common;

use crate::bitcode::bitcode::DumpIR;
// use crate::internal_bitcode::health_check::CheckHealth;
use crate::parser;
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
            let bitreader = parser::bit_reader::BitReader::new(&input[..]);

            /* Parse bitcode file */
            let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, false);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            // Check health
            // TODO: Perform health check
            // assert!(bitcode.check_health().is_ok());

            /* Dump parsed IR */
            let _ = std::fs::create_dir("./tests_outputs/");
            let output_ll = format!("./tests_outputs/{}.ll", stringify!($test_name));
            let output_elf = format!("./tests_outputs/{}", stringify!($test_name));
            let mut output_writer =
                common::WriteWrapper::new(fs::File::create(&output_ll).unwrap());
            bitcode.dump_ir(&mut output_writer);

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
            let mut got_output = String::from_utf8(output.stdout.clone()).unwrap();
            if got_output.ends_with("\n") {
                got_output.pop();
            }
            let mut got_output = got_output.split('\n').into_iter();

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
compile_and_execute_ir!(
    validate_ir_main_add_signed_overflow,
    main_add_signed_overflow,
    Vec::<String>::new(),
    254
);
compile_and_execute_ir!(
    validate_ir_main_add_signed,
    main_add_signed,
    Vec::<String>::new(),
    18
);
compile_and_execute_ir!(
    validate_ir_main_add_signed_underflow,
    main_add_signed_underflow,
    Vec::<String>::new(),
    0
);
compile_and_execute_ir!(
    validate_ir_main_add_unsigned_overflow,
    main_add_unsigned_overflow,
    Vec::<String>::new(),
    254
);
compile_and_execute_ir!(
    validate_ir_main_add_unsigned,
    main_add_unsigned,
    Vec::<String>::new(),
    66
);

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

compile_and_execute_ir!(
    validate_ir_main_store_ce_cast,
    main_store_ce_cast,
    Vec::<String>::new(),
    1
);

compile_and_execute_ir!(
    validate_ir_main_ret_ce_cast,
    main_ret_ce_cast,
    Vec::<String>::new(),
    1
);

#[cfg(target_arch = "x86_64")]
compile_and_execute_ir!(
    validate_ir_main_x86_cpuid,
    main_x86_cpuid,
    Vec::<String>::new(),
    1
);

compile_and_execute_ir!(
    validate_ir_main_spinlock,
    main_spinlock,
    Vec::<String>::new(),
    1
);

compile_and_execute_ir!(
    validate_ir_main_atomic_add,
    main_atomic_add,
    Vec::<String>::new(),
    1
);

compile_and_execute_ir!(
    validate_ir_main_global_zero_array,
    main_global_zero_array,
    Vec::<String>::new(),
    128
);

compile_and_execute_ir!(
    validate_ir_main_module_asm,
    main_module_asm,
    Vec::<String>::new(),
    24
);

compile_and_execute_ir!(
    validate_ir_main_special_section,
    main_special_section,
    Vec::<String>::new(),
    42
);

compile_and_execute_ir!(
    validate_ir_main_atomic_store,
    main_atomic_store,
    Vec::<String>::new(),
    42
);

compile_and_execute_ir!(
    validate_ir_main_atomic_load,
    main_atomic_load,
    Vec::<String>::new(),
    42 * 3
);
