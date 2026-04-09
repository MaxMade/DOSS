#![cfg(test)]

extern crate std;

use std::fs;
use std::io;
use std::io::BufRead;
use std::path::Path;
use std::string::String;
use std::vec::Vec;

use crate::compiler::compiler::CompilerConfiguration;
use crate::env::libc::test_output::TEST_OUTPUT;
use crate::jit::jit;
use crate::tests::common;
use crate::tests::common::Version;

use alloc::string::ToString;
use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

fn __jit(
    fn_name: &'static str,
    test_name: &'static str,
    version: Version,
    args: &[&'static str],
    exit_value: i32,
    interpreter_only: bool,
    static_call: bool,
) {
    // Prepare (optional) logging
    common::init();

    // Get suffix based on version (dbg/opt/...)
    let ignore_metadata = match version {
        Version::Debug => false,
        Version::Default | Version::Optimized => true,
    };
    let suffix = match version {
        Version::Default => "",
        Version::Debug => "-dbg",
        Version::Optimized => "-opt",
    };

    let input_bc_str = std::format!("./test_inputs/{}/test{}.bc", test_name, suffix);
    let input_bc_path = Path::new(input_bc_str.as_str());

    // Read input file
    log::info!("{}: Read input file {}", fn_name, input_bc_str);
    let input = fs::read(input_bc_path).expect("Unable to read input file");

    // Create bitstream reader
    log::info!("{}: Create bitstream reader", fn_name);
    let bit_reader = BitReader::new(&input[..]);

    // Parse bitcode file
    log::info!("{}: Parse bitcode", fn_name);
    let mut bitcode_reader = BitcodeReader::new(bit_reader, ignore_metadata);
    let bitcode = bitcode_reader.parse();
    assert!(bitcode.is_ok());
    let bitcode = bitcode.expect("Unable to process bitcode");

    // Run JIT
    let mut args: Vec<&str> = Vec::from(args);
    args.insert(0, "test");
    let mut compiler_config = CompilerConfiguration::default();
    compiler_config.interpreter_only = interpreter_only;
    compiler_config.static_call = static_call;
    let result = jit::userspace::execute(bitcode, &args[..], &compiler_config);
    match result {
        Ok(code) => assert_eq!(code as u8, exit_value as u8),
        Err(error) => panic!("Unable to execute JIT: {}", error),
    };

    // Compare output
    let got_output: Vec<String> = TEST_OUTPUT
        .lock()
        .split_inclusive('\n')
        .map(|s| s.trim().to_string())
        .collect();

    let input_txt_str = std::format!("./test_inputs/{}/stdout.txt", test_name);
    let input_txt_path = Path::new(input_txt_str.as_str());
    let expected_output_file = fs::OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .open(input_txt_path)
        .unwrap();
    let expected_output_file_reader = io::BufReader::new(expected_output_file);
    let expected_output: Vec<String> = expected_output_file_reader
        .lines()
        .map(|l| l.unwrap())
        .collect();

    common::compare_output_lines(expected_output.iter(), got_output.iter());
}

macro_rules! jit {
    ($fn_name:ident, $test_name:expr, $version:expr, $args:expr, $exit_value:expr, $interpreter_only:expr, $static_call:expr) => {
        #[test]
        fn $fn_name() {
            __jit(
                stringify!($fn_name),
                $test_name,
                $version,
                $args,
                $exit_value,
                $interpreter_only,
                $static_call,
            );
        }
    };
}

jit!(
    main_return_42,
    "main_return_42",
    Version::Default,
    &[],
    42,
    false,
    false
);

jit!(
    main_return_42_dbg,
    "main_return_42",
    Version::Debug,
    &[],
    42,
    false,
    false
);

jit!(
    main_return_42_opt,
    "main_return_42",
    Version::Optimized,
    &[],
    42,
    false,
    false
);

jit!(
    main_for_loop,
    "main_for_loop",
    Version::Default,
    &[],
    8,
    false,
    false
);

jit!(
    main_for_loop_dbg,
    "main_for_loop",
    Version::Debug,
    &[],
    8,
    false,
    false
);

jit!(
    main_for_loop_opt,
    "main_for_loop",
    Version::Optimized,
    &[],
    8,
    false,
    false
);

jit!(
    main_if_else_0,
    "main_if_else",
    Version::Default,
    &[],
    1,
    false,
    false
);

jit!(
    main_if_else_dbg_0,
    "main_if_else",
    Version::Debug,
    &[],
    1,
    false,
    false
);

jit!(
    main_if_else_opt_0,
    "main_if_else",
    Version::Optimized,
    &[],
    1,
    false,
    false
);

jit!(
    main_if_else_1,
    "main_if_else",
    Version::Default,
    &["foo"],
    2,
    false,
    false
);

jit!(
    main_if_else_dbg_1,
    "main_if_else",
    Version::Debug,
    &["foo"],
    2,
    false,
    false
);

jit!(
    main_if_else_opt_1,
    "main_if_else",
    Version::Optimized,
    &["foo"],
    2,
    false,
    false
);

jit!(
    main_if_else_2,
    "main_if_else",
    Version::Default,
    &["foo", "bar"],
    2,
    false,
    false
);

jit!(
    main_if_else_dbg_2,
    "main_if_else",
    Version::Debug,
    &["foo", "bar"],
    2,
    false,
    false
);

jit!(
    main_if_else_opt_2,
    "main_if_else",
    Version::Optimized,
    &["foo", "bar"],
    2,
    false,
    false
);

jit!(
    main_switch_0,
    "main_switch",
    Version::Default,
    &[],
    42,
    false,
    false
);

jit!(
    main_switch_dbg_0,
    "main_switch",
    Version::Debug,
    &[],
    42,
    false,
    false
);

jit!(
    main_switch_opt_0,
    "main_switch",
    Version::Optimized,
    &[],
    42,
    false,
    false
);

jit!(
    main_switch_1,
    "main_switch",
    Version::Default,
    &["foo"],
    64,
    false,
    false
);

jit!(
    main_switch_dbg_1,
    "main_switch",
    Version::Debug,
    &["foo"],
    64,
    false,
    false
);

jit!(
    main_switch_opt_1,
    "main_switch",
    Version::Optimized,
    &["foo"],
    64,
    false,
    false
);

jit!(
    main_call,
    "main_call",
    Version::Default,
    &[],
    3,
    false,
    false
);

jit!(
    main_call_dbg,
    "main_call",
    Version::Debug,
    &[],
    3,
    false,
    false
);

jit!(
    main_call_opt,
    "main_call",
    Version::Optimized,
    &[],
    3,
    false,
    false
);

jit!(
    main_return_argc_0,
    "main_return_argc",
    Version::Default,
    &[],
    1,
    false,
    false
);

jit!(
    main_return_argc_dbg_0,
    "main_return_argc",
    Version::Debug,
    &[],
    1,
    false,
    false
);

jit!(
    main_return_argc_opt_0,
    "main_return_argc",
    Version::Optimized,
    &[],
    1,
    false,
    false
);

jit!(
    main_return_argc_1,
    "main_return_argc",
    Version::Default,
    &["foo", "bar"],
    3,
    false,
    false
);

jit!(
    main_return_argc_dbg_1,
    "main_return_argc",
    Version::Debug,
    &["foo", "bar"],
    3,
    false,
    false
);

jit!(
    main_return_argc_opt_1,
    "main_return_argc",
    Version::Optimized,
    &["foo", "bar"],
    3,
    false,
    false
);

jit!(
    main_add,
    "main_add",
    Version::Default,
    &["foo", "bar"],
    6,
    false,
    false
);

jit!(
    main_add_dbg,
    "main_add",
    Version::Debug,
    &["foo", "bar"],
    6,
    false,
    false
);

jit!(
    main_add_opt,
    "main_add",
    Version::Optimized,
    &["foo", "bar"],
    6,
    false,
    false
);

jit!(
    main_sub,
    "main_sub",
    Version::Default,
    &["foo", "bar"],
    78,
    false,
    false
);

jit!(
    main_sub_dbg,
    "main_sub",
    Version::Debug,
    &["foo", "bar"],
    78,
    false,
    false
);

jit!(
    main_sub_opt,
    "main_sub",
    Version::Optimized,
    &["foo", "bar"],
    78,
    false,
    false
);

jit!(
    main_mul,
    "main_mul",
    Version::Default,
    &["foo", "bar"],
    189,
    false,
    false
);

jit!(
    main_mul_dbg,
    "main_mul",
    Version::Debug,
    &["foo", "bar"],
    189,
    false,
    false
);

jit!(
    main_mul_opt,
    "main_mul",
    Version::Optimized,
    &["foo", "bar"],
    189,
    false,
    false
);

jit!(
    main_or,
    "main_or",
    Version::Default,
    &["foo"],
    11,
    false,
    false
);

jit!(
    main_or_dbg,
    "main_or",
    Version::Debug,
    &["foo"],
    11,
    false,
    false
);

jit!(
    main_or_opt,
    "main_or",
    Version::Optimized,
    &["foo"],
    11,
    false,
    false
);

jit!(
    main_xor,
    "main_xor",
    Version::Default,
    &["foo"],
    11,
    false,
    false
);

jit!(
    main_xor_dbg,
    "main_xor",
    Version::Debug,
    &["foo"],
    11,
    false,
    false
);

jit!(
    main_xor_opt,
    "main_xor",
    Version::Optimized,
    &["foo"],
    11,
    false,
    false
);

jit!(
    main_array,
    "main_array",
    Version::Default,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_array_dbg,
    "main_array",
    Version::Debug,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_array_opt,
    "main_array",
    Version::Optimized,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_struct,
    "main_struct",
    Version::Default,
    &["foo"],
    74,
    false,
    false
);

jit!(
    main_struct_dbg,
    "main_struct",
    Version::Debug,
    &["foo"],
    74,
    false,
    false
);

jit!(
    main_struct_opt,
    "main_struct",
    Version::Optimized,
    &["foo"],
    74,
    false,
    false
);

jit!(
    main_trunc,
    "main_trunc",
    Version::Default,
    &["foo"],
    0xc2,
    false,
    false
);

jit!(
    main_trunc_dbg,
    "main_trunc",
    Version::Debug,
    &["foo"],
    0xc2,
    false,
    false
);

jit!(
    main_trunc_opt,
    "main_trunc",
    Version::Optimized,
    &["foo"],
    0xc2,
    false,
    false
);

jit!(
    main_fibonacci,
    "main_fibonacci",
    Version::Default,
    &["foo"],
    55,
    false,
    false
);

jit!(
    main_fibonacci_dbg,
    "main_fibonacci",
    Version::Debug,
    &["foo"],
    55,
    false,
    false
);

jit!(
    main_fibonacci_opt,
    "main_fibonacci",
    Version::Optimized,
    &["foo"],
    55,
    false,
    false
);

jit!(
    main_global_var,
    "main_global_var",
    Version::Default,
    &["foo"],
    42,
    false,
    false
);

jit!(
    main_global_var_dbg,
    "main_global_var",
    Version::Debug,
    &["foo"],
    42,
    false,
    false
);

jit!(
    main_global_var_opt,
    "main_global_var",
    Version::Optimized,
    &["foo"],
    42,
    false,
    false
);

jit!(
    main_global_var_array,
    "main_global_var_array",
    Version::Default,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_global_var_array_dbg,
    "main_global_var_array",
    Version::Debug,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_global_var_array_opt,
    "main_global_var_array",
    Version::Optimized,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_global_var_struct,
    "main_global_var_struct",
    Version::Default,
    &["foo"],
    6,
    false,
    false
);

jit!(
    main_global_var_struct_dbg,
    "main_global_var_struct",
    Version::Debug,
    &["foo"],
    6,
    false,
    false
);

jit!(
    main_global_var_struct_opt,
    "main_global_var_struct",
    Version::Optimized,
    &["foo"],
    6,
    false,
    false
);

jit!(
    main_fn_ptr,
    "main_fn_ptr",
    Version::Default,
    &["foo"],
    42,
    false,
    false
);

jit!(
    main_fn_ptr_dbg,
    "main_fn_ptr",
    Version::Debug,
    &["foo"],
    42,
    false,
    false
);

jit!(
    main_fn_ptr_opt,
    "main_fn_ptr",
    Version::Optimized,
    &["foo"],
    42,
    false,
    false
);

jit!(
    intrinsic_memcpy,
    "intrinsic_memcpy",
    Version::Default,
    &["foo"],
    55,
    false,
    false
);

jit!(
    intrinsic_memcpy_dbg,
    "intrinsic_memcpy",
    Version::Debug,
    &["foo"],
    55,
    false,
    false
);

jit!(
    intrinsic_memcpy_opt,
    "intrinsic_memcpy",
    Version::Optimized,
    &["foo"],
    55,
    false,
    false
);

jit!(
    bubble_sort_generic,
    "bubble_sort_generic",
    Version::Default,
    &["foo"],
    3,
    false,
    false
);

jit!(
    bubble_sort_generic_dbg,
    "bubble_sort_generic",
    Version::Debug,
    &["foo"],
    3,
    false,
    false
);

jit!(
    bubble_sort_generic_opt,
    "bubble_sort_generic",
    Version::Optimized,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_strlen,
    "main_strlen",
    Version::Default,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_strlen_dbg,
    "main_strlen",
    Version::Debug,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_strlen_opt,
    "main_strlen",
    Version::Optimized,
    &["foo"],
    3,
    false,
    false
);

jit!(
    main_strlen_extended,
    "main_strlen_extended",
    Version::Default,
    &["foo", "bar", "baz"],
    9,
    false,
    false
);

jit!(
    main_strlen_extended_dbg,
    "main_strlen_extended",
    Version::Debug,
    &["foo", "bar", "baz"],
    9,
    false,
    false
);

jit!(
    main_strlen_extended_opt,
    "main_strlen_extended",
    Version::Optimized,
    &["foo", "bar", "baz"],
    9,
    false,
    false
);

jit!(
    main_strcmp_0,
    "main_strcmp",
    Version::Default,
    &[],
    254,
    false,
    false
);

jit!(
    main_strcmp_0_dbg,
    "main_strcmp",
    Version::Debug,
    &[],
    254,
    false,
    false
);

jit!(
    main_strcmp_0_opt,
    "main_strcmp",
    Version::Optimized,
    &[],
    254,
    false,
    false
);

jit!(
    main_strcmp_1,
    "main_strcmp",
    Version::Default,
    &["123", "321"],
    255,
    false,
    false
);

jit!(
    main_strcmp_1_dbg,
    "main_strcmp",
    Version::Debug,
    &["123", "321"],
    255,
    false,
    false
);

jit!(
    main_strcmp_1_opt,
    "main_strcmp",
    Version::Optimized,
    &["123", "321"],
    255,
    false,
    false
);

jit!(
    main_strcmp_2,
    "main_strcmp",
    Version::Default,
    &["321", "123"],
    1,
    false,
    false
);

jit!(
    main_strcmp_2_dbg,
    "main_strcmp",
    Version::Debug,
    &["321", "123"],
    1,
    false,
    false
);

jit!(
    main_strcmp_2_opt,
    "main_strcmp",
    Version::Optimized,
    &["321", "123"],
    1,
    false,
    false
);

jit!(
    main_strcmp_3,
    "main_strcmp",
    Version::Default,
    &["123", "123"],
    0,
    false,
    false
);

jit!(
    main_strcmp_3_dbg,
    "main_strcmp",
    Version::Debug,
    &["123", "123"],
    0,
    false,
    false
);

jit!(
    main_strcmp_3_opt,
    "main_strcmp",
    Version::Optimized,
    &["123", "123"],
    0,
    false,
    false
);

jit!(atoi_0, "atoi", Version::Default, &["0"], 0, false, false);

jit!(atoi_0_dbg, "atoi", Version::Debug, &["0"], 0, false, false);

jit!(
    atoi_0_opt,
    "atoi",
    Version::Optimized,
    &["0"],
    0,
    false,
    false
);

jit!(atoi_1, "atoi", Version::Default, &["42"], 42, false, false);

jit!(
    atoi_1_dbg,
    "atoi",
    Version::Debug,
    &["42"],
    42,
    false,
    false
);

jit!(
    atoi_1_opt,
    "atoi",
    Version::Optimized,
    &["42"],
    42,
    false,
    false
);

jit!(atoi_2, "atoi", Version::Default, &["-2"], 254, false, false);

jit!(
    atoi_2_dbg,
    "atoi",
    Version::Debug,
    &["-2"],
    254,
    false,
    false
);

jit!(
    atoi_2_opt,
    "atoi",
    Version::Optimized,
    &["-2"],
    254,
    false,
    false
);

jit!(
    main_div,
    "main_div",
    Version::Default,
    &["1", "2", "3",],
    8,
    false,
    false
);

jit!(
    main_div_dbg,
    "main_div",
    Version::Debug,
    &["1", "2", "3",],
    8,
    false,
    false
);

jit!(
    main_div_opt,
    "main_div",
    Version::Optimized,
    &["1", "2", "3",],
    8,
    false,
    false
);

jit!(
    jitty_spinlock,
    "jitty_spinlock",
    Version::Default,
    &[],
    156,
    false,
    false
);

jit!(
    jitty_spinlock_dbg,
    "jitty_spinlock",
    Version::Debug,
    &[],
    156,
    false,
    false
);

jit!(
    jitty_spinlock_opt,
    "jitty_spinlock",
    Version::Optimized,
    &[],
    156,
    false,
    false
);

jit!(
    main_spilling,
    "main_spilling",
    Version::Default,
    &[],
    120,
    false,
    false
);

jit!(
    parameter_on_stack,
    "parameter_on_stack",
    Version::Default,
    &[],
    36,
    false,
    false
);

jit!(
    parameter_on_stack_dbg,
    "parameter_on_stack",
    Version::Debug,
    &[],
    36,
    false,
    false
);

jit!(
    parameter_on_stack_opt,
    "parameter_on_stack",
    Version::Optimized,
    &[],
    36,
    false,
    false
);

jit!(
    var_args,
    "var_args",
    Version::Default,
    &[],
    36,
    false,
    false
);

jit!(
    var_args_dbg,
    "var_args",
    Version::Debug,
    &[],
    36,
    false,
    false
);

// TODO: Error in Linear Scan
//
// jit!(var_args_opt, "var_args", Version::Optimized, &[], 36, false, false);

jit!(
    jitty_ticketlock,
    "jitty_ticketlock",
    Version::Default,
    &[],
    156,
    false,
    false
);

jit!(
    jitty_ticketlock_dbg,
    "jitty_ticketlock",
    Version::Debug,
    &[],
    156,
    false,
    false
);

jit!(
    jitty_ticketlock_opt,
    "jitty_ticketlock",
    Version::Optimized,
    &[],
    156,
    false,
    false
);

jit!(
    var_args_stack_alignment,
    "var_args_stack_alignment",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    var_args_stack_alignment_dbg,
    "var_args_stack_alignment",
    Version::Debug,
    &[],
    0,
    false,
    false
);

jit!(
    var_args_stack_alignment_opt,
    "var_args_stack_alignment",
    Version::Optimized,
    &[],
    0,
    false,
    false
);

jit!(
    libc_printf,
    "libc_printf",
    Version::Default,
    &[],
    31,
    false,
    false
);

jit!(
    libc_printf_dbg,
    "libc_printf",
    Version::Debug,
    &[],
    31,
    false,
    false
);

jit!(
    libc_printf_opt,
    "libc_printf",
    Version::Optimized,
    &[],
    31,
    false,
    false
);

jit!(
    list,
    "list",
    Version::Default,
    &[
        "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s", "a1",
        "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f", "b", "c",
        "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4", "g0", "g1",
        "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2", "g2", "g3", "a3",
        "g3", "c"
    ],
    0,
    false,
    false
);

jit!(
    list_dbg,
    "list",
    Version::Debug,
    &[
        "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s", "a1",
        "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f", "b", "c",
        "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4", "g0", "g1",
        "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2", "g2", "g3", "a3",
        "g3", "c"
    ],
    0,
    false,
    false
);

jit!(
    list_opt,
    "list",
    Version::Optimized,
    &[
        "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s", "a1",
        "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f", "b", "c",
        "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4", "g0", "g1",
        "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2", "g2", "g3", "a3",
        "g3", "c"
    ],
    0,
    false,
    false
);

jit!(
    jitty_printf,
    "jitty_printf",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    jitty_printf_dbg,
    "jitty_printf",
    Version::Debug,
    &[],
    0,
    false,
    false
);

// TODO: Requires support for additional attributes in parser
// compile_asm!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, false);

jit!(
    libc_fprintf,
    "libc_fprintf",
    Version::Default,
    &["foo", "bar"],
    0,
    false,
    false
);

jit!(
    libc_fprintf_dbg,
    "libc_fprintf",
    Version::Debug,
    &["foo", "bar"],
    0,
    false,
    false
);

jit!(
    libc_fprintf_opt,
    "libc_fprintf",
    Version::Optimized,
    &["foo", "bar"],
    0,
    false,
    false
);

jit!(
    main_assert,
    "main_assert",
    Version::Default,
    &["42"],
    42,
    false,
    false
);

jit!(
    main_assert_dbg,
    "main_assert",
    Version::Debug,
    &["42"],
    42,
    false,
    false
);

jit!(
    main_assert_opt,
    "main_assert",
    Version::Optimized,
    &["42"],
    42,
    false,
    false
);

jit!(
    main_callbacks_0,
    "main_callbacks",
    Version::Default,
    &[],
    4,
    false,
    false
);

jit!(
    main_callbacks_dbg_0,
    "main_callbacks",
    Version::Debug,
    &[],
    4,
    false,
    false
);

jit!(
    main_callbacks_opt_0,
    "main_callbacks",
    Version::Optimized,
    &[],
    4,
    false,
    false
);

jit!(
    main_callbacks_1,
    "main_callbacks",
    Version::Default,
    &["foo"],
    9,
    false,
    false
);

jit!(
    main_callbacks_dbg_1,
    "main_callbacks",
    Version::Debug,
    &["foo"],
    9,
    false,
    false
);

jit!(
    main_callbacks_opt_1,
    "main_callbacks",
    Version::Optimized,
    &["foo"],
    9,
    false,
    false
);

jit!(
    main_128_byte_reg,
    "main_128_byte_reg",
    Version::Default,
    &[],
    66,
    false,
    false
);

jit!(
    main_128_byte_reg_dbg,
    "main_128_byte_reg",
    Version::Debug,
    &[],
    66,
    false,
    false
);

// TODO: Requires support for aggregated constants in parser
//
// jit!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, false, false);

jit!(
    intrinsic_memset,
    "intrinsic_memset",
    Version::Default,
    &["foo"],
    10,
    false,
    false
);

jit!(
    intrinsic_memset_dbg,
    "intrinsic_memset",
    Version::Debug,
    &["foo"],
    10,
    false,
    false
);

jit!(
    intrinsic_memset_opt,
    "intrinsic_memset",
    Version::Optimized,
    &["foo"],
    10,
    false,
    false
);

// TODO: Requires redirecting stdout/stderr
//
// jit!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, false, false);
//
//
// jit!(atomic_fn_dbg, "atomic_fn", Version::Debug, &["foo"], 0, false, false);
//
//
// jit!(atomic_fn_opt, "atomic_fn", Version::Optimized, &["foo"], 0, false, false);

jit!(
    main_int_ptr_casts,
    "main_int_ptr_casts",
    Version::Default,
    &["42"],
    2,
    false,
    false
);

jit!(
    main_int_ptr_casts_dbg,
    "main_int_ptr_casts",
    Version::Debug,
    &["42"],
    2,
    false,
    false
);

jit!(
    main_int_ptr_casts_opt,
    "main_int_ptr_casts",
    Version::Optimized,
    &["42"],
    2,
    false,
    false
);

jit!(
    atomic_add_sub,
    "atomic_add_sub",
    Version::Default,
    &[],
    4,
    false,
    false
);

jit!(
    atomic_add_sub_dbg,
    "atomic_add_sub",
    Version::Debug,
    &[],
    4,
    false,
    false
);

jit!(
    atomic_add_sub_opt,
    "atomic_add_sub",
    Version::Optimized,
    &[],
    4,
    false,
    false
);

jit!(
    atomic_or,
    "atomic_or",
    Version::Default,
    &[],
    127,
    false,
    false
);

jit!(
    atomic_or_dbg,
    "atomic_or",
    Version::Debug,
    &[],
    127,
    false,
    false
);

jit!(
    atomic_and,
    "atomic_and",
    Version::Default,
    &[],
    128,
    false,
    false
);

jit!(
    atomic_and_dbg,
    "atomic_and",
    Version::Debug,
    &[],
    128,
    false,
    false
);

jit!(
    main_ptr_constants,
    "main_ptr_constants",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    main_ptr_constants_dbg,
    "main_ptr_constants",
    Version::Debug,
    &[],
    0,
    false,
    false
);

jit!(
    main_ptr_constants_opt,
    "main_ptr_constants",
    Version::Optimized,
    &[],
    0,
    false,
    false
);

jit!(
    main_nested_call,
    "main_nested_call",
    Version::Default,
    &[],
    5,
    false,
    false
);

jit!(
    main_nested_call_dbg,
    "main_nested_call",
    Version::Debug,
    &[],
    5,
    false,
    false
);

jit!(
    main_nested_call_opt,
    "main_nested_call",
    Version::Optimized,
    &[],
    5,
    false,
    false
);

jit!(
    jitty_struct_thread,
    "jitty_struct_thread",
    Version::Default,
    &["foo"],
    0,
    false,
    false
);

jit!(
    jitty_struct_thread_dbg,
    "jitty_struct_thread",
    Version::Debug,
    &["foo"],
    0,
    false,
    false
);

jit!(
    jitty_struct_thread_opt,
    "jitty_struct_thread",
    Version::Optimized,
    &["foo"],
    0,
    false,
    false
);

jit!(
    jitty_proc_fs_lookup,
    "jitty_proc_fs_lookup",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    jitty_proc_fs_lookup_dbg,
    "jitty_proc_fs_lookup",
    Version::Debug,
    &[],
    0,
    false,
    false
);

jit!(
    jitty_proc_fs_lookup_opt,
    "jitty_proc_fs_lookup",
    Version::Optimized,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_returnaddress,
    "intrinsic_returnaddress",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_returnaddress_dbg,
    "intrinsic_returnaddress",
    Version::Debug,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_returnaddress_opt,
    "intrinsic_returnaddress",
    Version::Optimized,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_clz,
    "intrinsic_clz",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_clz_dbg,
    "intrinsic_clz",
    Version::Debug,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_clz_opt,
    "intrinsic_clz",
    Version::Optimized,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_ffs,
    "intrinsic_ffs",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_ffs_dbg,
    "intrinsic_ffs",
    Version::Debug,
    &[],
    0,
    false,
    false
);

jit!(
    intrinsic_ffs_opt,
    "intrinsic_ffs",
    Version::Optimized,
    &[],
    0,
    false,
    false
);

jit!(
    atomic_fence,
    "atomic_fence",
    Version::Default,
    &["foo"],
    0,
    false,
    false
);

jit!(
    atomic_fence_dbg,
    "atomic_fence",
    Version::Debug,
    &["foo"],
    0,
    false,
    false
);

jit!(
    atomic_fence_opt,
    "atomic_fence",
    Version::Optimized,
    &["foo"],
    0,
    false,
    false
);

jit!(
    tacle_adpcm_dec,
    "tacle_adpcm_dec",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_adpcm_enc,
    "tacle_adpcm_enc",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_ammunition,
    "tacle_ammunition",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_anagram,
    "tacle_anagram",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_cjpeg_transupp,
    "tacle_cjpeg_transupp",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_g723_enc,
    "tacle_g723_enc",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_gsm_enc,
    "tacle_gsm_enc",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_gsm_dec,
    "tacle_gsm_dec",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_cjpeg_wrbmp,
    "tacle_cjpeg_wrbmp",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_dijkstra,
    "tacle_dijkstra",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_huff_dec,
    "tacle_huff_dec",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_huff_enc,
    "tacle_huff_enc",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_petrinet,
    "tacle_petrinet",
    Version::Default,
    &[],
    0,
    false,
    false
);

jit!(
    tacle_statemate,
    "tacle_statemate",
    Version::Default,
    &[],
    0,
    false,
    false
);

// TODO: Requires redirecting stdout/stderr
// jit!(static_call, "static_call", Version::Default, &[], 0, false, false);
//
jit!(
    segmented_tls,
    "segmented_tls",
    Version::Default,
    &[],
    42,
    false,
    false
);

mod interpreter_only {
    use super::*;

    jit!(
        main_return_42,
        "main_return_42",
        Version::Default,
        &[],
        42,
        true,
        false
    );

    jit!(
        main_return_42_dbg,
        "main_return_42",
        Version::Debug,
        &[],
        42,
        true,
        false
    );

    jit!(
        main_return_42_opt,
        "main_return_42",
        Version::Optimized,
        &[],
        42,
        true,
        false
    );

    jit!(
        main_for_loop,
        "main_for_loop",
        Version::Default,
        &[],
        8,
        true,
        false
    );

    jit!(
        main_for_loop_dbg,
        "main_for_loop",
        Version::Debug,
        &[],
        8,
        true,
        false
    );

    jit!(
        main_for_loop_opt,
        "main_for_loop",
        Version::Optimized,
        &[],
        8,
        true,
        false
    );

    jit!(
        main_if_else_0,
        "main_if_else",
        Version::Default,
        &[],
        1,
        true,
        false
    );

    jit!(
        main_if_else_dbg_0,
        "main_if_else",
        Version::Debug,
        &[],
        1,
        true,
        false
    );

    jit!(
        main_if_else_opt_0,
        "main_if_else",
        Version::Optimized,
        &[],
        1,
        true,
        false
    );

    jit!(
        main_if_else_1,
        "main_if_else",
        Version::Default,
        &["foo"],
        2,
        true,
        false
    );

    jit!(
        main_if_else_dbg_1,
        "main_if_else",
        Version::Debug,
        &["foo"],
        2,
        true,
        false
    );

    jit!(
        main_if_else_opt_1,
        "main_if_else",
        Version::Optimized,
        &["foo"],
        2,
        true,
        false
    );

    jit!(
        main_if_else_2,
        "main_if_else",
        Version::Default,
        &["foo", "bar"],
        2,
        true,
        false
    );

    jit!(
        main_if_else_dbg_2,
        "main_if_else",
        Version::Debug,
        &["foo", "bar"],
        2,
        true,
        false
    );

    jit!(
        main_if_else_opt_2,
        "main_if_else",
        Version::Optimized,
        &["foo", "bar"],
        2,
        true,
        false
    );

    jit!(
        main_switch_0,
        "main_switch",
        Version::Default,
        &[],
        42,
        true,
        false
    );

    jit!(
        main_switch_dbg_0,
        "main_switch",
        Version::Debug,
        &[],
        42,
        true,
        false
    );

    jit!(
        main_switch_opt_0,
        "main_switch",
        Version::Optimized,
        &[],
        42,
        true,
        false
    );

    jit!(
        main_switch_1,
        "main_switch",
        Version::Default,
        &["foo"],
        64,
        true,
        false
    );

    jit!(
        main_switch_dbg_1,
        "main_switch",
        Version::Debug,
        &["foo"],
        64,
        true,
        false
    );

    jit!(
        main_switch_opt_1,
        "main_switch",
        Version::Optimized,
        &["foo"],
        64,
        true,
        false
    );

    jit!(
        main_call,
        "main_call",
        Version::Default,
        &[],
        3,
        true,
        false
    );

    jit!(
        main_call_dbg,
        "main_call",
        Version::Debug,
        &[],
        3,
        true,
        false
    );

    jit!(
        main_call_opt,
        "main_call",
        Version::Optimized,
        &[],
        3,
        true,
        false
    );

    jit!(
        main_return_argc_0,
        "main_return_argc",
        Version::Default,
        &[],
        1,
        true,
        false
    );

    jit!(
        main_return_argc_dbg_0,
        "main_return_argc",
        Version::Debug,
        &[],
        1,
        true,
        false
    );

    jit!(
        main_return_argc_opt_0,
        "main_return_argc",
        Version::Optimized,
        &[],
        1,
        true,
        false
    );

    jit!(
        main_return_argc_1,
        "main_return_argc",
        Version::Default,
        &["foo", "bar"],
        3,
        true,
        false
    );

    jit!(
        main_return_argc_dbg_1,
        "main_return_argc",
        Version::Debug,
        &["foo", "bar"],
        3,
        true,
        false
    );

    jit!(
        main_return_argc_opt_1,
        "main_return_argc",
        Version::Optimized,
        &["foo", "bar"],
        3,
        true,
        false
    );

    jit!(
        main_add,
        "main_add",
        Version::Default,
        &["foo", "bar"],
        6,
        true,
        false
    );

    jit!(
        main_add_dbg,
        "main_add",
        Version::Debug,
        &["foo", "bar"],
        6,
        true,
        false
    );

    jit!(
        main_add_opt,
        "main_add",
        Version::Optimized,
        &["foo", "bar"],
        6,
        true,
        false
    );

    jit!(
        main_sub,
        "main_sub",
        Version::Default,
        &["foo", "bar"],
        78,
        true,
        false
    );

    jit!(
        main_sub_dbg,
        "main_sub",
        Version::Debug,
        &["foo", "bar"],
        78,
        true,
        false
    );

    jit!(
        main_sub_opt,
        "main_sub",
        Version::Optimized,
        &["foo", "bar"],
        78,
        true,
        false
    );

    jit!(
        main_mul,
        "main_mul",
        Version::Default,
        &["foo", "bar"],
        189,
        true,
        false
    );

    jit!(
        main_mul_dbg,
        "main_mul",
        Version::Debug,
        &["foo", "bar"],
        189,
        true,
        false
    );

    jit!(
        main_mul_opt,
        "main_mul",
        Version::Optimized,
        &["foo", "bar"],
        189,
        true,
        false
    );

    jit!(
        main_or,
        "main_or",
        Version::Default,
        &["foo"],
        11,
        true,
        false
    );

    jit!(
        main_or_dbg,
        "main_or",
        Version::Debug,
        &["foo"],
        11,
        true,
        false
    );

    jit!(
        main_or_opt,
        "main_or",
        Version::Optimized,
        &["foo"],
        11,
        true,
        false
    );

    jit!(
        main_xor,
        "main_xor",
        Version::Default,
        &["foo"],
        11,
        true,
        false
    );

    jit!(
        main_xor_dbg,
        "main_xor",
        Version::Debug,
        &["foo"],
        11,
        true,
        false
    );

    jit!(
        main_xor_opt,
        "main_xor",
        Version::Optimized,
        &["foo"],
        11,
        true,
        false
    );

    jit!(
        main_array,
        "main_array",
        Version::Default,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_array_dbg,
        "main_array",
        Version::Debug,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_array_opt,
        "main_array",
        Version::Optimized,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_struct,
        "main_struct",
        Version::Default,
        &["foo"],
        74,
        true,
        false
    );

    jit!(
        main_struct_dbg,
        "main_struct",
        Version::Debug,
        &["foo"],
        74,
        true,
        false
    );

    jit!(
        main_struct_opt,
        "main_struct",
        Version::Optimized,
        &["foo"],
        74,
        true,
        false
    );

    jit!(
        main_trunc,
        "main_trunc",
        Version::Default,
        &["foo"],
        0xc2,
        true,
        false
    );

    jit!(
        main_trunc_dbg,
        "main_trunc",
        Version::Debug,
        &["foo"],
        0xc2,
        true,
        false
    );

    jit!(
        main_trunc_opt,
        "main_trunc",
        Version::Optimized,
        &["foo"],
        0xc2,
        true,
        false
    );

    jit!(
        main_fibonacci,
        "main_fibonacci",
        Version::Default,
        &["foo"],
        55,
        true,
        false
    );

    jit!(
        main_fibonacci_dbg,
        "main_fibonacci",
        Version::Debug,
        &["foo"],
        55,
        true,
        false
    );

    jit!(
        main_fibonacci_opt,
        "main_fibonacci",
        Version::Optimized,
        &["foo"],
        55,
        true,
        false
    );

    jit!(
        main_global_var,
        "main_global_var",
        Version::Default,
        &["foo"],
        42,
        true,
        false
    );

    jit!(
        main_global_var_dbg,
        "main_global_var",
        Version::Debug,
        &["foo"],
        42,
        true,
        false
    );

    jit!(
        main_global_var_opt,
        "main_global_var",
        Version::Optimized,
        &["foo"],
        42,
        true,
        false
    );

    jit!(
        main_global_var_array,
        "main_global_var_array",
        Version::Default,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_global_var_array_dbg,
        "main_global_var_array",
        Version::Debug,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_global_var_array_opt,
        "main_global_var_array",
        Version::Optimized,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_global_var_struct,
        "main_global_var_struct",
        Version::Default,
        &["foo"],
        6,
        true,
        false
    );

    jit!(
        main_global_var_struct_dbg,
        "main_global_var_struct",
        Version::Debug,
        &["foo"],
        6,
        true,
        false
    );

    jit!(
        main_global_var_struct_opt,
        "main_global_var_struct",
        Version::Optimized,
        &["foo"],
        6,
        true,
        false
    );

    jit!(
        main_fn_ptr,
        "main_fn_ptr",
        Version::Default,
        &["foo"],
        42,
        true,
        false
    );

    jit!(
        main_fn_ptr_dbg,
        "main_fn_ptr",
        Version::Debug,
        &["foo"],
        42,
        true,
        false
    );

    jit!(
        main_fn_ptr_opt,
        "main_fn_ptr",
        Version::Optimized,
        &["foo"],
        42,
        true,
        false
    );

    jit!(
        intrinsic_memcpy,
        "intrinsic_memcpy",
        Version::Default,
        &["foo"],
        55,
        true,
        false
    );

    jit!(
        intrinsic_memcpy_dbg,
        "intrinsic_memcpy",
        Version::Debug,
        &["foo"],
        55,
        true,
        false
    );

    jit!(
        intrinsic_memcpy_opt,
        "intrinsic_memcpy",
        Version::Optimized,
        &["foo"],
        55,
        true,
        false
    );

    jit!(
        bubble_sort_generic,
        "bubble_sort_generic",
        Version::Default,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        bubble_sort_generic_dbg,
        "bubble_sort_generic",
        Version::Debug,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        bubble_sort_generic_opt,
        "bubble_sort_generic",
        Version::Optimized,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_strlen,
        "main_strlen",
        Version::Default,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_strlen_dbg,
        "main_strlen",
        Version::Debug,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_strlen_opt,
        "main_strlen",
        Version::Optimized,
        &["foo"],
        3,
        true,
        false
    );

    jit!(
        main_strlen_extended,
        "main_strlen_extended",
        Version::Default,
        &["foo", "bar", "baz"],
        9,
        true,
        false
    );

    jit!(
        main_strlen_extended_dbg,
        "main_strlen_extended",
        Version::Debug,
        &["foo", "bar", "baz"],
        9,
        true,
        false
    );

    jit!(
        main_strlen_extended_opt,
        "main_strlen_extended",
        Version::Optimized,
        &["foo", "bar", "baz"],
        9,
        true,
        false
    );

    jit!(
        main_strcmp_0,
        "main_strcmp",
        Version::Default,
        &[],
        254,
        true,
        false
    );

    jit!(
        main_strcmp_0_dbg,
        "main_strcmp",
        Version::Debug,
        &[],
        254,
        true,
        false
    );

    jit!(
        main_strcmp_0_opt,
        "main_strcmp",
        Version::Optimized,
        &[],
        254,
        true,
        false
    );

    jit!(
        main_strcmp_1,
        "main_strcmp",
        Version::Default,
        &["123", "321"],
        255,
        true,
        false
    );

    jit!(
        main_strcmp_1_dbg,
        "main_strcmp",
        Version::Debug,
        &["123", "321"],
        255,
        true,
        false
    );

    jit!(
        main_strcmp_1_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "321"],
        255,
        true,
        false
    );

    jit!(
        main_strcmp_2,
        "main_strcmp",
        Version::Default,
        &["321", "123"],
        1,
        true,
        false
    );

    jit!(
        main_strcmp_2_dbg,
        "main_strcmp",
        Version::Debug,
        &["321", "123"],
        1,
        true,
        false
    );

    jit!(
        main_strcmp_2_opt,
        "main_strcmp",
        Version::Optimized,
        &["321", "123"],
        1,
        true,
        false
    );

    jit!(
        main_strcmp_3,
        "main_strcmp",
        Version::Default,
        &["123", "123"],
        0,
        true,
        false
    );

    jit!(
        main_strcmp_3_dbg,
        "main_strcmp",
        Version::Debug,
        &["123", "123"],
        0,
        true,
        false
    );

    jit!(
        main_strcmp_3_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "123"],
        0,
        true,
        false
    );

    jit!(atoi_0, "atoi", Version::Default, &["0"], 0, true, false);

    jit!(atoi_0_dbg, "atoi", Version::Debug, &["0"], 0, true, false);

    jit!(
        atoi_0_opt,
        "atoi",
        Version::Optimized,
        &["0"],
        0,
        true,
        false
    );

    jit!(atoi_1, "atoi", Version::Default, &["42"], 42, true, false);

    jit!(atoi_1_dbg, "atoi", Version::Debug, &["42"], 42, true, false);

    jit!(
        atoi_1_opt,
        "atoi",
        Version::Optimized,
        &["42"],
        42,
        true,
        false
    );

    jit!(atoi_2, "atoi", Version::Default, &["-2"], 254, true, false);

    jit!(
        atoi_2_dbg,
        "atoi",
        Version::Debug,
        &["-2"],
        254,
        true,
        false
    );

    jit!(
        atoi_2_opt,
        "atoi",
        Version::Optimized,
        &["-2"],
        254,
        true,
        false
    );

    jit!(
        main_div,
        "main_div",
        Version::Default,
        &["1", "2", "3",],
        8,
        true,
        false
    );

    jit!(
        main_div_dbg,
        "main_div",
        Version::Debug,
        &["1", "2", "3",],
        8,
        true,
        false
    );

    jit!(
        main_div_opt,
        "main_div",
        Version::Optimized,
        &["1", "2", "3",],
        8,
        true,
        false
    );

    jit!(
        jitty_spinlock,
        "jitty_spinlock",
        Version::Default,
        &[],
        156,
        true,
        false
    );

    jit!(
        jitty_spinlock_dbg,
        "jitty_spinlock",
        Version::Debug,
        &[],
        156,
        true,
        false
    );

    jit!(
        jitty_spinlock_opt,
        "jitty_spinlock",
        Version::Optimized,
        &[],
        156,
        true,
        false
    );

    jit!(
        main_spilling,
        "main_spilling",
        Version::Default,
        &[],
        120,
        true,
        false
    );

    // TODO:
    //     parameter_on_stack,
    //     "parameter_on_stack",
    // Version::Default,
    //     &[],
    //     36,
    //     true,
    //     false
    // );

    // TODO:
    // jit!(
    //     parameter_on_stack_dbg,
    //     "parameter_on_stack",
    //     Version::Debug,
    //     &[],
    //     36,
    //     true,
    //     false
    // );

    // TODO:
    // jit!(
    //     parameter_on_stack_opt,
    //     "parameter_on_stack",
    //     Version::Optimized,
    //     &[],
    //     36,
    //     true,
    //     false
    // );

    // TODO: Missing support for VarArgs
    // jit!(var_args, "var_args", Version::Default, &[], 36, true, false);

    // TODO: Missing support for VarArgs
    // jit!(var_args_dbg, "var_args", Version::Debug, &[], 36, true, false);

    // TODO: Error in Linear Scan
    // jit!(var_args_opt, "var_args", Version::Optimized, &[], 36, true, false);

    // TODO: Missing support for VarArgs
    // jit!(
    //     libc_printf,
    //     "libc_printf",
    //     Version::Default,
    //     &[],
    //     31,
    //     true,
    //     false
    // );

    // TODO: Missing support for VarArgs
    // jit!(
    //     libc_printf_dbg,
    //     "libc_printf",
    //     Version::Debug,
    //     &[],
    //     31,
    //     true,
    //     false
    // );

    // TODO: Missing support for VarArgs
    // jit!(
    //     libc_printf_opt,
    //     "libc_printf",
    //     Version::Optimized,
    //     &[],
    //     31,
    //     true,
    //     false
    // );

    jit!(
        list,
        "list",
        Version::Default,
        &[
            "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
            "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f",
            "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4",
            "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2",
            "g2", "g3", "a3", "g3", "c"
        ],
        0,
        true,
        false
    );

    jit!(
        list_dbg,
        "list",
        Version::Debug,
        &[
            "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
            "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f",
            "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4",
            "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2",
            "g2", "g3", "a3", "g3", "c"
        ],
        0,
        true,
        false
    );

    jit!(
        list_opt,
        "list",
        Version::Optimized,
        &[
            "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
            "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f",
            "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4",
            "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2",
            "g2", "g3", "a3", "g3", "c"
        ],
        0,
        true,
        false
    );

    // TODO: Missing support for VarArgs
    // jit!(
    //     jitty_printf,
    //     "jitty_printf",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Missing support for VarArgs
    // jit!(
    //     jitty_printf_dbg,
    //     "jitty_printf",
    //     Version::Debug,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Requires support for additional attributes in parser
    // compile_asm!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, false);

    jit!(
        libc_fprintf,
        "libc_fprintf",
        Version::Default,
        &["foo", "bar"],
        0,
        true,
        false
    );

    jit!(
        libc_fprintf_dbg,
        "libc_fprintf",
        Version::Debug,
        &["foo", "bar"],
        0,
        true,
        false
    );

    jit!(
        libc_fprintf_opt,
        "libc_fprintf",
        Version::Optimized,
        &["foo", "bar"],
        0,
        true,
        false
    );

    // XXX: Really slow with interpreter
    // jit!(
    //     jitty_ticketlock,
    //     "jitty_ticketlock",
    // Version::Default,
    //     &[],
    //     156,
    //     true,
    //     false
    // );

    // XXX: Really slow with interpreter
    // jit!(
    //     jitty_ticketlock_dbg,
    //     "jitty_ticketlock",
    //     Version::Debug,
    //     &[],
    //     156,
    //     true,
    //     false
    // );

    // XXX: Really slow with interpreter
    // jit!(
    //     jitty_ticketlock_opt,
    //     "jitty_ticketlock",
    //     Version::Optimized,
    //     &[],
    //     156,
    //     true,
    //     false
    // );

    // TODO:
    // jit!(
    //     var_args_stack_alignment,
    //     "var_args_stack_alignment",
    // Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO:
    // jit!(
    //     var_args_stack_alignment_dbg,
    //     "var_args_stack_alignment",
    //     Version::Debug,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO:
    // jit!(
    //     var_args_stack_alignment_opt,
    //     "var_args_stack_alignment",
    //     Version::Optimized,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    jit!(
        main_assert,
        "main_assert",
        Version::Default,
        &["42"],
        42,
        true,
        false
    );

    jit!(
        main_assert_dbg,
        "main_assert",
        Version::Debug,
        &["42"],
        42,
        true,
        false
    );

    jit!(
        main_assert_opt,
        "main_assert",
        Version::Optimized,
        &["42"],
        42,
        true,
        false
    );

    jit!(
        main_callbacks_0,
        "main_callbacks",
        Version::Default,
        &[],
        4,
        true,
        false
    );

    jit!(
        main_callbacks_dbg_0,
        "main_callbacks",
        Version::Debug,
        &[],
        4,
        true,
        false
    );

    jit!(
        main_callbacks_opt_0,
        "main_callbacks",
        Version::Optimized,
        &[],
        4,
        true,
        false
    );

    jit!(
        main_callbacks_1,
        "main_callbacks",
        Version::Default,
        &["foo"],
        9,
        true,
        false
    );

    jit!(
        main_callbacks_dbg_1,
        "main_callbacks",
        Version::Debug,
        &["foo"],
        9,
        true,
        false
    );

    jit!(
        main_callbacks_opt_1,
        "main_callbacks",
        Version::Optimized,
        &["foo"],
        9,
        true,
        false
    );

    // TODO: Missing support for 128 bits registers
    // jit!(
    //     main_128_byte_reg,
    //     "main_128_byte_reg",
    // Version::Default,
    //     &[],
    //     66,
    //     true,
    //     false
    // );

    // TODO: Missing support for 128 bits registers
    // jit!(
    //     main_128_byte_reg_dbg,
    //     "main_128_byte_reg",
    //     Version::Debug,
    //     &[],
    //     66,
    //     true,
    //     false
    // );

    // TODO: Requires support for aggregated constants in parser
    // jit!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, true, false);

    jit!(
        intrinsic_memset,
        "intrinsic_memset",
        Version::Default,
        &["foo"],
        10,
        true,
        false
    );

    jit!(
        intrinsic_memset_dbg,
        "intrinsic_memset",
        Version::Debug,
        &["foo"],
        10,
        true,
        false
    );

    jit!(
        intrinsic_memset_opt,
        "intrinsic_memset",
        Version::Optimized,
        &["foo"],
        10,
        true,
        false
    );

    // TODO: Requires redirecting stdout/stderr
    // jit!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, true, false);
    //
    // jit!(atomic_fn_dbg, "atomic_fn", Version::Debug, &["foo"], 0, true, false);
    //
    // jit!(atomic_fn_opt, "atomic_fn", Version::Optimized, &["foo"], 0, true, false);

    jit!(
        main_int_ptr_casts,
        "main_int_ptr_casts",
        Version::Default,
        &["42"],
        2,
        true,
        false
    );

    jit!(
        main_int_ptr_casts_dbg,
        "main_int_ptr_casts",
        Version::Debug,
        &["42"],
        2,
        true,
        false
    );

    jit!(
        main_int_ptr_casts_opt,
        "main_int_ptr_casts",
        Version::Optimized,
        &["42"],
        2,
        true,
        false
    );

    jit!(
        atomic_add_sub,
        "atomic_add_sub",
        Version::Default,
        &[],
        4,
        true,
        false
    );

    jit!(
        atomic_add_sub_dbg,
        "atomic_add_sub",
        Version::Debug,
        &[],
        4,
        true,
        false
    );

    jit!(
        atomic_add_sub_opt,
        "atomic_add_sub",
        Version::Optimized,
        &[],
        4,
        true,
        false
    );

    jit!(
        atomic_or,
        "atomic_or",
        Version::Default,
        &[],
        127,
        true,
        false
    );

    jit!(
        atomic_or_dbg,
        "atomic_or",
        Version::Debug,
        &[],
        127,
        true,
        false
    );

    jit!(
        atomic_and,
        "atomic_and",
        Version::Default,
        &[],
        128,
        true,
        false
    );

    jit!(
        atomic_and_dbg,
        "atomic_and",
        Version::Debug,
        &[],
        128,
        true,
        false
    );

    jit!(
        main_ptr_constants,
        "main_ptr_constants",
        Version::Default,
        &[],
        0,
        true,
        false
    );

    jit!(
        main_ptr_constants_dbg,
        "main_ptr_constants",
        Version::Debug,
        &[],
        0,
        true,
        false
    );

    jit!(
        main_ptr_constants_opt,
        "main_ptr_constants",
        Version::Optimized,
        &[],
        0,
        true,
        false
    );

    jit!(
        main_nested_call,
        "main_nested_call",
        Version::Default,
        &[],
        5,
        true,
        false
    );

    jit!(
        main_nested_call_dbg,
        "main_nested_call",
        Version::Debug,
        &[],
        5,
        true,
        false
    );

    jit!(
        main_nested_call_opt,
        "main_nested_call",
        Version::Optimized,
        &[],
        5,
        true,
        false
    );

    // TODO: Excessive memory overhead
    // jit!(
    //     jitty_struct_thread,
    //     "jitty_struct_thread",
    //     Version::Default,
    //     &["foo"],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Excessive memory overhead
    // jit!(
    //     jitty_struct_thread_dbg,
    //     "jitty_struct_thread",
    //     Version::Debug,
    //     &["foo"],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Excessive memory overhead
    // jit!(
    //     jitty_struct_thread_opt,
    //     "jitty_struct_thread",
    //     Version::Optimized,
    //     &["foo"],
    //     0,
    //     true,
    //     false
    // );

    jit!(
        jitty_proc_fs_lookup,
        "jitty_proc_fs_lookup",
        Version::Default,
        &[],
        0,
        true,
        false
    );

    jit!(
        jitty_proc_fs_lookup_dbg,
        "jitty_proc_fs_lookup",
        Version::Debug,
        &[],
        0,
        true,
        false
    );

    jit!(
        jitty_proc_fs_lookup_opt,
        "jitty_proc_fs_lookup",
        Version::Optimized,
        &[],
        0,
        true,
        false
    );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_returnaddress,
    //     "intrinsic_returnaddress",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_returnaddress_dbg,
    //     "intrinsic_returnaddress",
    //     Version::Debug,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_returnaddress_opt,
    //     "intrinsic_returnaddress",
    //     Version::Optimized,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_clz,
    //     "intrinsic_clz",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_clz_dbg,
    //     "intrinsic_clz",
    //     Version::Debug,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_clz_opt,
    //     "intrinsic_clz",
    //     Version::Optimized,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_ffs,
    //     "intrinsic_ffs",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_ffs_dbg,
    //     "intrinsic_ffs",
    //     Version::Debug,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Limited support for llvm.* intrinsics
    // jit!(
    //     intrinsic_ffs_opt,
    //     "intrinsic_ffs",
    //     Version::Optimized,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    jit!(
        atomic_fence,
        "atomic_fence",
        Version::Default,
        &["foo"],
        0,
        true,
        false
    );

    jit!(
        atomic_fence_dbg,
        "atomic_fence",
        Version::Debug,
        &["foo"],
        0,
        true,
        false
    );

    jit!(
        atomic_fence_opt,
        "atomic_fence",
        Version::Optimized,
        &["foo"],
        0,
        true,
        false
    );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_adpcm_dec,
    //     "tacle_adpcm_dec",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_adpcm_enc,
    //     "tacle_adpcm_enc",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_ammunition,
    //     "tacle_ammunition",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_anagram,
    //     "tacle_anagram",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_cjpeg_transupp,
    //     "tacle_cjpeg_transupp",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_g723_enc,
    //     "tacle_g723_enc",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_gsm_enc,
    //     "tacle_gsm_enc",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_gsm_dec,
    //     "tacle_gsm_dec",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_cjpeg_wrbmp,
    //     "tacle_cjpeg_wrbmp",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_dijkstra,
    //     "tacle_dijkstra",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_huff_dec,
    //     "tacle_huff_dec",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_huff_enc,
    //     "tacle_huff_enc",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_petrinet,
    //     "tacle_petrinet",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // BUG: Interreter-only mode
    // jit!(
    //     tacle_statemate,
    //     "tacle_statemate",
    //     Version::Default,
    //     &[],
    //     0,
    //     true,
    //     false
    // );

    // TODO: Requires redirecting stdout/stderr
    // jit!(static_call, "static_call", Version::Default, &[], 0, true, false);
}

