#![cfg(test)]

extern crate std;

use std::ffi::OsString;
use std::fs;
use std::fs::OpenOptions;
use std::io;
use std::io::BufRead;
use std::io::Write;
use std::path;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;
use std::string::String;

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerConfiguration;
use crate::tests::common;

use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

#[derive(Debug)]
enum Version {
    Default,
    Debug,
    Optimized,
}

fn compare_output(expected_output_file: &path::Path, got_output_file: &path::Path) {
    let _ = std::fs::create_dir_all(expected_output_file.parent().unwrap());
    let _ = std::fs::create_dir_all(got_output_file.parent().unwrap());

    let expected_output_file = fs::OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .open(expected_output_file)
        .unwrap();
    let expected_output_file_reader = io::BufReader::new(expected_output_file);
    let mut expected_output = expected_output_file_reader.lines().map(|l| l.unwrap());

    let got_output_file = fs::OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .open(got_output_file)
        .unwrap();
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

mod asm {
    use super::*;

    fn __compile_asm(
        fn_name: &'static str,
        test_name: &'static str,
        version: Version,
        args: &[&'static str],
        exit_value: i32,
        spectrev1_mitigation: bool,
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

        // Compile assembly file
        let input_bc_str = std::format!("./test_inputs/{}/test{}.bc", test_name, suffix);
        let input_bc_path = Path::new(input_bc_str.as_str());

        let base = match spectrev1_mitigation {
            false => "./test_outputs/asm",
            true => "./test_outputs/asm/spectrev1_mitigation",
        };

        let output_asm_str = std::format!("{}/{}{}.S", base, fn_name, suffix);
        let output_asm_path = Path::new(output_asm_str.as_str());

        let output_elf_str = std::format!("{}/{}.elf", base, fn_name);
        let output_elf_path = Path::new(output_elf_str.as_str());

        let output_txt_str = std::format!("{}/{}.txt", base, fn_name);
        let output_txt_path = Path::new(output_txt_str.as_str());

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

        // Open output file
        log::info!("{}: Open output file", fn_name);
        let _ = fs::create_dir_all(
            output_asm_path
                .parent()
                .expect("Unable to create output directory"),
        );
        let _ = fs::create_dir_all(
            output_elf_path
                .parent()
                .expect("Unable to create output directory"),
        );
        let _ = fs::create_dir_all(
            output_txt_path
                .parent()
                .expect("Unable to create output directory"),
        );
        let output = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(output_asm_path)
            .expect("Unable to open output file");

        // Create compiler
        log::info!("{}: Prepare Compiler instance", fn_name);
        let mut compiler_config = CompilerConfiguration::default();
        compiler_config.spectrev1_mitigation = spectrev1_mitigation;
        Compiler::asm(bitcode, output, &compiler_config)
            .expect("Unable to create compiler instance");

        let mut command = Command::new("gcc");
        command.arg(OsString::from(output_asm_str.as_str()));
        command.arg(OsString::from("-no-pie"));
        command.arg(OsString::from("-o"));
        command.arg(OsString::from(output_elf_str.as_str()));
        if let Err(error) = command.status() {
            panic!("Unable to execute command \"{:?}\": {}", command, error);
        };

        // Run ELF
        let output = Command::new(output_elf_path)
            .args(args)
            .stdout(Stdio::piped())
            .output()
            .expect("Unable to run command");
        let status = output.status;
        match status.code() {
            Some(code) => assert!(code == exit_value),
            None => {
                // Process was probability terminated by signal
                #[cfg(target_family = "unix")]
                let signal =
                    <std::process::ExitStatus as std::os::unix::process::ExitStatusExt>::signal(
                        &status,
                    )
                    .unwrap();

                #[cfg(target_family = "windows")]
                let signal =
                    <std::process::ExitStatus as std::os::windows::process::ExitStatusExt>::signal(
                        &status,
                    )
                    .unwrap();

                assert!(signal == exit_value);
            }
        };

        // Write output to file
        let output_txt_str = std::format!("{}/{}.txt", base, fn_name);
        let output_txt_path = Path::new(output_txt_str.as_str());
        let mut output_txt_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(output_txt_path)
            .unwrap();
        write!(
            output_txt_file,
            "{}",
            String::from_utf8(output.stdout).unwrap()
        )
        .unwrap();
        drop(output_txt_file);

        // Compare output
        let input_txt_str = std::format!("./test_inputs/{}/stdout.txt", test_name);
        let input_txt_path = Path::new(input_txt_str.as_str());
        compare_output(output_txt_path, input_txt_path);
    }

    macro_rules! compile_asm {
        ($fn_name:ident, $test_name:expr, $version:expr, $args:expr, $exit_value:expr, $spectrev1_mitigation:expr) => {
            #[test]
            fn $fn_name() {
                __compile_asm(
                    stringify!($fn_name),
                    $test_name,
                    $version,
                    $args,
                    $exit_value,
                    $spectrev1_mitigation,
                );
            }
        };
    }

    compile_asm!(
        main_return_42,
        "main_return_42",
        Version::Default,
        &[],
        42,
        false
    );

    compile_asm!(
        main_return_42_dbg,
        "main_return_42",
        Version::Debug,
        &[],
        42,
        false
    );

    compile_asm!(
        main_return_42_opt,
        "main_return_42",
        Version::Optimized,
        &[],
        42,
        false
    );

    compile_asm!(
        main_for_loop,
        "main_for_loop",
        Version::Default,
        &[],
        8,
        false
    );

    compile_asm!(
        main_for_loop_dbg,
        "main_for_loop",
        Version::Debug,
        &[],
        8,
        false
    );

    compile_asm!(
        main_for_loop_opt,
        "main_for_loop",
        Version::Optimized,
        &[],
        8,
        false
    );

    compile_asm!(
        main_if_else_0,
        "main_if_else",
        Version::Default,
        &[],
        1,
        false
    );

    compile_asm!(
        main_if_else_dbg_0,
        "main_if_else",
        Version::Debug,
        &[],
        1,
        false
    );

    compile_asm!(
        main_if_else_opt_0,
        "main_if_else",
        Version::Optimized,
        &[],
        1,
        false
    );

    compile_asm!(
        main_if_else_1,
        "main_if_else",
        Version::Default,
        &["foo"],
        2,
        false
    );

    compile_asm!(
        main_if_else_dbg_1,
        "main_if_else",
        Version::Debug,
        &["foo"],
        2,
        false
    );

    compile_asm!(
        main_if_else_opt_1,
        "main_if_else",
        Version::Optimized,
        &["foo"],
        2,
        false
    );

    compile_asm!(
        main_if_else_2,
        "main_if_else",
        Version::Default,
        &["foo", "bar"],
        2,
        false
    );

    compile_asm!(
        main_if_else_dbg_2,
        "main_if_else",
        Version::Debug,
        &["foo", "bar"],
        2,
        false
    );

    compile_asm!(
        main_if_else_opt_2,
        "main_if_else",
        Version::Optimized,
        &["foo", "bar"],
        2,
        false
    );

    compile_asm!(
        main_switch_0,
        "main_switch",
        Version::Default,
        &[],
        42,
        false
    );

    compile_asm!(
        main_switch_dbg_0,
        "main_switch",
        Version::Debug,
        &[],
        42,
        false
    );

    compile_asm!(
        main_switch_opt_0,
        "main_switch",
        Version::Optimized,
        &[],
        42,
        false
    );

    compile_asm!(
        main_switch_1,
        "main_switch",
        Version::Default,
        &["foo"],
        64,
        false
    );

    compile_asm!(
        main_switch_dbg_1,
        "main_switch",
        Version::Debug,
        &["foo"],
        64,
        false
    );

    compile_asm!(
        main_switch_opt_1,
        "main_switch",
        Version::Optimized,
        &["foo"],
        64,
        false
    );

    compile_asm!(main_call, "main_call", Version::Default, &[], 3, false);

    compile_asm!(main_call_dbg, "main_call", Version::Debug, &[], 3, false);

    compile_asm!(
        main_call_opt,
        "main_call",
        Version::Optimized,
        &[],
        3,
        false
    );

    compile_asm!(
        main_return_argc_0,
        "main_return_argc",
        Version::Default,
        &[],
        1,
        false
    );

    compile_asm!(
        main_return_argc_dbg_0,
        "main_return_argc",
        Version::Debug,
        &[],
        1,
        false
    );

    compile_asm!(
        main_return_argc_opt_0,
        "main_return_argc",
        Version::Optimized,
        &[],
        1,
        false
    );

    compile_asm!(
        main_return_argc_1,
        "main_return_argc",
        Version::Default,
        &["foo", "bar"],
        3,
        false
    );

    compile_asm!(
        main_return_argc_dbg_1,
        "main_return_argc",
        Version::Debug,
        &["foo", "bar"],
        3,
        false
    );

    compile_asm!(
        main_return_argc_opt_1,
        "main_return_argc",
        Version::Optimized,
        &["foo", "bar"],
        3,
        false
    );

    compile_asm!(
        main_add,
        "main_add",
        Version::Default,
        &["foo", "bar"],
        6,
        false
    );

    compile_asm!(
        main_add_dbg,
        "main_add",
        Version::Debug,
        &["foo", "bar"],
        6,
        false
    );

    compile_asm!(
        main_add_opt,
        "main_add",
        Version::Optimized,
        &["foo", "bar"],
        6,
        false
    );

    compile_asm!(
        main_sub,
        "main_sub",
        Version::Default,
        &["foo", "bar"],
        78,
        false
    );

    compile_asm!(
        main_sub_dbg,
        "main_sub",
        Version::Debug,
        &["foo", "bar"],
        78,
        false
    );

    compile_asm!(
        main_sub_opt,
        "main_sub",
        Version::Optimized,
        &["foo", "bar"],
        78,
        false
    );

    compile_asm!(
        main_mul,
        "main_mul",
        Version::Default,
        &["foo", "bar"],
        189,
        false
    );

    compile_asm!(
        main_mul_dbg,
        "main_mul",
        Version::Debug,
        &["foo", "bar"],
        189,
        false
    );

    compile_asm!(
        main_mul_opt,
        "main_mul",
        Version::Optimized,
        &["foo", "bar"],
        189,
        false
    );

    compile_asm!(main_or, "main_or", Version::Default, &["foo"], 11, false);

    compile_asm!(main_or_dbg, "main_or", Version::Debug, &["foo"], 11, false);

    compile_asm!(
        main_or_opt,
        "main_or",
        Version::Optimized,
        &["foo"],
        11,
        false
    );

    compile_asm!(main_xor, "main_xor", Version::Default, &["foo"], 11, false);

    compile_asm!(
        main_xor_dbg,
        "main_xor",
        Version::Debug,
        &["foo"],
        11,
        false
    );

    compile_asm!(
        main_xor_opt,
        "main_xor",
        Version::Optimized,
        &["foo"],
        11,
        false
    );

    compile_asm!(
        main_array,
        "main_array",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_array_dbg,
        "main_array",
        Version::Debug,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_array_opt,
        "main_array",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_array_2d,
        "main_array_2d",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        main_array_2d_dbg,
        "main_array_2d",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        main_array_2d_opt,
        "main_array_2d",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        main_struct,
        "main_struct",
        Version::Default,
        &["foo"],
        74,
        false
    );

    compile_asm!(
        main_struct_dbg,
        "main_struct",
        Version::Debug,
        &["foo"],
        74,
        false
    );

    compile_asm!(
        main_struct_opt,
        "main_struct",
        Version::Optimized,
        &["foo"],
        74,
        false
    );

    compile_asm!(
        main_trunc,
        "main_trunc",
        Version::Default,
        &["foo"],
        0xc2,
        false
    );

    compile_asm!(
        main_trunc_dbg,
        "main_trunc",
        Version::Debug,
        &["foo"],
        0xc2,
        false
    );

    compile_asm!(
        main_trunc_opt,
        "main_trunc",
        Version::Optimized,
        &["foo"],
        0xc2,
        false
    );

    compile_asm!(
        main_phi,
        "main_phi",
        Version::Default,
        &["c", "c"],
        0,
        false
    );

    compile_asm!(
        main_phi_dbg,
        "main_phi",
        Version::Debug,
        &["c", "c"],
        0,
        false
    );

    compile_asm!(
        main_phi_opt,
        "main_phi",
        Version::Optimized,
        &["c", "c"],
        0,
        false
    );

    compile_asm!(
        main_fibonacci,
        "main_fibonacci",
        Version::Default,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        main_fibonacci_dbg,
        "main_fibonacci",
        Version::Debug,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        main_fibonacci_opt,
        "main_fibonacci",
        Version::Optimized,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        main_global_var,
        "main_global_var",
        Version::Default,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_global_var_dbg,
        "main_global_var",
        Version::Debug,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_global_var_opt,
        "main_global_var",
        Version::Optimized,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_global_var_array,
        "main_global_var_array",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_global_var_array_dbg,
        "main_global_var_array",
        Version::Debug,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_global_var_array_opt,
        "main_global_var_array",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_global_var_struct,
        "main_global_var_struct",
        Version::Default,
        &["foo"],
        6,
        false
    );

    compile_asm!(
        main_global_var_struct_dbg,
        "main_global_var_struct",
        Version::Debug,
        &["foo"],
        6,
        false
    );

    compile_asm!(
        main_global_var_struct_opt,
        "main_global_var_struct",
        Version::Optimized,
        &["foo"],
        6,
        false
    );

    compile_asm!(
        main_fn_ptr,
        "main_fn_ptr",
        Version::Default,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_fn_ptr_dbg,
        "main_fn_ptr",
        Version::Debug,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_fn_ptr_opt,
        "main_fn_ptr",
        Version::Optimized,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        intrinsic_memcpy,
        "intrinsic_memcpy",
        Version::Default,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        intrinsic_memcpy_dbg,
        "intrinsic_memcpy",
        Version::Debug,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        intrinsic_memcpy_opt,
        "intrinsic_memcpy",
        Version::Optimized,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        bubble_sort_generic,
        "bubble_sort_generic",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        bubble_sort_generic_dbg,
        "bubble_sort_generic",
        Version::Debug,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        bubble_sort_generic_opt,
        "bubble_sort_generic",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_strlen,
        "main_strlen",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_strlen_dbg,
        "main_strlen",
        Version::Debug,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_strlen_opt,
        "main_strlen",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_strlen_extended,
        "main_strlen_extended",
        Version::Default,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_asm!(
        main_strlen_extended_dbg,
        "main_strlen_extended",
        Version::Debug,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_asm!(
        main_strlen_extended_opt,
        "main_strlen_extended",
        Version::Optimized,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_asm!(
        main_strcmp_0,
        "main_strcmp",
        Version::Default,
        &[],
        254,
        false
    );

    compile_asm!(
        main_strcmp_0_dbg,
        "main_strcmp",
        Version::Debug,
        &[],
        254,
        false
    );

    compile_asm!(
        main_strcmp_0_opt,
        "main_strcmp",
        Version::Optimized,
        &[],
        254,
        false
    );

    compile_asm!(
        main_strcmp_1,
        "main_strcmp",
        Version::Default,
        &["123", "321"],
        255,
        false
    );

    compile_asm!(
        main_strcmp_1_dbg,
        "main_strcmp",
        Version::Debug,
        &["123", "321"],
        255,
        false
    );

    compile_asm!(
        main_strcmp_1_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "321"],
        255,
        false
    );

    compile_asm!(
        main_strcmp_2,
        "main_strcmp",
        Version::Default,
        &["321", "123"],
        1,
        false
    );

    compile_asm!(
        main_strcmp_2_dbg,
        "main_strcmp",
        Version::Debug,
        &["321", "123"],
        1,
        false
    );

    compile_asm!(
        main_strcmp_2_opt,
        "main_strcmp",
        Version::Optimized,
        &["321", "123"],
        1,
        false
    );

    compile_asm!(
        main_strcmp_3,
        "main_strcmp",
        Version::Default,
        &["123", "123"],
        0,
        false
    );

    compile_asm!(
        main_strcmp_3_dbg,
        "main_strcmp",
        Version::Debug,
        &["123", "123"],
        0,
        false
    );

    compile_asm!(
        main_strcmp_3_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "123"],
        0,
        false
    );

    compile_asm!(atoi_0, "atoi", Version::Default, &["0"], 0, false);

    compile_asm!(atoi_0_dbg, "atoi", Version::Debug, &["0"], 0, false);

    compile_asm!(atoi_0_opt, "atoi", Version::Optimized, &["0"], 0, false);

    compile_asm!(atoi_1, "atoi", Version::Default, &["42"], 42, false);

    compile_asm!(atoi_1_dbg, "atoi", Version::Debug, &["42"], 42, false);

    compile_asm!(atoi_1_opt, "atoi", Version::Optimized, &["42"], 42, false);

    compile_asm!(atoi_2, "atoi", Version::Default, &["-2"], 254, false);

    compile_asm!(atoi_2_dbg, "atoi", Version::Debug, &["-2"], 254, false);

    compile_asm!(atoi_2_opt, "atoi", Version::Optimized, &["-2"], 254, false);

    compile_asm!(
        main_div,
        "main_div",
        Version::Default,
        &["1", "2", "3",],
        8,
        false
    );

    compile_asm!(
        main_div_dbg,
        "main_div",
        Version::Debug,
        &["1", "2", "3",],
        8,
        false
    );

    compile_asm!(
        main_div_opt,
        "main_div",
        Version::Optimized,
        &["1", "2", "3",],
        8,
        false
    );

    compile_asm!(
        jitty_spinlock,
        "jitty_spinlock",
        Version::Default,
        &[],
        156,
        false
    );

    compile_asm!(
        jitty_spinlock_dbg,
        "jitty_spinlock",
        Version::Debug,
        &[],
        156,
        false
    );

    compile_asm!(
        jitty_spinlock_opt,
        "jitty_spinlock",
        Version::Optimized,
        &[],
        156,
        false
    );

    compile_asm!(
        main_spilling,
        "main_spilling",
        Version::Default,
        &[],
        120,
        false
    );

    compile_asm!(
        parameter_on_stack,
        "parameter_on_stack",
        Version::Default,
        &[],
        36,
        false
    );

    compile_asm!(
        parameter_on_stack_dbg,
        "parameter_on_stack",
        Version::Debug,
        &[],
        36,
        false
    );

    compile_asm!(
        parameter_on_stack_opt,
        "parameter_on_stack",
        Version::Optimized,
        &[],
        36,
        false
    );

    compile_asm!(var_args, "var_args", Version::Default, &[], 36, false);

    compile_asm!(var_args_dbg, "var_args", Version::Debug, &[], 36, false);

    // TODO: Error in Linear Scan
    // compile_asm!(var_args_opt, "var_args", Version::Optimized, &[], 36, false);

    compile_asm!(
        jitty_ticketlock,
        "jitty_ticketlock",
        Version::Default,
        &[],
        156,
        false
    );

    compile_asm!(
        jitty_ticketlock_dbg,
        "jitty_ticketlock",
        Version::Debug,
        &[],
        156,
        false
    );

    compile_asm!(
        jitty_ticketlock_opt,
        "jitty_ticketlock",
        Version::Optimized,
        &[],
        156,
        false
    );

    compile_asm!(
        var_args_stack_alignment,
        "var_args_stack_alignment",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        var_args_stack_alignment_dbg,
        "var_args_stack_alignment",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        var_args_stack_alignment_opt,
        "var_args_stack_alignment",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(libc_printf, "libc_printf", Version::Default, &[], 31, false);

    compile_asm!(
        libc_printf_dbg,
        "libc_printf",
        Version::Debug,
        &[],
        31,
        false
    );

    compile_asm!(
        libc_printf_opt,
        "libc_printf",
        Version::Optimized,
        &[],
        31,
        false
    );

    compile_asm!(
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
        false
    );

    compile_asm!(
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
        false
    );

    compile_asm!(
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
        false
    );

    compile_asm!(
        jitty_printf,
        "jitty_printf",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_printf_dbg,
        "jitty_printf",
        Version::Debug,
        &[],
        0,
        false
    );

    // TODO: Requires support for additional attributes in parser
    // compile_asm!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, false);

    compile_asm!(
        libc_fprintf,
        "libc_fprintf",
        Version::Default,
        &["foo", "bar"],
        0,
        false
    );

    compile_asm!(
        libc_fprintf_dbg,
        "libc_fprintf",
        Version::Debug,
        &["foo", "bar"],
        0,
        false
    );

    compile_asm!(
        libc_fprintf_opt,
        "libc_fprintf",
        Version::Optimized,
        &["foo", "bar"],
        0,
        false
    );

    compile_asm!(
        main_reachable_no_return,
        "main_reachable_no_return",
        Version::Default,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_asm!(
        main_reachable_no_return_dbg,
        "main_reachable_no_return",
        Version::Debug,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_asm!(
        main_reachable_no_return_opt,
        "main_reachable_no_return",
        Version::Optimized,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_asm!(
        main_assert,
        "main_assert",
        Version::Default,
        &["42"],
        42,
        false
    );

    compile_asm!(
        main_assert_dbg,
        "main_assert",
        Version::Debug,
        &["42"],
        42,
        false
    );

    compile_asm!(
        main_assert_opt,
        "main_assert",
        Version::Optimized,
        &["42"],
        42,
        false
    );

    compile_asm!(
        main_int_ptr_casts,
        "main_int_ptr_casts",
        Version::Default,
        &["42"],
        2,
        false
    );

    compile_asm!(
        main_int_ptr_casts_dbg,
        "main_int_ptr_casts",
        Version::Debug,
        &["42"],
        2,
        false
    );

    compile_asm!(
        main_int_ptr_casts_opt,
        "main_int_ptr_casts",
        Version::Optimized,
        &["42"],
        2,
        false
    );

    compile_asm!(
        atomic_add_sub,
        "atomic_add_sub",
        Version::Default,
        &[],
        4,
        false
    );

    compile_asm!(
        atomic_add_sub_dbg,
        "atomic_add_sub",
        Version::Debug,
        &[],
        4,
        false
    );

    compile_asm!(
        atomic_add_sub_opt,
        "atomic_add_sub",
        Version::Optimized,
        &[],
        4,
        false
    );

    compile_asm!(atomic_or, "atomic_or", Version::Default, &[], 127, false);

    compile_asm!(atomic_or_dbg, "atomic_or", Version::Debug, &[], 127, false);

    // TODO: Error in Linear Scan
    // compile_asm!(atomic_or_opt, "atomic_or", Version::Optimized, &[], 127, false);

    compile_asm!(atomic_and, "atomic_and", Version::Default, &[], 128, false);

    compile_asm!(
        atomic_and_dbg,
        "atomic_and",
        Version::Debug,
        &[],
        128,
        false
    );

    // TODO: Errand in Linear Scan
    // compile_asm!(atomic_and_opt, "atomic_and", Version::Optimized, &[], 128, false);

    compile_asm!(
        main_array_odd,
        "main_array_odd",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        main_array_odd_dbg,
        "main_array_odd",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        main_array_odd_opt,
        "main_array_odd",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        main_ptr_constants,
        "main_ptr_constants",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        main_ptr_constants_dbg,
        "main_ptr_constants",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        main_ptr_constants_opt,
        "main_ptr_constants",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        main_callbacks_0,
        "main_callbacks",
        Version::Default,
        &[],
        4,
        false
    );

    compile_asm!(
        main_callbacks_dbg_0,
        "main_callbacks",
        Version::Debug,
        &[],
        4,
        false
    );

    compile_asm!(
        main_callbacks_opt_0,
        "main_callbacks",
        Version::Optimized,
        &[],
        4,
        false
    );

    compile_asm!(
        main_callbacks_1,
        "main_callbacks",
        Version::Default,
        &["foo"],
        9,
        false
    );

    compile_asm!(
        main_callbacks_dbg_1,
        "main_callbacks",
        Version::Debug,
        &["foo"],
        9,
        false
    );

    compile_asm!(
        main_callbacks_opt_1,
        "main_callbacks",
        Version::Optimized,
        &["foo"],
        9,
        false
    );

    compile_asm!(
        main_128_byte_reg,
        "main_128_byte_reg",
        Version::Default,
        &[],
        66,
        false
    );

    compile_asm!(
        main_128_byte_reg_dbg,
        "main_128_byte_reg",
        Version::Debug,
        &[],
        66,
        false
    );

    // TODO: Requires support for aggregated constants in parser
    // compile_asm!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, false);

    // XXX: Disable duffs device due to irreducable control flow
    // compile_asm!(duffs_device, "duffs_device", Version::Default, &[], 0, false);
    // compile_asm!(duffs_device_dbg, "duffs_device", Version::Debug, &[], 0, false);
    // compile_asm!(duffs_device_opt, "duffs_device", Version::Optimized, &[], 0, false);

    compile_asm!(
        intrinsic_memset,
        "intrinsic_memset",
        Version::Default,
        &["foo"],
        10,
        false
    );

    compile_asm!(
        intrinsic_memset_dbg,
        "intrinsic_memset",
        Version::Debug,
        &["foo"],
        10,
        false
    );

    compile_asm!(
        intrinsic_memset_opt,
        "intrinsic_memset",
        Version::Optimized,
        &["foo"],
        10,
        false
    );

    compile_asm!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, false);

    compile_asm!(
        atomic_fn_dbg,
        "atomic_fn",
        Version::Debug,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        atomic_fn_opt,
        "atomic_fn",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        atomic_fence,
        "atomic_fence",
        Version::Default,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        atomic_fence_dbg,
        "atomic_fence",
        Version::Debug,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        atomic_fence_opt,
        "atomic_fence",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_large_intermediate,
        "main_large_intermediate",
        Version::Default,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_large_intermediate_dbg,
        "main_large_intermediate",
        Version::Debug,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_large_intermediate_opt,
        "main_large_intermediate",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        jitty_struct_thread,
        "jitty_struct_thread",
        Version::Default,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        jitty_struct_thread_dbg,
        "jitty_struct_thread",
        Version::Debug,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        jitty_struct_thread_opt,
        "jitty_struct_thread",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_rev_for_loop,
        "main_rev_for_loop",
        Version::Default,
        &["1", "2", "3"],
        4,
        false
    );

    compile_asm!(
        main_rev_for_loop_dbg,
        "main_rev_for_loop",
        Version::Debug,
        &["1", "2", "3"],
        4,
        false
    );

    compile_asm!(
        main_rev_for_loop_opt,
        "main_rev_for_loop",
        Version::Optimized,
        &["1", "2", "3"],
        4,
        false
    );

    compile_asm!(
        main_nested_call,
        "main_nested_call",
        Version::Default,
        &[],
        5,
        false
    );

    compile_asm!(
        main_nested_call_dbg,
        "main_nested_call",
        Version::Debug,
        &[],
        5,
        false
    );

    compile_asm!(
        main_nested_call_opt,
        "main_nested_call",
        Version::Optimized,
        &[],
        5,
        false
    );

    compile_asm!(
        jitty_proc_fs_lookup,
        "jitty_proc_fs_lookup",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_proc_fs_lookup_dbg,
        "jitty_proc_fs_lookup",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_proc_fs_lookup_opt,
        "jitty_proc_fs_lookup",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_net_ipv6_generate_flow_label,
        "jitty_net_ipv6_generate_flow_label",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_net_ipv6_generate_flow_label_dbg,
        "jitty_net_ipv6_generate_flow_label",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_net_ipv6_generate_flow_label_opt,
        "jitty_net_ipv6_generate_flow_label",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_returnaddress,
        "intrinsic_returnaddress",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_returnaddress_dbg,
        "intrinsic_returnaddress",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_returnaddress_opt,
        "intrinsic_returnaddress",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_clz,
        "intrinsic_clz",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_clz_dbg,
        "intrinsic_clz",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_clz_opt,
        "intrinsic_clz",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_ffs,
        "intrinsic_ffs",
        Version::Default,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_ffs_dbg,
        "intrinsic_ffs",
        Version::Debug,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_ffs_opt,
        "intrinsic_ffs",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_asm!(
        tacle_adpcm_dec,
        "tacle_adpcm_dec",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_adpcm_enc,
        "tacle_adpcm_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_ammunition,
        "tacle_ammunition",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_anagram,
        "tacle_anagram",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_cjpeg_transupp,
        "tacle_cjpeg_transupp",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_g723_enc,
        "tacle_g723_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_gsm_enc,
        "tacle_gsm_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_gsm_dec,
        "tacle_gsm_dec",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_cjpeg_wrbmp,
        "tacle_cjpeg_wrbmp",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_dijkstra,
        "tacle_dijkstra",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_huff_dec,
        "tacle_huff_dec",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_huff_enc,
        "tacle_huff_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_petrinet,
        "tacle_petrinet",
        Version::Default,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_statemate,
        "tacle_statemate",
        Version::Default,
        &[],
        0,
        false
    );

    // TODO: todo!() in lowering pass of llvm-ir-compiler
    // compile_asm!(tacle_h264_dec, "tacle_h264_dec", Version::Default, &[], 0, false);
    // compile_asm!(tacle_ndes, "tacle_ndes", Version::Default, &[], 0, false);
    // compile_asm!(tacle_rijndael_dec, "tacle_rijndael_dec", Version::Default, &[], 0, false);
    // compile_asm!(tacle_rijndael_enc, "tacle_rijndael_enc", Version::Default, &[], 0, false);

    // TODO: Error in Linear Scan
    // compile_asm!(tacle_mpeg2, "tacle_mpeg2", Version::Default, &[], 0, false);

    // TODO: llvm-ir-parser fails
    // compile_asm!(tacle_audiobeam, "tacle_audiobeam", Version::Default, &[], 0, false);
    // compile_asm!(tacle_epic, "tacle_epic", Version::Default, &[], 0, false);
    // compile_asm!(tacle_fmref, "tacle_fmref", Version::Default, &[], 0, false);
    // compile_asm!(tacle_susan, "tacle_susan", Version::Default, &[], 0, false);

    mod spectrev1_mitigation {
        use super::*;

        compile_asm!(
            main_return_42,
            "main_return_42",
            Version::Default,
            &[],
            42,
            true
        );

        compile_asm!(
            main_return_42_dbg,
            "main_return_42",
            Version::Debug,
            &[],
            42,
            true
        );

        compile_asm!(
            main_return_42_opt,
            "main_return_42",
            Version::Optimized,
            &[],
            42,
            true
        );

        compile_asm!(
            main_for_loop,
            "main_for_loop",
            Version::Default,
            &[],
            8,
            true
        );

        compile_asm!(
            main_for_loop_dbg,
            "main_for_loop",
            Version::Debug,
            &[],
            8,
            true
        );

        compile_asm!(
            main_for_loop_opt,
            "main_for_loop",
            Version::Optimized,
            &[],
            8,
            true
        );

        compile_asm!(
            main_if_else_0,
            "main_if_else",
            Version::Default,
            &[],
            1,
            true
        );

        compile_asm!(
            main_if_else_dbg_0,
            "main_if_else",
            Version::Debug,
            &[],
            1,
            true
        );

        compile_asm!(
            main_if_else_opt_0,
            "main_if_else",
            Version::Optimized,
            &[],
            1,
            true
        );

        compile_asm!(
            main_if_else_1,
            "main_if_else",
            Version::Default,
            &["foo"],
            2,
            true
        );

        compile_asm!(
            main_if_else_dbg_1,
            "main_if_else",
            Version::Debug,
            &["foo"],
            2,
            true
        );

        compile_asm!(
            main_if_else_opt_1,
            "main_if_else",
            Version::Optimized,
            &["foo"],
            2,
            true
        );

        compile_asm!(
            main_if_else_2,
            "main_if_else",
            Version::Default,
            &["foo", "bar"],
            2,
            true
        );

        compile_asm!(
            main_if_else_dbg_2,
            "main_if_else",
            Version::Debug,
            &["foo", "bar"],
            2,
            true
        );

        compile_asm!(
            main_if_else_opt_2,
            "main_if_else",
            Version::Optimized,
            &["foo", "bar"],
            2,
            true
        );

        compile_asm!(
            main_switch_0,
            "main_switch",
            Version::Default,
            &[],
            42,
            true
        );

        compile_asm!(
            main_switch_dbg_0,
            "main_switch",
            Version::Debug,
            &[],
            42,
            true
        );

        compile_asm!(
            main_switch_opt_0,
            "main_switch",
            Version::Optimized,
            &[],
            42,
            true
        );

        compile_asm!(
            main_switch_1,
            "main_switch",
            Version::Default,
            &["foo"],
            64,
            true
        );

        compile_asm!(
            main_switch_dbg_1,
            "main_switch",
            Version::Debug,
            &["foo"],
            64,
            true
        );

        compile_asm!(
            main_switch_opt_1,
            "main_switch",
            Version::Optimized,
            &["foo"],
            64,
            true
        );

        compile_asm!(main_call, "main_call", Version::Default, &[], 3, true);

        compile_asm!(main_call_dbg, "main_call", Version::Debug, &[], 3, true);

        compile_asm!(main_call_opt, "main_call", Version::Optimized, &[], 3, true);

        compile_asm!(
            main_return_argc_0,
            "main_return_argc",
            Version::Default,
            &[],
            1,
            true
        );

        compile_asm!(
            main_return_argc_dbg_0,
            "main_return_argc",
            Version::Debug,
            &[],
            1,
            true
        );

        compile_asm!(
            main_return_argc_opt_0,
            "main_return_argc",
            Version::Optimized,
            &[],
            1,
            true
        );

        compile_asm!(
            main_return_argc_1,
            "main_return_argc",
            Version::Default,
            &["foo", "bar"],
            3,
            true
        );

        compile_asm!(
            main_return_argc_dbg_1,
            "main_return_argc",
            Version::Debug,
            &["foo", "bar"],
            3,
            true
        );

        compile_asm!(
            main_return_argc_opt_1,
            "main_return_argc",
            Version::Optimized,
            &["foo", "bar"],
            3,
            true
        );

        compile_asm!(
            main_add,
            "main_add",
            Version::Default,
            &["foo", "bar"],
            6,
            true
        );

        compile_asm!(
            main_add_dbg,
            "main_add",
            Version::Debug,
            &["foo", "bar"],
            6,
            true
        );

        compile_asm!(
            main_add_opt,
            "main_add",
            Version::Optimized,
            &["foo", "bar"],
            6,
            true
        );

        compile_asm!(
            main_sub,
            "main_sub",
            Version::Default,
            &["foo", "bar"],
            78,
            true
        );

        compile_asm!(
            main_sub_dbg,
            "main_sub",
            Version::Debug,
            &["foo", "bar"],
            78,
            true
        );

        compile_asm!(
            main_sub_opt,
            "main_sub",
            Version::Optimized,
            &["foo", "bar"],
            78,
            true
        );

        compile_asm!(
            main_mul,
            "main_mul",
            Version::Default,
            &["foo", "bar"],
            189,
            true
        );

        compile_asm!(
            main_mul_dbg,
            "main_mul",
            Version::Debug,
            &["foo", "bar"],
            189,
            true
        );

        compile_asm!(
            main_mul_opt,
            "main_mul",
            Version::Optimized,
            &["foo", "bar"],
            189,
            true
        );

        compile_asm!(main_or, "main_or", Version::Default, &["foo"], 11, true);

        compile_asm!(main_or_dbg, "main_or", Version::Debug, &["foo"], 11, true);

        compile_asm!(
            main_or_opt,
            "main_or",
            Version::Optimized,
            &["foo"],
            11,
            true
        );

        compile_asm!(main_xor, "main_xor", Version::Default, &["foo"], 11, true);

        compile_asm!(main_xor_dbg, "main_xor", Version::Debug, &["foo"], 11, true);

        compile_asm!(
            main_xor_opt,
            "main_xor",
            Version::Optimized,
            &["foo"],
            11,
            true
        );

        compile_asm!(
            main_array,
            "main_array",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_array_dbg,
            "main_array",
            Version::Debug,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_array_opt,
            "main_array",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_array_2d,
            "main_array_2d",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            main_array_2d_dbg,
            "main_array_2d",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            main_array_2d_opt,
            "main_array_2d",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            main_struct,
            "main_struct",
            Version::Default,
            &["foo"],
            74,
            true
        );

        compile_asm!(
            main_struct_dbg,
            "main_struct",
            Version::Debug,
            &["foo"],
            74,
            true
        );

        compile_asm!(
            main_struct_opt,
            "main_struct",
            Version::Optimized,
            &["foo"],
            74,
            true
        );

        compile_asm!(
            main_trunc,
            "main_trunc",
            Version::Default,
            &["foo"],
            0xc2,
            true
        );

        compile_asm!(
            main_trunc_dbg,
            "main_trunc",
            Version::Debug,
            &["foo"],
            0xc2,
            true
        );

        compile_asm!(
            main_trunc_opt,
            "main_trunc",
            Version::Optimized,
            &["foo"],
            0xc2,
            true
        );

        compile_asm!(main_phi, "main_phi", Version::Default, &["c", "c"], 0, true);

        compile_asm!(
            main_phi_dbg,
            "main_phi",
            Version::Debug,
            &["c", "c"],
            0,
            true
        );

        compile_asm!(
            main_phi_opt,
            "main_phi",
            Version::Optimized,
            &["c", "c"],
            0,
            true
        );

        compile_asm!(
            main_fibonacci,
            "main_fibonacci",
            Version::Default,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            main_fibonacci_dbg,
            "main_fibonacci",
            Version::Debug,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            main_fibonacci_opt,
            "main_fibonacci",
            Version::Optimized,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            main_global_var,
            "main_global_var",
            Version::Default,
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_global_var_dbg,
            "main_global_var",
            Version::Debug,
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_global_var_opt,
            "main_global_var",
            Version::Optimized,
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_global_var_array,
            "main_global_var_array",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_global_var_array_dbg,
            "main_global_var_array",
            Version::Debug,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_global_var_array_opt,
            "main_global_var_array",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_global_var_struct,
            "main_global_var_struct",
            Version::Default,
            &["foo"],
            6,
            true
        );

        compile_asm!(
            main_global_var_struct_dbg,
            "main_global_var_struct",
            Version::Debug,
            &["foo"],
            6,
            true
        );

        compile_asm!(
            main_global_var_struct_opt,
            "main_global_var_struct",
            Version::Optimized,
            &["foo"],
            6,
            true
        );

        compile_asm!(
            main_fn_ptr,
            "main_fn_ptr",
            Version::Default,
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_fn_ptr_dbg,
            "main_fn_ptr",
            Version::Debug,
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_fn_ptr_opt,
            "main_fn_ptr",
            Version::Optimized,
            &["foo"],
            42,
            true
        );

        compile_asm!(
            intrinsic_memcpy,
            "intrinsic_memcpy",
            Version::Default,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            intrinsic_memcpy_dbg,
            "intrinsic_memcpy",
            Version::Debug,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            intrinsic_memcpy_opt,
            "intrinsic_memcpy",
            Version::Optimized,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            bubble_sort_generic,
            "bubble_sort_generic",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            bubble_sort_generic_dbg,
            "bubble_sort_generic",
            Version::Debug,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            bubble_sort_generic_opt,
            "bubble_sort_generic",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_strlen,
            "main_strlen",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_strlen_dbg,
            "main_strlen",
            Version::Debug,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_strlen_opt,
            "main_strlen",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_strlen_extended,
            "main_strlen_extended",
            Version::Default,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_asm!(
            main_strlen_extended_dbg,
            "main_strlen_extended",
            Version::Debug,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_asm!(
            main_strlen_extended_opt,
            "main_strlen_extended",
            Version::Optimized,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_asm!(
            main_strcmp_0,
            "main_strcmp",
            Version::Default,
            &[],
            254,
            true
        );

        compile_asm!(
            main_strcmp_0_dbg,
            "main_strcmp",
            Version::Debug,
            &[],
            254,
            true
        );

        compile_asm!(
            main_strcmp_0_opt,
            "main_strcmp",
            Version::Optimized,
            &[],
            254,
            true
        );

        compile_asm!(
            main_strcmp_1,
            "main_strcmp",
            Version::Default,
            &["123", "321"],
            255,
            true
        );

        compile_asm!(
            main_strcmp_1_dbg,
            "main_strcmp",
            Version::Debug,
            &["123", "321"],
            255,
            true
        );

        compile_asm!(
            main_strcmp_1_opt,
            "main_strcmp",
            Version::Optimized,
            &["123", "321"],
            255,
            true
        );

        compile_asm!(
            main_strcmp_2,
            "main_strcmp",
            Version::Default,
            &["321", "123"],
            1,
            true
        );

        compile_asm!(
            main_strcmp_2_dbg,
            "main_strcmp",
            Version::Debug,
            &["321", "123"],
            1,
            true
        );

        compile_asm!(
            main_strcmp_2_opt,
            "main_strcmp",
            Version::Optimized,
            &["321", "123"],
            1,
            true
        );

        compile_asm!(
            main_strcmp_3,
            "main_strcmp",
            Version::Default,
            &["123", "123"],
            0,
            true
        );

        compile_asm!(
            main_strcmp_3_dbg,
            "main_strcmp",
            Version::Debug,
            &["123", "123"],
            0,
            true
        );

        compile_asm!(
            main_strcmp_3_opt,
            "main_strcmp",
            Version::Optimized,
            &["123", "123"],
            0,
            true
        );

        compile_asm!(atoi_0, "atoi", Version::Default, &["0"], 0, true);

        compile_asm!(atoi_0_dbg, "atoi", Version::Debug, &["0"], 0, true);

        compile_asm!(atoi_0_opt, "atoi", Version::Optimized, &["0"], 0, true);

        compile_asm!(atoi_1, "atoi", Version::Default, &["42"], 42, true);

        compile_asm!(atoi_1_dbg, "atoi", Version::Debug, &["42"], 42, true);

        compile_asm!(atoi_1_opt, "atoi", Version::Optimized, &["42"], 42, true);

        compile_asm!(atoi_2, "atoi", Version::Default, &["-2"], 254, true);

        compile_asm!(atoi_2_dbg, "atoi", Version::Debug, &["-2"], 254, true);

        compile_asm!(atoi_2_opt, "atoi", Version::Optimized, &["-2"], 254, true);

        compile_asm!(
            main_div,
            "main_div",
            Version::Default,
            &["1", "2", "3",],
            8,
            true
        );

        compile_asm!(
            main_div_dbg,
            "main_div",
            Version::Debug,
            &["1", "2", "3",],
            8,
            true
        );

        compile_asm!(
            main_div_opt,
            "main_div",
            Version::Optimized,
            &["1", "2", "3",],
            8,
            true
        );

        compile_asm!(
            jitty_spinlock,
            "jitty_spinlock",
            Version::Default,
            &[],
            156,
            true
        );

        compile_asm!(
            jitty_spinlock_dbg,
            "jitty_spinlock",
            Version::Debug,
            &[],
            156,
            true
        );

        compile_asm!(
            jitty_spinlock_opt,
            "jitty_spinlock",
            Version::Optimized,
            &[],
            156,
            true
        );

        compile_asm!(
            main_spilling,
            "main_spilling",
            Version::Default,
            &[],
            120,
            true
        );

        compile_asm!(
            parameter_on_stack,
            "parameter_on_stack",
            Version::Default,
            &[],
            36,
            true
        );

        compile_asm!(
            parameter_on_stack_dbg,
            "parameter_on_stack",
            Version::Debug,
            &[],
            36,
            true
        );

        compile_asm!(
            parameter_on_stack_opt,
            "parameter_on_stack",
            Version::Optimized,
            &[],
            36,
            true
        );

        compile_asm!(var_args, "var_args", Version::Default, &[], 36, true);

        compile_asm!(var_args_dbg, "var_args", Version::Debug, &[], 36, true);

        // TODO: Error in Linear Scan
        // compile_asm!(var_args_opt, "var_args", Version::Optimized, &[], 36, true);

        compile_asm!(
            jitty_ticketlock,
            "jitty_ticketlock",
            Version::Default,
            &[],
            156,
            true
        );

        compile_asm!(
            jitty_ticketlock_dbg,
            "jitty_ticketlock",
            Version::Debug,
            &[],
            156,
            true
        );

        compile_asm!(
            jitty_ticketlock_opt,
            "jitty_ticketlock",
            Version::Optimized,
            &[],
            156,
            true
        );

        compile_asm!(
            var_args_stack_alignment,
            "var_args_stack_alignment",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            var_args_stack_alignment_dbg,
            "var_args_stack_alignment",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            var_args_stack_alignment_opt,
            "var_args_stack_alignment",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(libc_printf, "libc_printf", Version::Default, &[], 31, true);

        compile_asm!(
            libc_printf_dbg,
            "libc_printf",
            Version::Debug,
            &[],
            31,
            true
        );

        compile_asm!(
            libc_printf_opt,
            "libc_printf",
            Version::Optimized,
            &[],
            31,
            true
        );

        compile_asm!(
            list,
            "list",
            Version::Default,
            &[
                "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
                "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3",
                "f", "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2",
                "a3", "a4", "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2",
                "g3", "a2", "g2", "g3", "a3", "g3", "c"
            ],
            0,
            true
        );

        compile_asm!(
            list_dbg,
            "list",
            Version::Debug,
            &[
                "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
                "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3",
                "f", "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2",
                "a3", "a4", "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2",
                "g3", "a2", "g2", "g3", "a3", "g3", "c"
            ],
            0,
            true
        );

        compile_asm!(
            list_opt,
            "list",
            Version::Optimized,
            &[
                "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
                "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3",
                "f", "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2",
                "a3", "a4", "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2",
                "g3", "a2", "g2", "g3", "a3", "g3", "c"
            ],
            0,
            true
        );

        compile_asm!(jitty_printf, "jitty_printf", Version::Default, &[], 0, true);

        compile_asm!(
            jitty_printf_dbg,
            "jitty_printf",
            Version::Debug,
            &[],
            0,
            true
        );

        // TODO: Requires support for additional attributes in parser
        // compile_asm!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, true);

        compile_asm!(
            libc_fprintf,
            "libc_fprintf",
            Version::Default,
            &["foo", "bar"],
            0,
            true
        );

        compile_asm!(
            libc_fprintf_dbg,
            "libc_fprintf",
            Version::Debug,
            &["foo", "bar"],
            0,
            true
        );

        compile_asm!(
            libc_fprintf_opt,
            "libc_fprintf",
            Version::Optimized,
            &["foo", "bar"],
            0,
            true
        );

        compile_asm!(
            main_reachable_no_return,
            "main_reachable_no_return",
            Version::Default,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_asm!(
            main_reachable_no_return_dbg,
            "main_reachable_no_return",
            Version::Debug,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_asm!(
            main_reachable_no_return_opt,
            "main_reachable_no_return",
            Version::Optimized,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_asm!(
            main_assert,
            "main_assert",
            Version::Default,
            &["42"],
            42,
            true
        );

        compile_asm!(
            main_assert_dbg,
            "main_assert",
            Version::Debug,
            &["42"],
            42,
            true
        );

        compile_asm!(
            main_assert_opt,
            "main_assert",
            Version::Optimized,
            &["42"],
            42,
            true
        );

        compile_asm!(
            main_int_ptr_casts,
            "main_int_ptr_casts",
            Version::Default,
            &["42"],
            2,
            true
        );

        compile_asm!(
            main_int_ptr_casts_dbg,
            "main_int_ptr_casts",
            Version::Debug,
            &["42"],
            2,
            true
        );

        compile_asm!(
            main_int_ptr_casts_opt,
            "main_int_ptr_casts",
            Version::Optimized,
            &["42"],
            2,
            true
        );

        compile_asm!(
            atomic_add_sub,
            "atomic_add_sub",
            Version::Default,
            &[],
            4,
            true
        );

        compile_asm!(
            atomic_add_sub_dbg,
            "atomic_add_sub",
            Version::Debug,
            &[],
            4,
            true
        );

        compile_asm!(
            atomic_add_sub_opt,
            "atomic_add_sub",
            Version::Optimized,
            &[],
            4,
            true
        );

        compile_asm!(atomic_or, "atomic_or", Version::Default, &[], 127, true);

        compile_asm!(atomic_or_dbg, "atomic_or", Version::Debug, &[], 127, true);

        // TODO: Error in Linear Scan
        // compile_asm!(atomic_or_opt, "atomic_or", Version::Optimized, &[], 127, true);

        compile_asm!(atomic_and, "atomic_and", Version::Default, &[], 128, true);

        compile_asm!(atomic_and_dbg, "atomic_and", Version::Debug, &[], 128, true);

        // TODO: Errand in Linear Scan
        // compile_asm!(atomic_and_opt, "atomic_and", Version::Optimized, &[], 128, true);

        compile_asm!(
            main_array_odd,
            "main_array_odd",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            main_array_odd_dbg,
            "main_array_odd",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            main_array_odd_opt,
            "main_array_odd",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            main_ptr_constants,
            "main_ptr_constants",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            main_ptr_constants_dbg,
            "main_ptr_constants",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            main_ptr_constants_opt,
            "main_ptr_constants",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            main_callbacks_0,
            "main_callbacks",
            Version::Default,
            &[],
            4,
            true
        );

        compile_asm!(
            main_callbacks_dbg_0,
            "main_callbacks",
            Version::Debug,
            &[],
            4,
            true
        );

        compile_asm!(
            main_callbacks_opt_0,
            "main_callbacks",
            Version::Optimized,
            &[],
            4,
            true
        );

        compile_asm!(
            main_callbacks_1,
            "main_callbacks",
            Version::Default,
            &["foo"],
            9,
            true
        );

        compile_asm!(
            main_callbacks_dbg_1,
            "main_callbacks",
            Version::Debug,
            &["foo"],
            9,
            true
        );

        compile_asm!(
            main_callbacks_opt_1,
            "main_callbacks",
            Version::Optimized,
            &["foo"],
            9,
            true
        );

        compile_asm!(
            main_128_byte_reg,
            "main_128_byte_reg",
            Version::Default,
            &[],
            66,
            true
        );

        compile_asm!(
            main_128_byte_reg_dbg,
            "main_128_byte_reg",
            Version::Debug,
            &[],
            66,
            true
        );

        // TODO: Requires support for aggregated constants in parser
        // compile_asm!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, true);

        // XXX: Disable duffs device due to irreducable control flow
        // compile_asm!(duffs_device, "duffs_device", Version::Default, &[], 0, true);
        // compile_asm!(duffs_device_dbg, "duffs_device", Version::Debug, &[], 0, true);
        // compile_asm!(duffs_device_opt, "duffs_device", Version::Optimized, &[], 0, true);

        compile_asm!(
            intrinsic_memset,
            "intrinsic_memset",
            Version::Default,
            &["foo"],
            10,
            true
        );

        compile_asm!(
            intrinsic_memset_dbg,
            "intrinsic_memset",
            Version::Debug,
            &["foo"],
            10,
            true
        );

        compile_asm!(
            intrinsic_memset_opt,
            "intrinsic_memset",
            Version::Optimized,
            &["foo"],
            10,
            true
        );

        compile_asm!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, true);

        compile_asm!(
            atomic_fn_dbg,
            "atomic_fn",
            Version::Debug,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            atomic_fn_opt,
            "atomic_fn",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            atomic_fence,
            "atomic_fence",
            Version::Default,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            atomic_fence_dbg,
            "atomic_fence",
            Version::Debug,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            atomic_fence_opt,
            "atomic_fence",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_large_intermediate,
            "main_large_intermediate",
            Version::Default,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_large_intermediate_dbg,
            "main_large_intermediate",
            Version::Debug,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_large_intermediate_opt,
            "main_large_intermediate",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            jitty_struct_thread,
            "jitty_struct_thread",
            Version::Default,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            jitty_struct_thread_dbg,
            "jitty_struct_thread",
            Version::Debug,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            jitty_struct_thread_opt,
            "jitty_struct_thread",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_rev_for_loop,
            "main_rev_for_loop",
            Version::Default,
            &["1", "2", "3"],
            4,
            true
        );

        compile_asm!(
            main_rev_for_loop_dbg,
            "main_rev_for_loop",
            Version::Debug,
            &["1", "2", "3"],
            4,
            true
        );

        compile_asm!(
            main_rev_for_loop_opt,
            "main_rev_for_loop",
            Version::Optimized,
            &["1", "2", "3"],
            4,
            true
        );

        compile_asm!(
            main_nested_call,
            "main_nested_call",
            Version::Default,
            &[],
            5,
            true
        );

        compile_asm!(
            main_nested_call_dbg,
            "main_nested_call",
            Version::Debug,
            &[],
            5,
            true
        );

        compile_asm!(
            main_nested_call_opt,
            "main_nested_call",
            Version::Optimized,
            &[],
            5,
            true
        );

        compile_asm!(
            jitty_proc_fs_lookup,
            "jitty_proc_fs_lookup",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_proc_fs_lookup_dbg,
            "jitty_proc_fs_lookup",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_proc_fs_lookup_opt,
            "jitty_proc_fs_lookup",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_net_ipv6_generate_flow_label,
            "jitty_net_ipv6_generate_flow_label",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_net_ipv6_generate_flow_label_dbg,
            "jitty_net_ipv6_generate_flow_label",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_net_ipv6_generate_flow_label_opt,
            "jitty_net_ipv6_generate_flow_label",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_returnaddress,
            "intrinsic_returnaddress",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_returnaddress_dbg,
            "intrinsic_returnaddress",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_returnaddress_opt,
            "intrinsic_returnaddress",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_clz,
            "intrinsic_clz",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_clz_dbg,
            "intrinsic_clz",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_clz_opt,
            "intrinsic_clz",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_ffs,
            "intrinsic_ffs",
            Version::Default,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_ffs_dbg,
            "intrinsic_ffs",
            Version::Debug,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_ffs_opt,
            "intrinsic_ffs",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_asm!(
            tacle_adpcm_dec,
            "tacle_adpcm_dec",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_adpcm_enc,
            "tacle_adpcm_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_ammunition,
            "tacle_ammunition",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_anagram,
            "tacle_anagram",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_cjpeg_transupp,
            "tacle_cjpeg_transupp",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_g723_enc,
            "tacle_g723_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_gsm_enc,
            "tacle_gsm_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_gsm_dec,
            "tacle_gsm_dec",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_cjpeg_wrbmp,
            "tacle_cjpeg_wrbmp",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_dijkstra,
            "tacle_dijkstra",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_huff_dec,
            "tacle_huff_dec",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_huff_enc,
            "tacle_huff_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_petrinet,
            "tacle_petrinet",
            Version::Default,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_statemate,
            "tacle_statemate",
            Version::Default,
            &[],
            0,
            true
        );

        // TODO: todo!() in lowering pass of llvm-ir-compiler
        // compile_asm!(tacle_h264_dec, "tacle_h264_dec", Version::Default, &[], 0, true);
        // compile_asm!(tacle_ndes, "tacle_ndes", Version::Default, &[], 0, true);
        // compile_asm!(tacle_rijndael_dec, "tacle_rijndael_dec", Version::Default, &[], 0, true);
        // compile_asm!(tacle_rijndael_enc, "tacle_rijndael_enc", Version::Default, &[], 0, true);

        // TODO: Error in Linear Scan
        // compile_asm!(tacle_mpeg2, "tacle_mpeg2", Version::Default, &[], 0, true);

        // TODO: llvm-ir-parser fails
        // compile_asm!(tacle_audiobeam, "tacle_audiobeam", Version::Default, &[], 0, true);
        // compile_asm!(tacle_epic, "tacle_epic", Version::Default, &[], 0, true);
        // compile_asm!(tacle_fmref, "tacle_fmref", Version::Default, &[], 0, true);
        // compile_asm!(tacle_susan, "tacle_susan", Version::Default, &[], 0, true);
    }
}

mod obj {
    use super::*;

    fn __compile_obj(
        fn_name: &'static str,
        test_name: &'static str,
        version: Version,
        args: &[&'static str],
        exit_value: i32,
        spectrev1_mitigation: bool,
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

        let base = match spectrev1_mitigation {
            false => "./test_outputs/obj",
            true => "./test_outputs/obj/spectrev1_mitigation",
        };

        // Compile assembly file
        let input_bc_str = std::format!("./test_inputs/{}/test{}.bc", test_name, suffix);
        let input_bc_path = Path::new(input_bc_str.as_str());

        let output_obj_str = std::format!("{}/{}{}.o", base, test_name, suffix);
        let output_obj_path = Path::new(output_obj_str.as_str());

        let output_elf_str = std::format!("{}/{}.elf", base, fn_name);
        let output_elf_path = Path::new(output_elf_str.as_str());

        let output_txt_str = std::format!("{}/{}.txt", base, fn_name);
        let output_txt_path = Path::new(output_txt_str.as_str());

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

        // Open output file
        log::info!("{}: Open output file", fn_name);
        let _ = fs::create_dir_all(
            output_obj_path
                .parent()
                .expect("Unable to create output directory"),
        );
        let _ = fs::create_dir_all(
            output_elf_path
                .parent()
                .expect("Unable to create output directory"),
        );
        let _ = fs::create_dir_all(
            output_txt_path
                .parent()
                .expect("Unable to create output directory"),
        );
        let output = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(output_obj_path)
            .expect("Unable to open output file");

        // Create compiler
        log::info!("{}: Prepare Compiler instance", fn_name);
        let mut compiler_config = CompilerConfiguration::default();
        compiler_config.spectrev1_mitigation = spectrev1_mitigation;
        Compiler::obj(bitcode, output, &compiler_config)
            .expect("Unable to create compiler instance");

        let mut command = Command::new("gcc");
        command.arg(OsString::from(output_obj_str.as_str()));
        command.arg(OsString::from("-no-pie"));
        command.arg(OsString::from("-o"));
        command.arg(OsString::from(output_elf_str.as_str()));
        if let Err(error) = command.status() {
            panic!("Unable to execute command \"{:?}\": {}", command, error);
        };

        // Run ELF
        let output = Command::new(output_elf_str)
            .args(args)
            .stdout(Stdio::piped())
            .output()
            .expect("Unable to run command");
        let status = output.status;
        match status.code() {
            Some(code) => assert!(code == exit_value),
            None => {
                // Process was probability terminated by signal
                #[cfg(target_family = "unix")]
                let signal =
                    <std::process::ExitStatus as std::os::unix::process::ExitStatusExt>::signal(
                        &status,
                    )
                    .unwrap();

                #[cfg(target_family = "windows")]
                let signal =
                    <std::process::ExitStatus as std::os::windows::process::ExitStatusExt>::signal(
                        &status,
                    )
                    .unwrap();

                assert!(signal == exit_value);
            }
        };

        // Write output to file
        let output_txt_str = std::format!("{}/{}.txt", base, fn_name);
        let output_txt_path = Path::new(output_txt_str.as_str());
        let mut output_txt_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(output_txt_path)
            .unwrap();
        write!(
            output_txt_file,
            "{}",
            String::from_utf8(output.stdout).unwrap()
        )
        .unwrap();
        drop(output_txt_file);

        // Compare output
        let input_txt_str = std::format!("./test_inputs/{}/stdout.txt", test_name);
        let input_txt_path = Path::new(input_txt_str.as_str());
        compare_output(output_txt_path, input_txt_path);
    }

    macro_rules! compile_obj {
        ($fn_name:ident, $test_name:expr, $version:expr, $args:expr, $exit_value:expr, $spectrev1_mitigation:expr) => {
            #[test]
            fn $fn_name() {
                __compile_obj(
                    stringify!($fn_name),
                    $test_name,
                    $version,
                    $args,
                    $exit_value,
                    $spectrev1_mitigation,
                );
            }
        };
    }

    compile_obj!(
        main_return_42,
        "main_return_42",
        Version::Default,
        &[],
        42,
        false
    );

    compile_obj!(
        main_return_42_opt,
        "main_return_42",
        Version::Optimized,
        &[],
        42,
        false
    );

    compile_obj!(
        main_for_loop,
        "main_for_loop",
        Version::Default,
        &[],
        8,
        false
    );

    compile_obj!(
        main_for_loop_opt,
        "main_for_loop",
        Version::Optimized,
        &[],
        8,
        false
    );

    compile_obj!(
        main_if_else_0,
        "main_if_else",
        Version::Default,
        &[],
        1,
        false
    );

    compile_obj!(
        main_if_else_opt_0,
        "main_if_else",
        Version::Optimized,
        &[],
        1,
        false
    );

    compile_obj!(
        main_if_else_1,
        "main_if_else",
        Version::Default,
        &["foo"],
        2,
        false
    );

    compile_obj!(
        main_if_else_opt_1,
        "main_if_else",
        Version::Optimized,
        &["foo"],
        2,
        false
    );

    compile_obj!(
        main_if_else_2,
        "main_if_else",
        Version::Default,
        &["foo", "bar"],
        2,
        false
    );

    compile_obj!(
        main_if_else_opt_2,
        "main_if_else",
        Version::Optimized,
        &["foo", "bar"],
        2,
        false
    );

    compile_obj!(
        main_switch_0,
        "main_switch",
        Version::Default,
        &[],
        42,
        false
    );

    compile_obj!(
        main_switch_opt_0,
        "main_switch",
        Version::Optimized,
        &[],
        42,
        false
    );

    compile_obj!(
        main_switch_1,
        "main_switch",
        Version::Default,
        &["foo"],
        64,
        false
    );

    compile_obj!(
        main_switch_opt_1,
        "main_switch",
        Version::Optimized,
        &["foo"],
        64,
        false
    );

    compile_obj!(main_call, "main_call", Version::Default, &[], 3, false);

    compile_obj!(
        main_call_opt,
        "main_call",
        Version::Optimized,
        &[],
        3,
        false
    );

    compile_obj!(
        main_return_argc_0,
        "main_return_argc",
        Version::Default,
        &[],
        1,
        false
    );

    compile_obj!(
        main_return_argc_opt_0,
        "main_return_argc",
        Version::Optimized,
        &[],
        1,
        false
    );

    compile_obj!(
        main_return_argc_1,
        "main_return_argc",
        Version::Default,
        &["foo", "bar"],
        3,
        false
    );

    compile_obj!(
        main_return_argc_opt_1,
        "main_return_argc",
        Version::Optimized,
        &["foo", "bar"],
        3,
        false
    );

    compile_obj!(
        main_add,
        "main_add",
        Version::Default,
        &["foo", "bar"],
        6,
        false
    );

    compile_obj!(
        main_add_opt,
        "main_add",
        Version::Optimized,
        &["foo", "bar"],
        6,
        false
    );

    compile_obj!(
        main_sub,
        "main_sub",
        Version::Default,
        &["foo", "bar"],
        78,
        false
    );

    compile_obj!(
        main_sub_opt,
        "main_sub",
        Version::Optimized,
        &["foo", "bar"],
        78,
        false
    );

    compile_obj!(
        main_mul,
        "main_mul",
        Version::Default,
        &["foo", "bar"],
        189,
        false
    );

    compile_obj!(
        main_mul_opt,
        "main_mul",
        Version::Optimized,
        &["foo", "bar"],
        189,
        false
    );

    compile_obj!(main_or, "main_or", Version::Default, &["foo"], 11, false);

    compile_obj!(
        main_or_opt,
        "main_or",
        Version::Optimized,
        &["foo"],
        11,
        false
    );

    compile_obj!(main_xor, "main_xor", Version::Default, &["foo"], 11, false);

    compile_obj!(
        main_xor_opt,
        "main_xor",
        Version::Optimized,
        &["foo"],
        11,
        false
    );

    compile_obj!(
        main_array,
        "main_array",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_array_opt,
        "main_array",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_array_2d,
        "main_array_2d",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        main_array_2d_opt,
        "main_array_2d",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        main_struct,
        "main_struct",
        Version::Default,
        &["foo"],
        74,
        false
    );

    compile_obj!(
        main_struct_opt,
        "main_struct",
        Version::Optimized,
        &["foo"],
        74,
        false
    );

    compile_obj!(
        main_trunc,
        "main_trunc",
        Version::Default,
        &["foo"],
        0xc2,
        false
    );

    compile_obj!(
        main_trunc_opt,
        "main_trunc",
        Version::Optimized,
        &["foo"],
        0xc2,
        false
    );

    compile_obj!(
        main_phi,
        "main_phi",
        Version::Default,
        &["c", "c"],
        0,
        false
    );

    compile_obj!(
        main_phi_opt,
        "main_phi",
        Version::Optimized,
        &["c", "c"],
        0,
        false
    );

    compile_obj!(
        main_fibonacci,
        "main_fibonacci",
        Version::Default,
        &["foo"],
        55,
        false
    );

    compile_obj!(
        main_fibonacci_opt,
        "main_fibonacci",
        Version::Optimized,
        &["foo"],
        55,
        false
    );

    compile_obj!(
        main_global_var,
        "main_global_var",
        Version::Default,
        &["foo"],
        42,
        false
    );

    compile_obj!(
        main_global_var_opt,
        "main_global_var",
        Version::Optimized,
        &["foo"],
        42,
        false
    );

    compile_obj!(
        main_global_var_array,
        "main_global_var_array",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_global_var_array_opt,
        "main_global_var_array",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_global_var_struct,
        "main_global_var_struct",
        Version::Default,
        &["foo"],
        6,
        false
    );

    compile_obj!(
        main_global_var_struct_opt,
        "main_global_var_struct",
        Version::Optimized,
        &["foo"],
        6,
        false
    );

    compile_obj!(
        main_fn_ptr,
        "main_fn_ptr",
        Version::Default,
        &["foo"],
        42,
        false
    );

    compile_obj!(
        main_fn_ptr_opt,
        "main_fn_ptr",
        Version::Optimized,
        &["foo"],
        42,
        false
    );

    compile_obj!(
        intrinsic_memcpy,
        "intrinsic_memcpy",
        Version::Default,
        &["foo"],
        55,
        false
    );

    compile_obj!(
        intrinsic_memcpy_opt,
        "intrinsic_memcpy",
        Version::Optimized,
        &["foo"],
        55,
        false
    );

    compile_obj!(
        bubble_sort_generic,
        "bubble_sort_generic",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        bubble_sort_generic_opt,
        "bubble_sort_generic",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_strlen,
        "main_strlen",
        Version::Default,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_strlen_opt,
        "main_strlen",
        Version::Optimized,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_strlen_extended,
        "main_strlen_extended",
        Version::Default,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_obj!(
        main_strlen_extended_opt,
        "main_strlen_extended",
        Version::Optimized,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_obj!(
        main_strcmp_0,
        "main_strcmp",
        Version::Default,
        &[],
        254,
        false
    );

    compile_obj!(
        main_strcmp_0_opt,
        "main_strcmp",
        Version::Optimized,
        &[],
        254,
        false
    );

    compile_obj!(
        main_strcmp_1,
        "main_strcmp",
        Version::Default,
        &["123", "321"],
        255,
        false
    );

    compile_obj!(
        main_strcmp_1_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "321"],
        255,
        false
    );

    compile_obj!(
        main_strcmp_2,
        "main_strcmp",
        Version::Default,
        &["321", "123"],
        1,
        false
    );

    compile_obj!(
        main_strcmp_2_opt,
        "main_strcmp",
        Version::Optimized,
        &["321", "123"],
        1,
        false
    );

    compile_obj!(
        main_strcmp_3,
        "main_strcmp",
        Version::Default,
        &["123", "123"],
        0,
        false
    );

    compile_obj!(
        main_strcmp_3_opt,
        "main_strcmp",
        Version::Optimized,
        &["123", "123"],
        0,
        false
    );

    compile_obj!(atoi_0, "atoi", Version::Default, &["0"], 0, false);

    compile_obj!(atoi_0_opt, "atoi", Version::Optimized, &["0"], 0, false);

    compile_obj!(atoi_1, "atoi", Version::Default, &["42"], 42, false);

    compile_obj!(atoi_1_opt, "atoi", Version::Optimized, &["42"], 42, false);

    compile_obj!(atoi_2, "atoi", Version::Default, &["-2"], 254, false);

    compile_obj!(atoi_2_opt, "atoi", Version::Optimized, &["-2"], 254, false);

    compile_obj!(
        main_div,
        "main_div",
        Version::Default,
        &["1", "2", "3",],
        8,
        false
    );

    compile_obj!(
        main_div_opt,
        "main_div",
        Version::Optimized,
        &["1", "2", "3",],
        8,
        false
    );

    compile_obj!(
        jitty_spinlock,
        "jitty_spinlock",
        Version::Default,
        &[],
        156,
        false
    );

    compile_obj!(
        jitty_spinlock_opt,
        "jitty_spinlock",
        Version::Optimized,
        &[],
        156,
        false
    );

    compile_obj!(
        main_spilling,
        "main_spilling",
        Version::Default,
        &[],
        120,
        false
    );

    compile_obj!(
        parameter_on_stack,
        "parameter_on_stack",
        Version::Default,
        &[],
        36,
        false
    );

    compile_obj!(
        parameter_on_stack_opt,
        "parameter_on_stack",
        Version::Optimized,
        &[],
        36,
        false
    );

    compile_obj!(var_args, "var_args", Version::Default, &[], 36, false);

    // TODO: Error in Linear Scan
    // compile_obj!(var_args_opt, "var_args", Version::Optimized, &[], 36, false);

    compile_obj!(
        jitty_ticketlock,
        "jitty_ticketlock",
        Version::Default,
        &[],
        156,
        false
    );

    compile_obj!(
        jitty_ticketlock_opt,
        "jitty_ticketlock",
        Version::Optimized,
        &[],
        156,
        false
    );

    compile_obj!(
        var_args_stack_alignment,
        "var_args_stack_alignment",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        var_args_stack_alignment_opt,
        "var_args_stack_alignment",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(libc_printf, "libc_printf", Version::Default, &[], 31, false);

    compile_obj!(
        libc_printf_opt,
        "libc_printf",
        Version::Optimized,
        &[],
        31,
        false
    );

    compile_obj!(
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
        false
    );

    compile_obj!(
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
        false
    );

    compile_obj!(
        jitty_printf,
        "jitty_printf",
        Version::Default,
        &[],
        0,
        false
    );

    // TODO: Requires support for additional attributes in parser
    // compile_obj!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, false);

    compile_obj!(
        libc_fprintf,
        "libc_fprintf",
        Version::Default,
        &["foo", "bar"],
        0,
        false
    );

    compile_obj!(
        libc_fprintf_opt,
        "libc_fprintf",
        Version::Optimized,
        &["foo", "bar"],
        0,
        false
    );

    compile_obj!(
        main_reachable_no_return,
        "main_reachable_no_return",
        Version::Default,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_obj!(
        main_reachable_no_return_opt,
        "main_reachable_no_return",
        Version::Optimized,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_obj!(
        main_assert,
        "main_assert",
        Version::Default,
        &["42"],
        42,
        false
    );

    compile_obj!(
        main_assert_opt,
        "main_assert",
        Version::Optimized,
        &["42"],
        42,
        false
    );

    compile_obj!(
        main_int_ptr_casts,
        "main_int_ptr_casts",
        Version::Default,
        &["42"],
        2,
        false
    );

    compile_obj!(
        main_int_ptr_casts_opt,
        "main_int_ptr_casts",
        Version::Optimized,
        &["42"],
        2,
        false
    );

    compile_obj!(
        atomic_add_sub,
        "atomic_add_sub",
        Version::Default,
        &[],
        4,
        false
    );

    compile_obj!(
        atomic_add_sub_opt,
        "atomic_add_sub",
        Version::Optimized,
        &[],
        4,
        false
    );

    compile_obj!(atomic_or, "atomic_or", Version::Default, &[], 127, false);

    // TODO: Error in Linear Scan
    // compile_obj!(atomic_or_opt, "atomic_or", Version::Optimized, &[], 127, false);
    //
    compile_obj!(atomic_and, "atomic_and", Version::Default, &[], 128, false);

    // TODO: Errand in Linear Scan
    // compile_obj!(atomic_and_opt, "atomic_and", Version::Optimized, &[], 128, false);

    compile_obj!(
        main_array_odd,
        "main_array_odd",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        main_array_odd_opt,
        "main_array_odd",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        main_ptr_constants,
        "main_ptr_constants",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        main_ptr_constants_opt,
        "main_ptr_constants",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        main_callbacks_0,
        "main_callbacks",
        Version::Default,
        &[],
        4,
        false
    );

    compile_obj!(
        main_callbacks_opt_0,
        "main_callbacks",
        Version::Optimized,
        &[],
        4,
        false
    );

    compile_obj!(
        main_callbacks_1,
        "main_callbacks",
        Version::Default,
        &["foo"],
        9,
        false
    );

    compile_obj!(
        main_callbacks_opt_1,
        "main_callbacks",
        Version::Optimized,
        &["foo"],
        9,
        false
    );

    compile_obj!(
        main_128_byte_reg,
        "main_128_byte_reg",
        Version::Default,
        &[],
        66,
        false
    );

    // TODO: Requires support for aggregated constants in parser
    // compile_obj!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, false);

    // XXX: Disable duffs device due to irreducable control flow
    // compile_obj!(duffs_device, "duffs_device", Version::Default, &[], 0, false);
    // compile_obj!(duffs_device_opt, "duffs_device", Version::Optimized, &[], 0, false);

    compile_obj!(
        intrinsic_memset,
        "intrinsic_memset",
        Version::Default,
        &["foo"],
        10,
        false
    );

    compile_obj!(
        intrinsic_memset_opt,
        "intrinsic_memset",
        Version::Optimized,
        &["foo"],
        10,
        false
    );

    compile_obj!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, false);

    compile_obj!(
        atomic_f_opt,
        "atomic_fn",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        atomic_fence,
        "atomic_fence",
        Version::Default,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        atomic_fence_opt,
        "atomic_fence",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        main_large_intermediate,
        "main_large_intermediate",
        Version::Default,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        main_large_intermediate_opt,
        "main_large_intermediate",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        jitty_struct_thread,
        "jitty_struct_thread",
        Version::Default,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        jitty_struct_thread_opt,
        "jitty_struct_thread",
        Version::Optimized,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        main_rev_for_loop,
        "main_rev_for_loop",
        Version::Default,
        &["1", "2", "3"],
        4,
        false
    );

    compile_obj!(
        main_rev_for_loop_opt,
        "main_rev_for_loop",
        Version::Optimized,
        &["1", "2", "3"],
        4,
        false
    );

    compile_obj!(
        main_nested_call,
        "main_nested_call",
        Version::Default,
        &[],
        5,
        false
    );

    compile_obj!(
        main_nested_call_opt,
        "main_nested_call",
        Version::Optimized,
        &[],
        5,
        false
    );

    compile_obj!(
        jitty_proc_fs_lookup,
        "jitty_proc_fs_lookup",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        jitty_proc_fs_lookup_opt,
        "jitty_proc_fs_lookup",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        jitty_net_ipv6_generate_flow_label,
        "jitty_net_ipv6_generate_flow_label",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        jitty_net_ipv6_generate_flow_label_opt,
        "jitty_net_ipv6_generate_flow_label",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_returnaddress,
        "intrinsic_returnaddress",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_returnaddress_opt,
        "intrinsic_returnaddress",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_clz,
        "intrinsic_clz",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_clz_opt,
        "intrinsic_clz",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_ffs,
        "intrinsic_ffs",
        Version::Default,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_ffs_opt,
        "intrinsic_ffs",
        Version::Optimized,
        &[],
        0,
        false
    );

    compile_obj!(
        tacle_adpcm_dec,
        "tacle_adpcm_dec",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_adpcm_enc,
        "tacle_adpcm_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_ammunition,
        "tacle_ammunition",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_anagram,
        "tacle_anagram",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_cjpeg_transupp,
        "tacle_cjpeg_transupp",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_g723_enc,
        "tacle_g723_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_gsm_enc,
        "tacle_gsm_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_gsm_dec,
        "tacle_gsm_dec",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_cjpeg_wrbmp,
        "tacle_cjpeg_wrbmp",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_dijkstra,
        "tacle_dijkstra",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_huff_dec,
        "tacle_huff_dec",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_huff_enc,
        "tacle_huff_enc",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_petrinet,
        "tacle_petrinet",
        Version::Default,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_statemate,
        "tacle_statemate",
        Version::Default,
        &[],
        0,
        false
    );

    // TODO: todo!() in lowering pass of llvm-ir-compiler
    // compile_obj!(tacle_h264_dec, "tacle_h264_dec", Version::Default, &[], 0, false);
    // compile_obj!(tacle_ndes, "tacle_ndes", Version::Default, &[], 0, false);
    // compile_obj!(tacle_rijndael_dec, "tacle_rijndael_dec", Version::Default, &[], 0, false);
    // compile_obj!(tacle_rijndael_enc, "tacle_rijndael_enc", Version::Default, &[], 0, false);

    // TODO: Error in Linear Scan
    // compile_obj!(tacle_mpeg2, "tacle_mpeg2", Version::Default, &[], 0, false);

    // TODO: llvm-ir-parser fails
    // compile_obj!(tacle_audiobeam, "tacle_audiobeam", Version::Default, &[], 0, false);
    // compile_obj!(tacle_epic, "tacle_epic", Version::Default, &[], 0, false);
    // compile_obj!(tacle_fmref, "tacle_fmref", Version::Default, &[], 0, false);
    // compile_obj!(tacle_susan, "tacle_susan", Version::Default, &[], 0, false);

    mod spectrev1_mitigation {
        use super::*;

        compile_obj!(
            main_return_42,
            "main_return_42",
            Version::Default,
            &[],
            42,
            true
        );

        compile_obj!(
            main_return_42_opt,
            "main_return_42",
            Version::Optimized,
            &[],
            42,
            true
        );

        compile_obj!(
            main_for_loop,
            "main_for_loop",
            Version::Default,
            &[],
            8,
            true
        );

        compile_obj!(
            main_for_loop_opt,
            "main_for_loop",
            Version::Optimized,
            &[],
            8,
            true
        );

        compile_obj!(
            main_if_else_0,
            "main_if_else",
            Version::Default,
            &[],
            1,
            true
        );

        compile_obj!(
            main_if_else_opt_0,
            "main_if_else",
            Version::Optimized,
            &[],
            1,
            true
        );

        compile_obj!(
            main_if_else_1,
            "main_if_else",
            Version::Default,
            &["foo"],
            2,
            true
        );

        compile_obj!(
            main_if_else_opt_1,
            "main_if_else",
            Version::Optimized,
            &["foo"],
            2,
            true
        );

        compile_obj!(
            main_if_else_2,
            "main_if_else",
            Version::Default,
            &["foo", "bar"],
            2,
            true
        );

        compile_obj!(
            main_if_else_opt_2,
            "main_if_else",
            Version::Optimized,
            &["foo", "bar"],
            2,
            true
        );

        compile_obj!(
            main_switch_0,
            "main_switch",
            Version::Default,
            &[],
            42,
            true
        );

        compile_obj!(
            main_switch_opt_0,
            "main_switch",
            Version::Optimized,
            &[],
            42,
            true
        );

        compile_obj!(
            main_switch_1,
            "main_switch",
            Version::Default,
            &["foo"],
            64,
            true
        );

        compile_obj!(
            main_switch_opt_1,
            "main_switch",
            Version::Optimized,
            &["foo"],
            64,
            true
        );

        compile_obj!(main_call, "main_call", Version::Default, &[], 3, true);

        compile_obj!(main_call_opt, "main_call", Version::Optimized, &[], 3, true);

        compile_obj!(
            main_return_argc_0,
            "main_return_argc",
            Version::Default,
            &[],
            1,
            true
        );

        compile_obj!(
            main_return_argc_opt_0,
            "main_return_argc",
            Version::Optimized,
            &[],
            1,
            true
        );

        compile_obj!(
            main_return_argc_1,
            "main_return_argc",
            Version::Default,
            &["foo", "bar"],
            3,
            true
        );

        compile_obj!(
            main_return_argc_opt_1,
            "main_return_argc",
            Version::Optimized,
            &["foo", "bar"],
            3,
            true
        );

        compile_obj!(
            main_add,
            "main_add",
            Version::Default,
            &["foo", "bar"],
            6,
            true
        );

        compile_obj!(
            main_add_opt,
            "main_add",
            Version::Optimized,
            &["foo", "bar"],
            6,
            true
        );

        compile_obj!(
            main_sub,
            "main_sub",
            Version::Default,
            &["foo", "bar"],
            78,
            true
        );

        compile_obj!(
            main_sub_opt,
            "main_sub",
            Version::Optimized,
            &["foo", "bar"],
            78,
            true
        );

        compile_obj!(
            main_mul,
            "main_mul",
            Version::Default,
            &["foo", "bar"],
            189,
            true
        );

        compile_obj!(
            main_mul_opt,
            "main_mul",
            Version::Optimized,
            &["foo", "bar"],
            189,
            true
        );

        compile_obj!(main_or, "main_or", Version::Default, &["foo"], 11, true);

        compile_obj!(
            main_or_opt,
            "main_or",
            Version::Optimized,
            &["foo"],
            11,
            true
        );

        compile_obj!(main_xor, "main_xor", Version::Default, &["foo"], 11, true);

        compile_obj!(
            main_xor_opt,
            "main_xor",
            Version::Optimized,
            &["foo"],
            11,
            true
        );

        compile_obj!(
            main_array,
            "main_array",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_array_opt,
            "main_array",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_array_2d,
            "main_array_2d",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            main_array_2d_opt,
            "main_array_2d",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            main_struct,
            "main_struct",
            Version::Default,
            &["foo"],
            74,
            true
        );

        compile_obj!(
            main_struct_opt,
            "main_struct",
            Version::Optimized,
            &["foo"],
            74,
            true
        );

        compile_obj!(
            main_trunc,
            "main_trunc",
            Version::Default,
            &["foo"],
            0xc2,
            true
        );

        compile_obj!(
            main_trunc_opt,
            "main_trunc",
            Version::Optimized,
            &["foo"],
            0xc2,
            true
        );

        compile_obj!(main_phi, "main_phi", Version::Default, &["c", "c"], 0, true);

        compile_obj!(
            main_phi_opt,
            "main_phi",
            Version::Optimized,
            &["c", "c"],
            0,
            true
        );

        compile_obj!(
            main_fibonacci,
            "main_fibonacci",
            Version::Default,
            &["foo"],
            55,
            true
        );

        compile_obj!(
            main_fibonacci_opt,
            "main_fibonacci",
            Version::Optimized,
            &["foo"],
            55,
            true
        );

        compile_obj!(
            main_global_var,
            "main_global_var",
            Version::Default,
            &["foo"],
            42,
            true
        );

        compile_obj!(
            main_global_var_opt,
            "main_global_var",
            Version::Optimized,
            &["foo"],
            42,
            true
        );

        compile_obj!(
            main_global_var_array,
            "main_global_var_array",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_global_var_array_opt,
            "main_global_var_array",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_global_var_struct,
            "main_global_var_struct",
            Version::Default,
            &["foo"],
            6,
            true
        );

        compile_obj!(
            main_global_var_struct_opt,
            "main_global_var_struct",
            Version::Optimized,
            &["foo"],
            6,
            true
        );

        compile_obj!(
            main_fn_ptr,
            "main_fn_ptr",
            Version::Default,
            &["foo"],
            42,
            true
        );

        compile_obj!(
            main_fn_ptr_opt,
            "main_fn_ptr",
            Version::Optimized,
            &["foo"],
            42,
            true
        );

        compile_obj!(
            intrinsic_memcpy,
            "intrinsic_memcpy",
            Version::Default,
            &["foo"],
            55,
            true
        );

        compile_obj!(
            intrinsic_memcpy_opt,
            "intrinsic_memcpy",
            Version::Optimized,
            &["foo"],
            55,
            true
        );

        compile_obj!(
            bubble_sort_generic,
            "bubble_sort_generic",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            bubble_sort_generic_opt,
            "bubble_sort_generic",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_strlen,
            "main_strlen",
            Version::Default,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_strlen_opt,
            "main_strlen",
            Version::Optimized,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_strlen_extended,
            "main_strlen_extended",
            Version::Default,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_obj!(
            main_strlen_extended_opt,
            "main_strlen_extended",
            Version::Optimized,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_obj!(
            main_strcmp_0,
            "main_strcmp",
            Version::Default,
            &[],
            254,
            true
        );

        compile_obj!(
            main_strcmp_0_opt,
            "main_strcmp",
            Version::Optimized,
            &[],
            254,
            true
        );

        compile_obj!(
            main_strcmp_1,
            "main_strcmp",
            Version::Default,
            &["123", "321"],
            255,
            true
        );

        compile_obj!(
            main_strcmp_1_opt,
            "main_strcmp",
            Version::Optimized,
            &["123", "321"],
            255,
            true
        );

        compile_obj!(
            main_strcmp_2,
            "main_strcmp",
            Version::Default,
            &["321", "123"],
            1,
            true
        );

        compile_obj!(
            main_strcmp_2_opt,
            "main_strcmp",
            Version::Optimized,
            &["321", "123"],
            1,
            true
        );

        compile_obj!(
            main_strcmp_3,
            "main_strcmp",
            Version::Default,
            &["123", "123"],
            0,
            true
        );

        compile_obj!(
            main_strcmp_3_opt,
            "main_strcmp",
            Version::Optimized,
            &["123", "123"],
            0,
            true
        );

        compile_obj!(atoi_0, "atoi", Version::Default, &["0"], 0, true);

        compile_obj!(atoi_0_opt, "atoi", Version::Optimized, &["0"], 0, true);

        compile_obj!(atoi_1, "atoi", Version::Default, &["42"], 42, true);

        compile_obj!(atoi_1_opt, "atoi", Version::Optimized, &["42"], 42, true);

        compile_obj!(atoi_2, "atoi", Version::Default, &["-2"], 254, true);

        compile_obj!(atoi_2_opt, "atoi", Version::Optimized, &["-2"], 254, true);

        compile_obj!(
            main_div,
            "main_div",
            Version::Default,
            &["1", "2", "3",],
            8,
            true
        );

        compile_obj!(
            main_div_opt,
            "main_div",
            Version::Optimized,
            &["1", "2", "3",],
            8,
            true
        );

        compile_obj!(
            jitty_spinlock,
            "jitty_spinlock",
            Version::Default,
            &[],
            156,
            true
        );

        compile_obj!(
            jitty_spinlock_opt,
            "jitty_spinlock",
            Version::Optimized,
            &[],
            156,
            true
        );

        compile_obj!(
            main_spilling,
            "main_spilling",
            Version::Default,
            &[],
            120,
            true
        );

        compile_obj!(
            parameter_on_stack,
            "parameter_on_stack",
            Version::Default,
            &[],
            36,
            true
        );

        compile_obj!(
            parameter_on_stack_opt,
            "parameter_on_stack",
            Version::Optimized,
            &[],
            36,
            true
        );

        compile_obj!(var_args, "var_args", Version::Default, &[], 36, true);

        // TODO: Error in Linear Scan
        // compile_obj!(var_args_opt, "var_args", Version::Optimized, &[], 36, true);

        compile_obj!(
            jitty_ticketlock,
            "jitty_ticketlock",
            Version::Default,
            &[],
            156,
            true
        );

        compile_obj!(
            jitty_ticketlock_opt,
            "jitty_ticketlock",
            Version::Optimized,
            &[],
            156,
            true
        );

        compile_obj!(
            var_args_stack_alignment,
            "var_args_stack_alignment",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            var_args_stack_alignment_opt,
            "var_args_stack_alignment",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(libc_printf, "libc_printf", Version::Default, &[], 31, true);

        compile_obj!(
            libc_printf_opt,
            "libc_printf",
            Version::Optimized,
            &[],
            31,
            true
        );

        compile_obj!(
            list,
            "list",
            Version::Default,
            &[
                "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
                "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3",
                "f", "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2",
                "a3", "a4", "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2",
                "g3", "a2", "g2", "g3", "a3", "g3", "c"
            ],
            0,
            true
        );

        compile_obj!(
            list_opt,
            "list",
            Version::Optimized,
            &[
                "f", "c", "a1", "f", "c", "b", "c", "a1", "b", "c", "e", "c", "a1", "e", "c", "s",
                "a1", "s", "a2", "s", "a3", "s", "a4", "c", "a1", "f", "b", "a2", "f", "b", "a3",
                "f", "b", "c", "p3", "f", "b", "p2", "f", "b", "p1", "f", "b", "c", "a1", "a2",
                "a3", "a4", "g0", "g1", "g2", "g3", "c", "g0", "g1", "g2", "g3", "a1", "g1", "g2",
                "g3", "a2", "g2", "g3", "a3", "g3", "c"
            ],
            0,
            true
        );

        compile_obj!(jitty_printf, "jitty_printf", Version::Default, &[], 0, true);

        // TODO: Requires support for additional attributes in parser
        // compile_obj!(jitty_printf_opt, "jitty_printf", Version::Optimized, &[], 0, true);

        compile_obj!(
            libc_fprintf,
            "libc_fprintf",
            Version::Default,
            &["foo", "bar"],
            0,
            true
        );

        compile_obj!(
            libc_fprintf_opt,
            "libc_fprintf",
            Version::Optimized,
            &["foo", "bar"],
            0,
            true
        );

        compile_obj!(
            main_reachable_no_return,
            "main_reachable_no_return",
            Version::Default,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_obj!(
            main_reachable_no_return_opt,
            "main_reachable_no_return",
            Version::Optimized,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_obj!(
            main_assert,
            "main_assert",
            Version::Default,
            &["42"],
            42,
            true
        );

        compile_obj!(
            main_assert_opt,
            "main_assert",
            Version::Optimized,
            &["42"],
            42,
            true
        );

        compile_obj!(
            main_int_ptr_casts,
            "main_int_ptr_casts",
            Version::Default,
            &["42"],
            2,
            true
        );

        compile_obj!(
            main_int_ptr_casts_opt,
            "main_int_ptr_casts",
            Version::Optimized,
            &["42"],
            2,
            true
        );

        compile_obj!(
            atomic_add_sub,
            "atomic_add_sub",
            Version::Default,
            &[],
            4,
            true
        );

        compile_obj!(
            atomic_add_sub_opt,
            "atomic_add_sub",
            Version::Optimized,
            &[],
            4,
            true
        );

        compile_obj!(atomic_or, "atomic_or", Version::Default, &[], 127, true);

        // TODO: Error in Linear Scan
        // compile_obj!(atomic_or_opt, "atomic_or", Version::Optimized, &[], 127, true);
        //
        compile_obj!(atomic_and, "atomic_and", Version::Default, &[], 128, true);

        // TODO: Errand in Linear Scan
        // compile_obj!(atomic_and_opt, "atomic_and", Version::Optimized, &[], 128, true);

        compile_obj!(
            main_array_odd,
            "main_array_odd",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            main_array_odd_opt,
            "main_array_odd",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            main_ptr_constants,
            "main_ptr_constants",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            main_ptr_constants_opt,
            "main_ptr_constants",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            main_callbacks_0,
            "main_callbacks",
            Version::Default,
            &[],
            4,
            true
        );

        compile_obj!(
            main_callbacks_opt_0,
            "main_callbacks",
            Version::Optimized,
            &[],
            4,
            true
        );

        compile_obj!(
            main_callbacks_1,
            "main_callbacks",
            Version::Default,
            &["foo"],
            9,
            true
        );

        compile_obj!(
            main_callbacks_opt_1,
            "main_callbacks",
            Version::Optimized,
            &["foo"],
            9,
            true
        );

        compile_obj!(
            main_128_byte_reg,
            "main_128_byte_reg",
            Version::Default,
            &[],
            66,
            true
        );

        // TODO: Requires support for aggregated constants in parser
        // compile_obj!(main_128_byte_reg_opt, "main_128_byte_reg", Version::Optimized, &[], 66, true);

        // XXX: Disable duffs device due to irreducable control flow
        // compile_obj!(duffs_device, "duffs_device", Version::Default, &[], 0, true);
        // compile_obj!(duffs_device_opt, "duffs_device", Version::Optimized, &[], 0, true);

        compile_obj!(
            intrinsic_memset,
            "intrinsic_memset",
            Version::Default,
            &["foo"],
            10,
            true
        );

        compile_obj!(
            intrinsic_memset_opt,
            "intrinsic_memset",
            Version::Optimized,
            &["foo"],
            10,
            true
        );

        compile_obj!(atomic_fn, "atomic_fn", Version::Default, &["foo"], 0, true);

        compile_obj!(
            atomic_f_opt,
            "atomic_fn",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            atomic_fence,
            "atomic_fence",
            Version::Default,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            atomic_fence_opt,
            "atomic_fence",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            main_large_intermediate,
            "main_large_intermediate",
            Version::Default,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            main_large_intermediate_opt,
            "main_large_intermediate",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            jitty_struct_thread,
            "jitty_struct_thread",
            Version::Default,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            jitty_struct_thread_opt,
            "jitty_struct_thread",
            Version::Optimized,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            main_rev_for_loop,
            "main_rev_for_loop",
            Version::Default,
            &["1", "2", "3"],
            4,
            true
        );

        compile_obj!(
            main_rev_for_loop_opt,
            "main_rev_for_loop",
            Version::Optimized,
            &["1", "2", "3"],
            4,
            true
        );

        compile_obj!(
            main_nested_call,
            "main_nested_call",
            Version::Default,
            &[],
            5,
            true
        );

        compile_obj!(
            main_nested_call_opt,
            "main_nested_call",
            Version::Optimized,
            &[],
            5,
            true
        );

        compile_obj!(
            jitty_proc_fs_lookup,
            "jitty_proc_fs_lookup",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            jitty_proc_fs_lookup_opt,
            "jitty_proc_fs_lookup",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            jitty_net_ipv6_generate_flow_label,
            "jitty_net_ipv6_generate_flow_label",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            jitty_net_ipv6_generate_flow_label_opt,
            "jitty_net_ipv6_generate_flow_label",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_returnaddress,
            "intrinsic_returnaddress",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_returnaddress_opt,
            "intrinsic_returnaddress",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_clz,
            "intrinsic_clz",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_clz_opt,
            "intrinsic_clz",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_ffs,
            "intrinsic_ffs",
            Version::Default,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_ffs_opt,
            "intrinsic_ffs",
            Version::Optimized,
            &[],
            0,
            true
        );

        compile_obj!(
            tacle_adpcm_dec,
            "tacle_adpcm_dec",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_adpcm_enc,
            "tacle_adpcm_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_ammunition,
            "tacle_ammunition",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_anagram,
            "tacle_anagram",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_cjpeg_transupp,
            "tacle_cjpeg_transupp",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_g723_enc,
            "tacle_g723_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_gsm_enc,
            "tacle_gsm_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_gsm_dec,
            "tacle_gsm_dec",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_cjpeg_wrbmp,
            "tacle_cjpeg_wrbmp",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_dijkstra,
            "tacle_dijkstra",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_huff_dec,
            "tacle_huff_dec",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_huff_enc,
            "tacle_huff_enc",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_petrinet,
            "tacle_petrinet",
            Version::Default,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_statemate,
            "tacle_statemate",
            Version::Default,
            &[],
            0,
            true
        );

        // TODO: todo!() in lowering pass of llvm-ir-compiler
        // compile_obj!(tacle_h264_dec, "tacle_h264_dec", Version::Default, &[], 0, true);
        // compile_obj!(tacle_ndes, "tacle_ndes", Version::Default, &[], 0, true);
        // compile_obj!(tacle_rijndael_dec, "tacle_rijndael_dec", Version::Default, &[], 0, true);
        // compile_obj!(tacle_rijndael_enc, "tacle_rijndael_enc", Version::Default, &[], 0, true);

        // TODO: Error in Linear Scan
        // compile_obj!(tacle_mpeg2, "tacle_mpeg2", Version::Default, &[], 0, true);

        // TODO: llvm-ir-parser fails
        // compile_obj!(tacle_audiobeam, "tacle_audiobeam", Version::Default, &[], 0, true);
        // compile_obj!(tacle_epic, "tacle_epic", Version::Default, &[], 0, true);
        // compile_obj!(tacle_fmref, "tacle_fmref", Version::Default, &[], 0, true);
        // compile_obj!(tacle_susan, "tacle_susan", Version::Default, &[], 0, true);
    }
}
