#![cfg(test)]

extern crate std;

use std::fs;
use std::path::Path;
use std::string::String;
use std::vec::Vec;

use crate::jit::jit;
use crate::tests::common;

use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

macro_rules! jit {
    ($fn_name:ident, $test_name:ident, $version:expr, $args:expr, $exit_value:expr) => {
        #[test]
        fn $fn_name() {
            // Prepare (optional) logging
            common::init();

            // Get suffix based on version (dbg/opt/...)
            let version: Option<&str> = $version;
            let suffix = match version {
                Some(suffix) => std::format!("-{}", suffix),
                None => String::new(),
            };
            let ignore_metadata = version != Some("dbg");

            let input_bc_str =
                std::format!("./test_inputs/{}/test{}.bc", stringify!($test_name), suffix);
            let input_bc_path = Path::new(input_bc_str.as_str());

            let output_txt_str = std::format!("./test_outputs/{}.txt", stringify!($fn_name));
            let output_txt_path = Path::new(output_txt_str.as_str());

            // Read input file
            log::info!("{}: Read input file {}", stringify!($fn_name), input_bc_str);
            let input = fs::read(input_bc_path).expect("Unable to read input file");

            // Create bitstream reader
            log::info!("{}: Create bitstream reader", stringify!($fn_name));
            let bit_reader = BitReader::new(&input[..]);

            // Parse bitcode file
            log::info!("{}: Parse bitcode", stringify!($fn_name));
            let mut bitcode_reader = BitcodeReader::new(bit_reader, ignore_metadata);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.expect("Unable to process bitcode");

            // Open output file
            log::info!("{}: Open output file", stringify!($fn_name));
            let _ = fs::create_dir_all(
                output_txt_path
                    .parent()
                    .expect("Unable to create output directory"),
            );

            // Run JIT
            let args: &[&str] = $args;
            let mut args: Vec<&str> = Vec::from(args);
            args.insert(0, "test");
            let result = jit::userspace::test_execute(bitcode, &args[..]);
            match result {
                Ok(code) => assert!(code as u8 == $exit_value),
                Err(error) => panic!("Unable to execute JIT: {}", error),
            };

            // TODO: Compare output
        }
    };
}