mod static_call {
    use super::*;

    jit!(
        main_return_42,
        "main_return_42",
        Version::Default,
        &[],
        42,
        false,
        true
    );

    jit!(
        main_return_42_dbg,
        "main_return_42",
        Version::Debug,
        &[],
        42,
        false,
        true
    );

    jit!(
        main_return_42_opt,
        "main_return_42",
        Version::Optimized,
        &[],
        42,
        false,
        true
    );

    jit!(
        main_for_loop,
        "main_for_loop",
        Version::Default,
        &[],
        8,
        false,
        true
    );

    jit!(
        main_for_loop_dbg,
        "main_for_loop",
        Version::Debug,
        &[],
        8,
        false,
        true
    );

    jit!(
        main_for_loop_opt,
        "main_for_loop",
        Version::Optimized,
        &[],
        8,
        false,
        true
    );

    jit!(
        main_if_else_0,
        "main_if_else",
        Version::Default,
        &[],
        1,
        false,
        true
    );

    jit!(
        main_if_else_dbg_0,
        "main_if_else",
        Version::Debug,
        &[],
        1,
        false,
        true
    );

    jit!(
        main_if_else_opt_0,
        "main_if_else",
        Version::Optimized,
        &[],
        1,
        false,
        true
    );

    jit!(
        main_if_else_1,
        "main_if_else",
        Version::Default,
        &["foo"],
        2,
        false,
        true
    );

