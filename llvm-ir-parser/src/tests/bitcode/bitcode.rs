#![cfg(test)]

use crate::tests::common;

use std::io::Write;
use std::{fs, process};

use crate::bitcode;
use crate::bitcode::health_check::CheckHealth;

macro_rules! validate_ir {
    ($fn_name:ident,$test_name:ident) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            /* Read input file */
            let input = std::fs::read(format!("./tests_inputs/{}/test.bc", stringify!($test_name)))
                .unwrap();
            /* Create bitstream reader */
            let mut bitreader = bitcode::bitreader::BitReader::new(input);

            /* Parse bitcode file */
            let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Check health */
            assert!(bitcode.check_health().is_ok());

            /* Dump parsed IR */
            let _ = std::fs::create_dir("tests_outputs/");
            let output_path = format!("tests_outputs/{}.ll", stringify!($test_name));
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

validate_ir!(validate_ir_main_and, main_and);
validate_ir!(validate_ir_main_array_sum, main_array_sum);
validate_ir!(validate_ir_main_ashr_signed, main_ashr_signed);
validate_ir!(validate_ir_main_bubble_sort, main_bubble_sort);
validate_ir!(
    validate_ir_main_cmp_signed_eq_neg_one_neg_one,
    main_cmp_signed_eq_neg_one_neg_one
);
validate_ir!(
    validate_ir_main_cmp_signed_eq_one_one,
    main_cmp_signed_eq_one_one
);
validate_ir!(
    validate_ir_main_cmp_signed_eq_zero_zero,
    main_cmp_signed_eq_zero_zero
);
validate_ir!(
    validate_ir_main_cmp_signed_gt_one_zero,
    main_cmp_signed_gt_one_zero
);
validate_ir!(
    validate_ir_main_cmp_signed_lt_neg_one_one,
    main_cmp_signed_lt_neg_one_one
);
validate_ir!(
    validate_ir_main_cmp_signed_lt_neg_one_zero,
    main_cmp_signed_lt_neg_one_zero
);
validate_ir!(
    validate_ir_main_cmp_signed_lt_zero_one,
    main_cmp_signed_lt_zero_one
);
validate_ir!(
    validate_ir_main_cmp_signed_ne_neg_one_one,
    main_cmp_signed_ne_neg_one_one
);
validate_ir!(
    validate_ir_main_cmp_signed_ne_neg_one_zero,
    main_cmp_signed_ne_neg_one_zero
);
validate_ir!(
    validate_ir_main_cmp_signed_ne_one_neg_one,
    main_cmp_signed_ne_one_neg_one
);
validate_ir!(
    validate_ir_main_cmp_signed_ne_one_zero,
    main_cmp_signed_ne_one_zero
);
validate_ir!(
    validate_ir_main_cmp_signed_ne_zero_neg_one,
    main_cmp_signed_ne_zero_neg_one
);
validate_ir!(
    validate_ir_main_cmp_signed_ne_zero_one,
    main_cmp_signed_ne_zero_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_eq_neg_one_neg_one,
    main_cmp_unsigned_eq_neg_one_neg_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_eq_one_one,
    main_cmp_unsigned_eq_one_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_eq_zero_zero,
    main_cmp_unsigned_eq_zero_zero
);
validate_ir!(
    validate_ir_main_cmp_unsigned_gt_neg_one_one,
    main_cmp_unsigned_gt_neg_one_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_gt_neg_one_zero,
    main_cmp_unsigned_gt_neg_one_zero
);
validate_ir!(
    validate_ir_main_cmp_unsigned_gt_one_zero,
    main_cmp_unsigned_gt_one_zero
);
validate_ir!(
    validate_ir_main_cmp_unsigned_lt_one_neg_one,
    main_cmp_unsigned_lt_one_neg_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_lt_zero_neg_one,
    main_cmp_unsigned_lt_zero_neg_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_lt_zero_one,
    main_cmp_unsigned_lt_zero_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_ne_neg_one_one,
    main_cmp_unsigned_ne_neg_one_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_ne_neg_one_zero,
    main_cmp_unsigned_ne_neg_one_zero
);
validate_ir!(
    validate_ir_main_cmp_unsigned_ne_one_neg_one,
    main_cmp_unsigned_ne_one_neg_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_ne_one_zero,
    main_cmp_unsigned_ne_one_zero
);
validate_ir!(
    validate_ir_main_cmp_unsigned_ne_zero_neg_one,
    main_cmp_unsigned_ne_zero_neg_one
);
validate_ir!(
    validate_ir_main_cmp_unsigned_ne_zero_one,
    main_cmp_unsigned_ne_zero_one
);
validate_ir!(validate_ir_main_fake_init, main_fake_init);
validate_ir!(validate_ir_main_fibonacci, main_fibonacci);
validate_ir!(validate_ir_main_fn_ptr, main_fn_ptr);
validate_ir!(validate_ir_main_for_loop, main_for_loop);
validate_ir!(validate_ir_main_lshr_unsigned, main_lshr_unsigned);
validate_ir!(validate_ir_main_mul_signed, main_mul_signed);
validate_ir!(
    validate_ir_main_mul_signed_overflow,
    main_mul_signed_overflow
);
validate_ir!(
    validate_ir_main_mul_signed_underflow,
    main_mul_signed_underflow
);
validate_ir!(validate_ir_main_mul_unsigned, main_mul_unsigned);
validate_ir!(
    validate_ir_main_mul_unsigned_overflow,
    main_mul_unsigned_overflow
);
validate_ir!(validate_ir_main_nested_for_loop, main_nested_for_loop);
validate_ir!(validate_ir_main_or, main_or);
validate_ir!(validate_ir_main_phi, main_phi);
validate_ir!(validate_ir_main_recursive_add, main_recursive_add);
validate_ir!(validate_ir_main_return_argc, main_return_argc);
validate_ir!(validate_ir_main_return_array_3, main_return_array_3);
validate_ir!(validate_ir_main_return_fn, main_return_fn);
validate_ir!(validate_ir_main_return_global_var, main_return_global_var);
validate_ir!(validate_ir_main_return_if_argc, main_return_if_argc);
validate_ir!(validate_ir_main_sdiv, main_sdiv);
validate_ir!(validate_ir_main_shl_signed, main_shl_signed);
validate_ir!(validate_ir_main_shl_unsigned, main_shl_unsigned);
validate_ir!(validate_ir_main_srem, main_srem);
validate_ir!(validate_ir_main_struct_sum, main_struct_sum);
validate_ir!(validate_ir_main_sub_signed, main_sub_signed);
validate_ir!(
    validate_ir_main_sub_signed_overflow,
    main_sub_signed_overflow
);
validate_ir!(
    validate_ir_main_sub_signed_underflow,
    main_sub_signed_underflow
);
validate_ir!(validate_ir_main_sub_unsigned, main_sub_unsigned);
validate_ir!(
    validate_ir_main_sub_unsigned_underflow,
    main_sub_unsigned_underflow
);
validate_ir!(validate_ir_main_switch, main_switch);
validate_ir!(validate_ir_main_udiv, main_udiv);
validate_ir!(validate_ir_main_urem, main_urem);
validate_ir!(validate_ir_main_variadic_add_mul, main_variadic_add_mul);
validate_ir!(validate_ir_main_variadic_fn, main_variadic_fn);
validate_ir!(validate_ir_main_xor, main_xor);
validate_ir!(validate_ir_printf_hello_world, printf_hello_world);
validate_ir!(validate_ir_printf_integer, printf_integer);
validate_ir!(validate_ir_sprintf_hello_world, sprintf_hello_world);
validate_ir!(validate_ir_strcmp_eq, strcmp_eq);
validate_ir!(validate_ir_strcmp_ne, strcmp_ne);
validate_ir!(validate_ir_strlen, strlen);
validate_ir!(validate_ir_write_shared_library, write_shared_library);
validate_ir!(validate_ir_external_var, external_var);
validate_ir!(
    validate_ir_main_x86_inline_assembler,
    main_x86_inline_assembler
);