jit!(main_return_42, main_return_42, None, &[], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_return_42_dbg, main_return_42, Some("dbg"), &[], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_return_42_opt, main_return_42, Some("opt"), &[], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_for_loop, main_for_loop, None, &[], 8);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_for_loop_dbg, main_for_loop, Some("dbg"), &[], 8);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_for_loop_opt, main_for_loop, Some("opt"), &[], 8);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_0, main_if_else, None, &[], 1);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_dbg_0, main_if_else, Some("dbg"), &[], 1);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_opt_0, main_if_else, Some("opt"), &[], 1);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_1, main_if_else, None, &["foo"], 2);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_dbg_1, main_if_else, Some("dbg"), &["foo"], 2);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_opt_1, main_if_else, Some("opt"), &["foo"], 2);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_if_else_2, main_if_else, None, &["foo", "bar"], 2);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_if_else_dbg_2,
    main_if_else,
    Some("dbg"),
    &["foo", "bar"],
    2
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_if_else_opt_2,
    main_if_else,
    Some("opt"),
    &["foo", "bar"],
    2
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_switch_0, main_switch, None, &[], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_switch_dbg_0, main_switch, Some("dbg"), &[], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_switch_opt_0, main_switch, Some("opt"), &[], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_switch_1, main_switch, None, &["foo"], 64);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_switch_dbg_1, main_switch, Some("dbg"), &["foo"], 64);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_switch_opt_1, main_switch, Some("opt"), &["foo"], 64);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_call, main_call, None, &[], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_call_dbg, main_call, Some("dbg"), &[], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_call_opt, main_call, Some("opt"), &[], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_return_argc_0, main_return_argc, None, &[], 1);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_return_argc_dbg_0,
    main_return_argc,
    Some("dbg"),
    &[],
    1
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_return_argc_opt_0,
    main_return_argc,
    Some("opt"),
    &[],
    1
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_return_argc_1,
    main_return_argc,
    None,
    &["foo", "bar"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_return_argc_dbg_1,
    main_return_argc,
    Some("dbg"),
    &["foo", "bar"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_return_argc_opt_1,
    main_return_argc,
    Some("opt"),
    &["foo", "bar"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_add, main_add, None, &["foo", "bar"], 6);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_add_dbg, main_add, Some("dbg"), &["foo", "bar"], 6);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_add_opt, main_add, Some("opt"), &["foo", "bar"], 6);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_sub, main_sub, None, &["foo", "bar"], 78);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_sub_dbg, main_sub, Some("dbg"), &["foo", "bar"], 78);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_sub_opt, main_sub, Some("opt"), &["foo", "bar"], 78);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_mul, main_mul, None, &["foo", "bar"], 189);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_mul_dbg, main_mul, Some("dbg"), &["foo", "bar"], 189);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_mul_opt, main_mul, Some("opt"), &["foo", "bar"], 189);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_or, main_or, None, &["foo"], 11);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_or_dbg, main_or, Some("dbg"), &["foo"], 11);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_or_opt, main_or, Some("opt"), &["foo"], 11);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_xor, main_xor, None, &["foo"], 11);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_xor_dbg, main_xor, Some("dbg"), &["foo"], 11);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_xor_opt, main_xor, Some("opt"), &["foo"], 11);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_array, main_array, None, &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_array_dbg, main_array, Some("dbg"), &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_array_opt, main_array, Some("opt"), &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_struct, main_struct, None, &["foo"], 74);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_struct_dbg, main_struct, Some("dbg"), &["foo"], 74);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_struct_opt, main_struct, Some("opt"), &["foo"], 74);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_trunc, main_trunc, None, &["foo"], 0xc2);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_trunc_dbg, main_trunc, Some("dbg"), &["foo"], 0xc2);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_trunc_opt, main_trunc, Some("opt"), &["foo"], 0xc2);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_fibonacci, main_fibonacci, None, &["foo"], 55);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_fibonacci_dbg,
    main_fibonacci,
    Some("dbg"),
    &["foo"],
    55
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_fibonacci_opt,
    main_fibonacci,
    Some("opt"),
    &["foo"],
    55
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_global_var, main_global_var, None, &["foo"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_dbg,
    main_global_var,
    Some("dbg"),
    &["foo"],
    42
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_opt,
    main_global_var,
    Some("opt"),
    &["foo"],
    42
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_array,
    main_global_var_array,
    None,
    &["foo"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_array_dbg,
    main_global_var_array,
    Some("dbg"),
    &["foo"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_array_opt,
    main_global_var_array,
    Some("opt"),
    &["foo"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_struct,
    main_global_var_struct,
    None,
    &["foo"],
    6
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_struct_dbg,
    main_global_var_struct,
    Some("dbg"),
    &["foo"],
    6
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_global_var_struct_opt,
    main_global_var_struct,
    Some("opt"),
    &["foo"],
    6
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_fn_ptr, main_fn_ptr, None, &["foo"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_fn_ptr_dbg, main_fn_ptr, Some("dbg"), &["foo"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_fn_ptr_opt, main_fn_ptr, Some("opt"), &["foo"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_memcpy, intrinsic_memcpy, None, &["foo"], 55);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_memcpy_dbg,
    intrinsic_memcpy,
    Some("dbg"),
    &["foo"],
    55
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_memcpy_opt,
    intrinsic_memcpy,
    Some("opt"),
    &["foo"],
    55
);

#[cfg(not(feature = "interpreter-only"))]
jit!(bubble_sort_generic, bubble_sort_generic, None, &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    bubble_sort_generic_dbg,
    bubble_sort_generic,
    Some("dbg"),
    &["foo"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    bubble_sort_generic_opt,
    bubble_sort_generic,
    Some("opt"),
    &["foo"],
    3
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strlen, main_strlen, None, &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strlen_dbg, main_strlen, Some("dbg"), &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strlen_opt, main_strlen, Some("opt"), &["foo"], 3);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strlen_extended,
    main_strlen_extended,
    None,
    &["foo", "bar", "baz"],
    9
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strlen_extended_dbg,
    main_strlen_extended,
    Some("dbg"),
    &["foo", "bar", "baz"],
    9
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strlen_extended_opt,
    main_strlen_extended,
    Some("opt"),
    &["foo", "bar", "baz"],
    9
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strcmp_0, main_strcmp, None, &[], 254);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strcmp_0_dbg, main_strcmp, Some("dbg"), &[], 254);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strcmp_0_opt, main_strcmp, Some("opt"), &[], 254);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strcmp_1, main_strcmp, None, &["123", "321"], 255);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strcmp_1_dbg,
    main_strcmp,
    Some("dbg"),
    &["123", "321"],
    255
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strcmp_1_opt,
    main_strcmp,
    Some("opt"),
    &["123", "321"],
    255
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strcmp_2, main_strcmp, None, &["321", "123"], 1);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strcmp_2_dbg,
    main_strcmp,
    Some("dbg"),
    &["321", "123"],
    1
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strcmp_2_opt,
    main_strcmp,
    Some("opt"),
    &["321", "123"],
    1
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_strcmp_3, main_strcmp, None, &["123", "123"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strcmp_3_dbg,
    main_strcmp,
    Some("dbg"),
    &["123", "123"],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_strcmp_3_opt,
    main_strcmp,
    Some("opt"),
    &["123", "123"],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_0, atoi, None, &["0"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_0_dbg, atoi, Some("dbg"), &["0"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_0_opt, atoi, Some("opt"), &["0"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_1, atoi, None, &["42"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_1_dbg, atoi, Some("dbg"), &["42"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_1_opt, atoi, Some("opt"), &["42"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_2, atoi, None, &["-2"], 254);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_2_dbg, atoi, Some("dbg"), &["-2"], 254);

#[cfg(not(feature = "interpreter-only"))]
jit!(atoi_2_opt, atoi, Some("opt"), &["-2"], 254);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_div, main_div, None, &["1", "2", "3",], 8);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_div_dbg, main_div, Some("dbg"), &["1", "2", "3",], 8);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_div_opt, main_div, Some("opt"), &["1", "2", "3",], 8);

#[cfg(not(feature = "interpreter-only"))]
jit!(jitty_spinlock, jitty_spinlock, None, &[], 156);
#[cfg(not(feature = "interpreter-only"))]
jit!(jitty_spinlock_dbg, jitty_spinlock, Some("dbg"), &[], 156);
#[cfg(not(feature = "interpreter-only"))]
jit!(jitty_spinlock_opt, jitty_spinlock, Some("opt"), &[], 156);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_spilling, main_spilling, None, &[], 120);

#[cfg(not(feature = "interpreter-only"))]
jit!(parameter_on_stack, parameter_on_stack, None, &[], 36);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    parameter_on_stack_dbg,
    parameter_on_stack,
    Some("dbg"),
    &[],
    36
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    parameter_on_stack_opt,
    parameter_on_stack,
    Some("opt"),
    &[],
    36
);

#[cfg(not(feature = "interpreter-only"))]
jit!(var_args, var_args, None, &[], 36);

#[cfg(not(feature = "interpreter-only"))]
jit!(var_args_dbg, var_args, Some("dbg"), &[], 36);

// TODO: Error in Linear Scan
// #[cfg(not(feature="interpreter-only"))]
// jit!(var_args_opt, var_args, Some("opt"), &[], 36);

#[cfg(not(feature = "interpreter-only"))]
jit!(jitty_ticketlock, jitty_ticketlock, None, &[], 156);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_ticketlock_dbg,
    jitty_ticketlock,
    Some("dbg"),
    &[],
    156
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_ticketlock_opt,
    jitty_ticketlock,
    Some("opt"),
    &[],
    156
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    var_args_stack_alignment,
    var_args_stack_alignment,
    None,
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    var_args_stack_alignment_dbg,
    var_args_stack_alignment,
    Some("dbg"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    var_args_stack_alignment_opt,
    var_args_stack_alignment,
    Some("opt"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_assert, main_assert, None, &["42"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_assert_dbg, main_assert, Some("dbg"), &["42"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_assert_opt, main_assert, Some("opt"), &["42"], 42);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_callbacks_0, main_callbacks, None, &[], 4);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_callbacks_dbg_0, main_callbacks, Some("dbg"), &[], 4);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_callbacks_opt_0, main_callbacks, Some("opt"), &[], 4);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_callbacks_1, main_callbacks, None, &["foo"], 9);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_callbacks_dbg_1,
    main_callbacks,
    Some("dbg"),
    &["foo"],
    9
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_callbacks_opt_1,
    main_callbacks,
    Some("opt"),
    &["foo"],
    9
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_128_byte_reg, main_128_byte_reg, None, &[], 66);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_128_byte_reg_dbg,
    main_128_byte_reg,
    Some("dbg"),
    &[],
    66
);