    jit!(
        main_if_else_dbg_1,
        "main_if_else",
        Version::Debug,
        &["foo"],
        2,
        false,
        true
    );

    jit!(
        main_if_else_opt_1,
        "main_if_else",
        Version::Optimized,
        &["foo"],
        2,
        false,
        true
    );

    jit!(
        main_if_else_2,
        "main_if_else",
        Version::Default,
        &["foo", "bar"],
        2,
        false,
        true
    );

    jit!(
        main_if_else_dbg_2,
        "main_if_else",
        Version::Debug,
        &["foo", "bar"],
        2,
        false,
        true
    );

    jit!(
        main_if_else_opt_2,
        "main_if_else",
        Version::Optimized,
        &["foo", "bar"],
        2,
        false,
        true
    );

    jit!(
        main_switch_0,
        "main_switch",
        Version::Default,
        &[],
        42,
        false,
        true
    );

    jit!(
        main_switch_dbg_0,
        "main_switch",
        Version::Debug,
        &[],
        42,
        false,
        true
    );

    jit!(
        main_switch_opt_0,
        "main_switch",
        Version::Optimized,
        &[],
        42,
        false,
        true
    );

    jit!(
        main_switch_1,
        "main_switch",
        Version::Default,
        &["foo"],
        64,
        false,
        true
    );

    jit!(
        main_switch_dbg_1,
        "main_switch",
        Version::Debug,
        &["foo"],
        64,
        false,
        true
    );

    jit!(
        main_switch_opt_1,
        "main_switch",
        Version::Optimized,
        &["foo"],
        64,
        false,
        true
    );

    jit!(
        main_call,
        "main_call",
        Version::Default,
        &[],
        3,
        false,
        true
    );

    jit!(
        main_call_dbg,
        "main_call",
        Version::Debug,
        &[],
        3,
        false,
        true
    );

    jit!(
        main_call_opt,
        "main_call",
        Version::Optimized,
        &[],
        3,
        false,
        true
    );

    jit!(
        main_return_argc_0,
        "main_return_argc",
        Version::Default,
        &[],
        1,
        false,
        true
    );

    jit!(
        main_return_argc_dbg_0,
        "main_return_argc",
        Version::Debug,
        &[],
        1,
        false,
        true
    );

    jit!(
        main_return_argc_opt_0,
        "main_return_argc",
        Version::Optimized,
        &[],
        1,
        false,
        true
    );

    jit!(
        main_return_argc_1,
        "main_return_argc",
        Version::Default,
        &["foo", "bar"],
        3,
        false,
        true
    );

    jit!(
        main_return_argc_dbg_1,
        "main_return_argc",
        Version::Debug,
        &["foo", "bar"],
        3,
        false,
        true
    );