// TODO: Requires support for aggregated constants in parser
// #[cfg(not(feature="interpreter-only"))]
// jit!(main_128_byte_reg_opt, main_128_byte_reg, Some("opt"), &[], 66);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_memset, intrinsic_memset, None, &["foo"], 10);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_memset_dbg,
    intrinsic_memset,
    Some("dbg"),
    &["foo"],
    10
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_memset_opt,
    intrinsic_memset,
    Some("opt"),
    &["foo"],
    10
);

// TODO: Requires redirecting stdout/stderr
// #[cfg(not(feature="interpreter-only"))]
// jit!(atomic_fn, atomic_fn, None, &["foo"], 0);
//
// #[cfg(not(feature="interpreter-only"))]
// jit!(atomic_fn_dbg, atomic_fn, Some("dbg"), &["foo"], 0);
//
// #[cfg(not(feature="interpreter-only"))]
// jit!(atomic_fn_opt, atomic_fn, Some("opt"), &["foo"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_int_ptr_casts, main_int_ptr_casts, None, &["42"], 2);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_int_ptr_casts_dbg,
    main_int_ptr_casts,
    Some("dbg"),
    &["42"],
    2
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_int_ptr_casts_opt,
    main_int_ptr_casts,
    Some("opt"),
    &["42"],
    2
);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_add_sub, atomic_add_sub, None, &[], 4);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_add_sub_dbg, atomic_add_sub, Some("dbg"), &[], 4);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_add_sub_opt, atomic_add_sub, Some("opt"), &[], 4);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_or, atomic_or, None, &[], 127);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_or_dbg, atomic_or, Some("dbg"), &[], 127);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_ptr_constants, main_ptr_constants, None, &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_ptr_constants_dbg,
    main_ptr_constants,
    Some("dbg"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    main_ptr_constants_opt,
    main_ptr_constants,
    Some("opt"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_nested_call, main_nested_call, None::<&str>, &[], 5);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_nested_call_dbg, main_nested_call, Some("dbg"), &[], 5);