    jit!(
        main_return_argc_opt_1,
        "main_return_argc",
        Version::Optimized,
        &["foo", "bar"],
        3,
        false,
        true
    );

    jit!(
        main_add,
        "main_add",
        Version::Default,
        &["foo", "bar"],
        6,
        false,
        true
    );

    jit!(
        main_add_dbg,
        "main_add",
        Version::Debug,
        &["foo", "bar"],
        6,
        false,
        true
    );

    jit!(
        main_add_opt,
        "main_add",
        Version::Optimized,
        &["foo", "bar"],
        6,
        false,
        true
    );

    jit!(
        main_sub,
        "main_sub",
        Version::Default,
        &["foo", "bar"],
        78,
        false,
        true
    );

    jit!(
        main_sub_dbg,
        "main_sub",
        Version::Debug,
        &["foo", "bar"],
        78,
        false,
        true
    );

    jit!(
        main_sub_opt,
        "main_sub",
        Version::Optimized,
        &["foo", "bar"],
        78,
        false,
        true
    );

    jit!(
        main_mul,
        "main_mul",
        Version::Default,
        &["foo", "bar"],
        189,
        false,
        true
    );

    jit!(
        main_mul_dbg,
        "main_mul",
        Version::Debug,
        &["foo", "bar"],
        189,
        false,
        true
    );

    jit!(
        main_mul_opt,
        "main_mul",
        Version::Optimized,
        &["foo", "bar"],
        189,
        false,
        true
    );

    jit!(
        main_or,
        "main_or",
        Version::Default,
        &["foo"],
        11,
        false,
        true
    );

    jit!(
        main_or_dbg,
        "main_or",
        Version::Debug,
        &["foo"],
        11,
        false,
        true
    );

    jit!(
        main_or_opt,
        "main_or",
        Version::Optimized,
        &["foo"],
        11,
        false,
        true
    );

    jit!(
        main_xor,
        "main_xor",
        Version::Default,
        &["foo"],
        11,
        false,
        true
    );

    jit!(
        main_xor_dbg,
        "main_xor",
        Version::Debug,
        &["foo"],
        11,
        false,
        true
    );

    jit!(
        main_xor_opt,
        "main_xor",
        Version::Optimized,
        &["foo"],
        11,
        false,
        true
    );

    jit!(
        main_array,
        "main_array",
        Version::Default,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_array_dbg,
        "main_array",
        Version::Debug,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_array_opt,
        "main_array",
        Version::Optimized,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_struct,
        "main_struct",
        Version::Default,
        &["foo"],
        74,
        false,
        true
    );

    jit!(
        main_struct_dbg,
        "main_struct",
        Version::Debug,
        &["foo"],
        74,
        false,
        true
    );