#[cfg(not(feature = "interpreter-only"))]
jit!(main_nested_call_opt, main_nested_call, Some("opt"), &[], 5);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_struct_thread,
    jitty_struct_thread,
    None::<&str>,
    &["foo"],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_struct_thread_dbg,
    jitty_struct_thread,
    Some("dbg"),
    &["foo"],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_struct_thread_opt,
    jitty_struct_thread,
    Some("opt"),
    &["foo"],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_proc_fs_lookup,
    jitty_proc_fs_lookup,
    None::<&str>,
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_proc_fs_lookup_dbg,
    jitty_proc_fs_lookup,
    Some("dbg"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    jitty_proc_fs_lookup_opt,
    jitty_proc_fs_lookup,
    Some("opt"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_returnaddress,
    intrinsic_returnaddress,
    None::<&str>,
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_returnaddress_dbg,
    intrinsic_returnaddress,
    Some("dbg"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(
    intrinsic_returnaddress_opt,
    intrinsic_returnaddress,
    Some("opt"),
    &[],
    0
);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_clz, intrinsic_clz, None::<&str>, &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_clz_dbg, intrinsic_clz, Some("dbg"), &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_clz_opt, intrinsic_clz, Some("opt"), &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_ffs, intrinsic_ffs, None::<&str>, &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_ffs_dbg, intrinsic_ffs, Some("dbg"), &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(intrinsic_ffs_opt, intrinsic_ffs, Some("opt"), &[], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_fence, atomic_fence, None, &["foo"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_fence_dbg, atomic_fence, Some("dbg"), &["foo"], 0);

#[cfg(not(feature = "interpreter-only"))]
jit!(atomic_fence_opt, atomic_fence, Some("opt"), &["foo"], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_adpcm_dec, tacle_adpcm_dec, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_adpcm_enc, tacle_adpcm_enc, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_ammunition, tacle_ammunition, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_anagram, tacle_anagram, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(
    tacle_cjpeg_transupp,
    tacle_cjpeg_transupp,
    None::<&str>,
    &[],
    0
);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_g723_enc, tacle_g723_enc, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_gsm_enc, tacle_gsm_enc, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_gsm_dec, tacle_gsm_dec, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_cjpeg_wrbmp, tacle_cjpeg_wrbmp, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_dijkstra, tacle_dijkstra, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_huff_dec, tacle_huff_dec, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_huff_enc, tacle_huff_enc, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_petrinet, tacle_petrinet, None::<&str>, &[], 0);
#[cfg(not(feature = "interpreter-only"))]
jit!(tacle_statemate, tacle_statemate, None::<&str>, &[], 0);