    jit!(
        main_struct_opt,
        "main_struct",
        Version::Optimized,
        &["foo"],
        74,
        false,
        true
    );

    jit!(
        main_trunc,
        "main_trunc",
        Version::Default,
        &["foo"],
        0xc2,
        false,
        true
    );

    jit!(
        main_trunc_dbg,
        "main_trunc",
        Version::Debug,
        &["foo"],
        0xc2,
        false,
        true
    );

    jit!(
        main_trunc_opt,
        "main_trunc",
        Version::Optimized,
        &["foo"],
        0xc2,
        false,
        true
    );

    jit!(
        main_fibonacci,
        "main_fibonacci",
        Version::Default,
        &["foo"],
        55,
        false,
        true
    );

    jit!(
        main_fibonacci_dbg,
        "main_fibonacci",
        Version::Debug,
        &["foo"],
        55,
        false,
        true
    );

    jit!(
        main_fibonacci_opt,
        "main_fibonacci",
        Version::Optimized,
        &["foo"],
        55,
        false,
        true
    );

    jit!(
        main_global_var,
        "main_global_var",
        Version::Default,
        &["foo"],
        42,
        false,
        true
    );

    jit!(
        main_global_var_dbg,
        "main_global_var",
        Version::Debug,
        &["foo"],
        42,
        false,
        true
    );

    jit!(
        main_global_var_opt,
        "main_global_var",
        Version::Optimized,
        &["foo"],
        42,
        false,
        true
    );

    jit!(
        main_global_var_array,
        "main_global_var_array",
        Version::Default,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_global_var_array_dbg,
        "main_global_var_array",
        Version::Debug,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_global_var_array_opt,
        "main_global_var_array",
        Version::Optimized,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_global_var_struct,
        "main_global_var_struct",
        Version::Default,
        &["foo"],
        6,
        false,
        true
    );

    jit!(
        main_global_var_struct_dbg,
        "main_global_var_struct",
        Version::Debug,
        &["foo"],
        6,
        false,
        true
    );

    jit!(
        main_global_var_struct_opt,
        "main_global_var_struct",
        Version::Optimized,
        &["foo"],
        6,
        false,
        true
    );

    jit!(
        main_fn_ptr,
        "main_fn_ptr",
        Version::Default,
        &["foo"],
        42,
        false,
        true
    );

    jit!(
        main_fn_ptr_dbg,
        "main_fn_ptr",
        Version::Debug,
        &["foo"],
        42,
        false,
        true
    );

    jit!(
        main_fn_ptr_opt,
        "main_fn_ptr",
        Version::Optimized,
        &["foo"],
        42,
        false,
        true
    );

    jit!(
        intrinsic_memcpy,
        "intrinsic_memcpy",
        Version::Default,
        &["foo"],
        55,
        false,
        true
    );

    jit!(
        intrinsic_memcpy_dbg,
        "intrinsic_memcpy",
        Version::Debug,
        &["foo"],
        55,
        false,
        true
    );

    jit!(
        intrinsic_memcpy_opt,
        "intrinsic_memcpy",
        Version::Optimized,
        &["foo"],
        55,
        false,
        true
    );

    jit!(
        bubble_sort_generic,
        "bubble_sort_generic",
        Version::Default,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        bubble_sort_generic_dbg,
        "bubble_sort_generic",
        Version::Debug,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        bubble_sort_generic_opt,
        "bubble_sort_generic",
        Version::Optimized,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_strlen,
        "main_strlen",
        Version::Default,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_strlen_dbg,
        "main_strlen",
        Version::Debug,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_strlen_opt,
        "main_strlen",
        Version::Optimized,
        &["foo"],
        3,
        false,
        true
    );

    jit!(
        main_strlen_extended,
        "main_strlen_extended",
        Version::Default,
        &["foo", "bar", "baz"],
        9,
        false,
        true
    );

    jit!(
        main_strlen_extended_dbg,
        "main_strlen_extended",
        Version::Debug,
        &["foo", "bar", "baz"],
        9,
        false,
        true
    );

    jit!(
        main_strlen_extended_opt,
        "main_strlen_extended",
        Version::Optimized,
        &["foo", "bar", "baz"],
        9,
        false,
        true
    );

    jit!(
        main_strcmp_0,
        "main_strcmp",
        Version::Default,
        &[],
        254,
        false,
        true
    );

    jit!(
        main_strcmp_0_dbg,
        "main_strcmp",
        Version::Debug,
        &[],
        254,
        false,
        true
    );

    jit!(
        main_strcmp_0_opt,
        "main_strcmp",
        Version::Optimized,
        &[],
        254,
        false,
        true
    );

    jit!(
        main_strcmp_1,
        "main_strcmp",
        Version::Default,
        &["123", "321"],
        255,
        false,
        true
    );

    jit!(
        main_strcmp_1_dbg,
        "main_strcmp",
        Version::Debug,
        &["123", "321"],
        255,
        false,
        true
    );

    jit!(
        main_strcmp_1_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "321"],
        255,
        false,
        true
    );

    jit!(
        main_strcmp_2,
        "main_strcmp",
        Version::Default,
        &["321", "123"],
        1,
        false,
        true
    );

    jit!(
        main_strcmp_2_dbg,
        "main_strcmp",
        Version::Debug,
        &["321", "123"],
        1,
        false,
        true
    );

    jit!(
        main_strcmp_2_opt,
        "main_strcmp",
        Version::Optimized,
        &["321", "123"],
        1,
        false,
        true
    );

    jit!(
        main_strcmp_3,
        "main_strcmp",
        Version::Default,
        &["123", "123"],
        0,
        false,
        true
    );

    jit!(
        main_strcmp_3_dbg,
        "main_strcmp",
        Version::Debug,
        &["123", "123"],
        0,
        false,
        true
    );

    jit!(
        main_strcmp_3_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "123"],
        0,
        false,
        true
    );

    jit!(atoi_0, "atoi", Version::Default, &["0"], 0, false, true);

    jit!(atoi_0_dbg, "atoi", Version::Debug, &["0"], 0, false, true);

    jit!(
        atoi_0_opt,
        "atoi",
        Version::Optimized,
        &["0"],
        0,
        false,
        true
    );

    jit!(atoi_1, "atoi", Version::Default, &["42"], 42, false, true);

    jit!(atoi_1_dbg, "atoi", Version::Debug, &["42"], 42, false, true);

    jit!(
        atoi_1_opt,
        "atoi",
        Version::Optimized,
        &["42"],
        42,
        false,
        true
    );

    jit!(atoi_2, "atoi", Version::Default, &["-2"], 254, false, true);

    jit!(
        atoi_2_dbg,
        "atoi",
        Version::Debug,
        &["-2"],
        254,
        false,
        true
    );

    jit!(
        atoi_2_opt,
        "atoi",
        Version::Optimized,
        &["-2"],
        254,
        false,
        true
    );

    jit!(
        main_div,
        "main_div",
        Version::Default,
        &["1", "2", "3",],
        8,
        false,
        true
    );

    jit!(
        main_div_dbg,
        "main_div",
        Version::Debug,
        &["1", "2", "3",],
        8,
        false,
        true
    );

    jit!(
        main_div_opt,
        "main_div",
        Version::Optimized,
        &["1", "2", "3",],
        8,
        false,
        true
    );

    jit!(
        jitty_spinlock,
        "jitty_spinlock",
        Version::Default,
        &[],
        156,
        false,
        true
    );

    jit!(
        jitty_spinlock_dbg,
        "jitty_spinlock",
        Version::Debug,
        &[],
        156,
        false,
        true
    );

    jit!(
        jitty_spinlock_opt,
        "jitty_spinlock",
        Version::Optimized,
        &[],
        156,
        false,
        true
    );

    jit!(
        main_spilling,
        "main_spilling",
        Version::Default,
        &[],
        120,
        false,
        true
    );

    jit!(
        parameter_on_stack,
        "parameter_on_stack",
        Version::Default,
        &[],
        36,
        false,
        true
    );

    jit!(
        parameter_on_stack_dbg,
        "parameter_on_stack",
        Version::Debug,
        &[],
        36,
        false,
        true
    );

    jit!(
        parameter_on_stack_opt,
        "parameter_on_stack",
        Version::Optimized,
        &[],
        36,
        false,
        true
    );

    jit!(var_args, "var_args", Version::Default, &[], 36, false, true);

    jit!(
        var_args_dbg,
        "var_args",
        Version::Debug,
        &[],
        36,
        false,
        true
    );

    // TODO: Error in Linear Scan
    //
    // jit!(var_args_opt, "var_args", Version::Optimized, &[], 36, false, true);

    jit!(
        libc_printf,
        "libc_printf",
        Version::Default,
        &[],
        31,
        false,
        true
    );

    jit!(
        libc_printf_dbg,
        "libc_printf",
        Version::Debug,
        &[],
        31,
        false,
        true
    );

    jit!(
        libc_printf_opt,
        "libc_printf",
        Version::Optimized,
        &[],
        31,
        false,
        true
    );

    jit!(
        list,
        "list",
        Version::Default,
        &[
            "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
            "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f",
            "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4",
            "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2",
            "g2", "g3", "a3", "g3", "c"
        ],
        0,
        false,
        true
    );

    jit!(
        list_dbg,
        "list",
        Version::Debug,
        &[
            "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
            "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f",
            "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4",
            "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2",
            "g2", "g3", "a3", "g3", "c"
        ],
        0,
        false,
        true
    );

    jit!(
        list_opt,
        "list",
        Version::Optimized,
        &[
            "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
            "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3", "f",
            "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2", "a3", "a4",
            "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2", "g3", "a2",
            "g2", "g3", "a3", "g3", "c"
        ],
        0,
        false,
        true
    );

    jit!(
        jitty_printf,
        "jitty_printf",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        jitty_printf_dbg,
        "jitty_printf",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    // TODO: Requires support for additional attributes in parser
    // compile_asm!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, false);

    jit!(
        libc_fprintf,
        "libc_fprintf",
        Version::Default,
        &["foo", "bar"],
        0,
        false,
        true
    );

    jit!(
        libc_fprintf_dbg,
        "libc_fprintf",
        Version::Debug,
        &["foo", "bar"],
        0,
        false,
        true
    );

    jit!(
        libc_fprintf_opt,
        "libc_fprintf",
        Version::Optimized,
        &["foo", "bar"],
        0,
        false,
        true
    );

    jit!(
        jitty_ticketlock,
        "jitty_ticketlock",
        Version::Default,
        &[],
        156,
        false,
        true
    );

    jit!(
        jitty_ticketlock_dbg,
        "jitty_ticketlock",
        Version::Debug,
        &[],
        156,
        false,
        true
    );

    jit!(
        jitty_ticketlock_opt,
        "jitty_ticketlock",
        Version::Optimized,
        &[],
        156,
        false,
        true
    );

    jit!(
        var_args_stack_alignment,
        "var_args_stack_alignment",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        var_args_stack_alignment_dbg,
        "var_args_stack_alignment",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    jit!(
        var_args_stack_alignment_opt,
        "var_args_stack_alignment",
        Version::Optimized,
        &[],
        0,
        false,
        true
    );

    jit!(
        main_assert,
        "main_assert",
        Version::Default,
        &["42"],
        42,
        false,
        true
    );

    jit!(
        main_assert_dbg,
        "main_assert",
        Version::Debug,
        &["42"],
        42,
        false,
        true
    );

    jit!(
        main_assert_opt,
        "main_assert",
        Version::Optimized,
        &["42"],
        42,
        false,
        true
    );

    jit!(
        main_callbacks_0,
        "main_callbacks",
        Version::Default,
        &[],
        4,
        false,
        true
    );

    jit!(
        main_callbacks_dbg_0,
        "main_callbacks",
        Version::Debug,
        &[],
        4,
        false,
        true
    );

    jit!(
        main_callbacks_opt_0,
        "main_callbacks",
        Version::Optimized,
        &[],
        4,
        false,
        true
    );

    jit!(
        main_callbacks_1,
        "main_callbacks",
        Version::Default,
        &["foo"],
        9,
        false,
        true
    );

    jit!(
        main_callbacks_dbg_1,
        "main_callbacks",
        Version::Debug,
        &["foo"],
        9,
        false,
        true
    );

    jit!(
        main_callbacks_opt_1,
        "main_callbacks",
        Version::Optimized,
        &["foo"],
        9,
        false,
        true
    );

    jit!(
        main_128_byte_reg,
        "main_128_byte_reg",
        Version::Default,
        &[],
        66,
        false,
        true
    );

    jit!(
        main_128_byte_reg_dbg,
        "main_128_byte_reg",
        Version::Debug,
        &[],
        66,
        false,
        true
    );

    // TODO: Requires support for aggregated constants in parser
    //
    // jit!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, false, true);

    jit!(
        intrinsic_memset,
        "intrinsic_memset",
        Version::Default,
        &["foo"],
        10,
        false,
        true
    );

    jit!(
        intrinsic_memset_dbg,
        "intrinsic_memset",
        Version::Debug,
        &["foo"],
        10,
        false,
        true
    );

    jit!(
        intrinsic_memset_opt,
        "intrinsic_memset",
        Version::Optimized,
        &["foo"],
        10,
        false,
        true
    );

    // TODO: Requires redirecting stdout/stderr
    //
    // jit!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, false, true);
    //
    //
    // jit!(atomic_fn_dbg, "atomic_fn", Version::Debug, &["foo"], 0, false, true);
    //
    //
    // jit!(atomic_fn_opt, "atomic_fn", Version::Optimized, &["foo"], 0, false, true);

    jit!(
        main_int_ptr_casts,
        "main_int_ptr_casts",
        Version::Default,
        &["42"],
        2,
        false,
        true
    );

    jit!(
        main_int_ptr_casts_dbg,
        "main_int_ptr_casts",
        Version::Debug,
        &["42"],
        2,
        false,
        true
    );

    jit!(
        main_int_ptr_casts_opt,
        "main_int_ptr_casts",
        Version::Optimized,
        &["42"],
        2,
        false,
        true
    );

    jit!(
        atomic_add_sub,
        "atomic_add_sub",
        Version::Default,
        &[],
        4,
        false,
        true
    );

    jit!(
        atomic_add_sub_dbg,
        "atomic_add_sub",
        Version::Debug,
        &[],
        4,
        false,
        true
    );

    jit!(
        atomic_add_sub_opt,
        "atomic_add_sub",
        Version::Optimized,
        &[],
        4,
        false,
        true
    );

    jit!(
        atomic_or,
        "atomic_or",
        Version::Default,
        &[],
        127,
        false,
        true
    );

    jit!(
        atomic_or_dbg,
        "atomic_or",
        Version::Debug,
        &[],
        127,
        false,
        true
    );

    jit!(
        atomic_and,
        "atomic_and",
        Version::Default,
        &[],
        128,
        false,
        true
    );

    jit!(
        atomic_and_dbg,
        "atomic_and",
        Version::Debug,
        &[],
        128,
        false,
        true
    );

    jit!(
        main_ptr_constants,
        "main_ptr_constants",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        main_ptr_constants_dbg,
        "main_ptr_constants",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    jit!(
        main_ptr_constants_opt,
        "main_ptr_constants",
        Version::Optimized,
        &[],
        0,
        false,
        true
    );

    jit!(
        main_nested_call,
        "main_nested_call",
        Version::Default,
        &[],
        5,
        false,
        true
    );

    jit!(
        main_nested_call_dbg,
        "main_nested_call",
        Version::Debug,
        &[],
        5,
        false,
        true
    );

    jit!(
        main_nested_call_opt,
        "main_nested_call",
        Version::Optimized,
        &[],
        5,
        false,
        true
    );

    jit!(
        jitty_struct_thread,
        "jitty_struct_thread",
        Version::Default,
        &["foo"],
        0,
        false,
        true
    );

    jit!(
        jitty_struct_thread_dbg,
        "jitty_struct_thread",
        Version::Debug,
        &["foo"],
        0,
        false,
        true
    );

    jit!(
        jitty_struct_thread_opt,
        "jitty_struct_thread",
        Version::Optimized,
        &["foo"],
        0,
        false,
        true
    );

    jit!(
        jitty_proc_fs_lookup,
        "jitty_proc_fs_lookup",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        jitty_proc_fs_lookup_dbg,
        "jitty_proc_fs_lookup",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    jit!(
        jitty_proc_fs_lookup_opt,
        "jitty_proc_fs_lookup",
        Version::Optimized,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_returnaddress,
        "intrinsic_returnaddress",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_returnaddress_dbg,
        "intrinsic_returnaddress",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_returnaddress_opt,
        "intrinsic_returnaddress",
        Version::Optimized,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_clz,
        "intrinsic_clz",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_clz_dbg,
        "intrinsic_clz",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_clz_opt,
        "intrinsic_clz",
        Version::Optimized,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_ffs,
        "intrinsic_ffs",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_ffs_dbg,
        "intrinsic_ffs",
        Version::Debug,
        &[],
        0,
        false,
        true
    );

    jit!(
        intrinsic_ffs_opt,
        "intrinsic_ffs",
        Version::Optimized,
        &[],
        0,
        false,
        true
    );

    jit!(
        atomic_fence,
        "atomic_fence",
        Version::Default,
        &["foo"],
        0,
        false,
        true
    );

    jit!(
        atomic_fence_dbg,
        "atomic_fence",
        Version::Debug,
        &["foo"],
        0,
        false,
        true
    );

    jit!(
        atomic_fence_opt,
        "atomic_fence",
        Version::Optimized,
        &["foo"],
        0,
        false,
        true
    );

    jit!(
        tacle_adpcm_dec,
        "tacle_adpcm_dec",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_adpcm_enc,
        "tacle_adpcm_enc",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_ammunition,
        "tacle_ammunition",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_anagram,
        "tacle_anagram",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_cjpeg_transupp,
        "tacle_cjpeg_transupp",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_g723_enc,
        "tacle_g723_enc",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_gsm_enc,
        "tacle_gsm_enc",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_gsm_dec,
        "tacle_gsm_dec",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_cjpeg_wrbmp,
        "tacle_cjpeg_wrbmp",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_dijkstra,
        "tacle_dijkstra",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_huff_dec,
        "tacle_huff_dec",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_huff_enc,
        "tacle_huff_enc",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_petrinet,
        "tacle_petrinet",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(
        tacle_statemate,
        "tacle_statemate",
        Version::Default,
        &[],
        0,
        false,
        true
    );

    jit!(btree, "btree", Version::Default, &[], 0, false, true);
}
