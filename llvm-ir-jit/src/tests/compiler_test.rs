#![cfg(test)]

extern crate std;

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering;
use core::time::Duration;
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
use std::sync::Condvar;
use std::sync::Mutex;
use std::thread;

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerConfiguration;
use crate::tests::common;

use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

static QUERY_EXECUTOR: QueryExecutor = QueryExecutor::new();

struct Query {
    function: Option<Box<dyn FnOnce() -> bool + Send + Sync>>,
    output: OsString,
    pending: AtomicBool,
    condition: Condvar,
}

impl Query {
    fn new<F: FnOnce() -> bool + Send + Sync + 'static>(function: F, output: OsString) -> Self {
        Self {
            function: Some(Box::new(function)),
            output,
            pending: AtomicBool::new(false),
            condition: Condvar::new(),
        }
    }
}

impl Eq for Query {}

impl PartialEq for Query {
    fn eq(&self, other: &Self) -> bool {
        self.output.eq(&other.output)
    }
}

impl Ord for Query {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.output.cmp(&other.output)
    }
}

impl PartialOrd for Query {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.output.partial_cmp(&other.output)
    }
}

struct QueryExecutor {
    state: Mutex<Vec<Arc<Query>>>,
}

impl QueryExecutor {
    const fn new() -> Self {
        Self {
            state: Mutex::new(Vec::new()),
        }
    }

    fn compile(&self, query: Query) -> Option<OsString> {
        let mut query = query;
        let output = query.output.clone();

        // Lock state: Enter critical section
        let mut state = self.state.lock().unwrap();

        // Check if an other threads already executues command
        while let Some(previous) = state.iter().find(|drag| ***drag == query).cloned() {
            if previous.pending.load(Ordering::Relaxed) {
                // Wait for other thread
                log::info!("Thread with {:?}: Waiting", thread::current().id());
                let (new_state, timeout) = previous
                    .condition
                    .wait_timeout(state, Duration::new(60 /* seconds */, 0))
                    .unwrap();
                log::debug!("Thread with {:?}: Waking up", thread::current().id());
                if timeout.timed_out() {
                    log::error!("Pending command timed out!");
                    return None;
                }
                state = new_state;
            } else {
                log::info!(
                    "Thread with {:?}: Returning cached result",
                    thread::current().id()
                );
                return Some(output);
            }
        }

        // Otherwise: Mark request as pending
        query.pending.store(true, Ordering::Relaxed);

        // Get underlying function
        let function = query.function.take().unwrap();

        state.push(Arc::new(query));

        // (Manually) Unlock state: Leave critical section
        core::mem::drop(state);

        // Run command
        log::info!(
            "Thread with {:?}: Executing command",
            thread::current().id()
        );
        if !function() {
            log::error!("Execution of command failed!",);
            return None;
        }
        log::info!(
            "Thread with {:?}: Finishing execution",
            thread::current().id()
        );

        // Lock state: Enter critical section
        let state = self.state.lock().unwrap();

        // Notify all waiting threads
        let query = state
            .iter()
            .find(|drag| drag.output == output)
            .unwrap()
            .clone();

        // Update state
        query.pending.store(false, Ordering::Relaxed);

        query.condition.notify_all();

        // Manually unlock state
        core::mem::drop(state);

        log::info!("Thread with {:?}: Producing result", thread::current().id());
        return Some(output);
    }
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
        version: Option<&'static str>,
        args: &[&'static str],
        exit_value: i32,
        spectrev1_mitigation: bool,
    ) {
        // Prepare (optional) logging
        common::init();

        // Get suffix based on version (dbg/opt/...)
        let suffix = match version {
            Some(suffix) => std::format!("-{}", suffix),
            None => String::new(),
        };
        let ignore_metadata = version != Some("dbg");

        // Compile assembly file
        let output = OsString::from(std::format!(
            "./test_outputs/asm/{}{}.elf",
            test_name,
            suffix
        ));
        let function = move || {
            let input_bc_str = std::format!("./test_inputs/{}/test{}.bc", test_name, suffix);
            let input_bc_path = Path::new(input_bc_str.as_str());

            let output_asm_str = std::format!("./test_outputs/asm/{}{}.S", test_name, suffix);
            let output_asm_path = Path::new(output_asm_str.as_str());

            let output_elf_str = std::format!("./test_outputs/asm/{}{}.elf", test_name, suffix);
            let output_elf_path = Path::new(output_elf_str.as_str());

            let output_txt_str = std::format!("./test_outputs/asm/{}.txt", fn_name);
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
            Compiler::asm(bitcode, output, &CompilerConfiguration::default())
                .expect("Unable to create compiler instance");

            let mut command = Command::new("gcc");
            command.arg(OsString::from(output_asm_str));
            command.arg(OsString::from("-no-pie"));
            command.arg(OsString::from("-o"));
            command.arg(OsString::from(output_elf_str));
            match command.status() {
                Ok(result) if result.success() => true,
                _ => false,
            }
        };
        let compile_query = Query::new(function, output);
        let elf = match QUERY_EXECUTOR.compile(compile_query) {
            Some(elf) => elf,
            None => panic!("Compiler invocation failed!"),
        };

        // Run ELF
        let output = Command::new(elf)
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
        let output_txt_str = std::format!("./test_outputs/asm/{}.txt", fn_name);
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

    compile_asm!(main_return_42, "main_return_42", None, &[], 42, false);

    compile_asm!(
        main_return_42_dbg,
        "main_return_42",
        Some("dbg"),
        &[],
        42,
        false
    );

    compile_asm!(
        main_return_42_opt,
        "main_return_42",
        Some("opt"),
        &[],
        42,
        false
    );

    compile_asm!(main_for_loop, "main_for_loop", None, &[], 8, false);

    compile_asm!(
        main_for_loop_dbg,
        "main_for_loop",
        Some("dbg"),
        &[],
        8,
        false
    );

    compile_asm!(
        main_for_loop_opt,
        "main_for_loop",
        Some("opt"),
        &[],
        8,
        false
    );

    compile_asm!(main_if_else_0, "main_if_else", None, &[], 1, false);

    compile_asm!(
        main_if_else_dbg_0,
        "main_if_else",
        Some("dbg"),
        &[],
        1,
        false
    );

    compile_asm!(
        main_if_else_opt_0,
        "main_if_else",
        Some("opt"),
        &[],
        1,
        false
    );

    compile_asm!(main_if_else_1, "main_if_else", None, &["foo"], 2, false);

    compile_asm!(
        main_if_else_dbg_1,
        "main_if_else",
        Some("dbg"),
        &["foo"],
        2,
        false
    );

    compile_asm!(
        main_if_else_opt_1,
        "main_if_else",
        Some("opt"),
        &["foo"],
        2,
        false
    );

    compile_asm!(
        main_if_else_2,
        "main_if_else",
        None,
        &["foo", "bar"],
        2,
        false
    );

    compile_asm!(
        main_if_else_dbg_2,
        "main_if_else",
        Some("dbg"),
        &["foo", "bar"],
        2,
        false
    );

    compile_asm!(
        main_if_else_opt_2,
        "main_if_else",
        Some("opt"),
        &["foo", "bar"],
        2,
        false
    );

    compile_asm!(main_switch_0, "main_switch", None, &[], 42, false);

    compile_asm!(
        main_switch_dbg_0,
        "main_switch",
        Some("dbg"),
        &[],
        42,
        false
    );

    compile_asm!(
        main_switch_opt_0,
        "main_switch",
        Some("opt"),
        &[],
        42,
        false
    );

    compile_asm!(main_switch_1, "main_switch", None, &["foo"], 64, false);

    compile_asm!(
        main_switch_dbg_1,
        "main_switch",
        Some("dbg"),
        &["foo"],
        64,
        false
    );

    compile_asm!(
        main_switch_opt_1,
        "main_switch",
        Some("opt"),
        &["foo"],
        64,
        false
    );

    compile_asm!(main_call, "main_call", None, &[], 3, false);

    compile_asm!(main_call_dbg, "main_call", Some("dbg"), &[], 3, false);

    compile_asm!(main_call_opt, "main_call", Some("opt"), &[], 3, false);

    compile_asm!(main_return_argc_0, "main_return_argc", None, &[], 1, false);

    compile_asm!(
        main_return_argc_dbg_0,
        "main_return_argc",
        Some("dbg"),
        &[],
        1,
        false
    );

    compile_asm!(
        main_return_argc_opt_0,
        "main_return_argc",
        Some("opt"),
        &[],
        1,
        false
    );

    compile_asm!(
        main_return_argc_1,
        "main_return_argc",
        None,
        &["foo", "bar"],
        3,
        false
    );

    compile_asm!(
        main_return_argc_dbg_1,
        "main_return_argc",
        Some("dbg"),
        &["foo", "bar"],
        3,
        false
    );

    compile_asm!(
        main_return_argc_opt_1,
        "main_return_argc",
        Some("opt"),
        &["foo", "bar"],
        3,
        false
    );

    compile_asm!(main_add, "main_add", None, &["foo", "bar"], 6, false);

    compile_asm!(
        main_add_dbg,
        "main_add",
        Some("dbg"),
        &["foo", "bar"],
        6,
        false
    );

    compile_asm!(
        main_add_opt,
        "main_add",
        Some("opt"),
        &["foo", "bar"],
        6,
        false
    );

    compile_asm!(main_sub, "main_sub", None, &["foo", "bar"], 78, false);

    compile_asm!(
        main_sub_dbg,
        "main_sub",
        Some("dbg"),
        &["foo", "bar"],
        78,
        false
    );

    compile_asm!(
        main_sub_opt,
        "main_sub",
        Some("opt"),
        &["foo", "bar"],
        78,
        false
    );

    compile_asm!(main_mul, "main_mul", None, &["foo", "bar"], 189, false);

    compile_asm!(
        main_mul_dbg,
        "main_mul",
        Some("dbg"),
        &["foo", "bar"],
        189,
        false
    );

    compile_asm!(
        main_mul_opt,
        "main_mul",
        Some("opt"),
        &["foo", "bar"],
        189,
        false
    );

    compile_asm!(main_or, "main_or", None, &["foo"], 11, false);

    compile_asm!(main_or_dbg, "main_or", Some("dbg"), &["foo"], 11, false);

    compile_asm!(main_or_opt, "main_or", Some("opt"), &["foo"], 11, false);

    compile_asm!(main_xor, "main_xor", None, &["foo"], 11, false);

    compile_asm!(main_xor_dbg, "main_xor", Some("dbg"), &["foo"], 11, false);

    compile_asm!(main_xor_opt, "main_xor", Some("opt"), &["foo"], 11, false);

    compile_asm!(main_array, "main_array", None, &["foo"], 3, false);

    compile_asm!(
        main_array_dbg,
        "main_array",
        Some("dbg"),
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_array_opt,
        "main_array",
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_asm!(main_array_2d, "main_array_2d", None, &[], 0, false);

    compile_asm!(
        main_array_2d_dbg,
        "main_array_2d",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        main_array_2d_opt,
        "main_array_2d",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(main_struct, "main_struct", None, &["foo"], 74, false);

    compile_asm!(
        main_struct_dbg,
        "main_struct",
        Some("dbg"),
        &["foo"],
        74,
        false
    );

    compile_asm!(
        main_struct_opt,
        "main_struct",
        Some("opt"),
        &["foo"],
        74,
        false
    );

    compile_asm!(main_trunc, "main_trunc", None, &["foo"], 0xc2, false);

    compile_asm!(
        main_trunc_dbg,
        "main_trunc",
        Some("dbg"),
        &["foo"],
        0xc2,
        false
    );

    compile_asm!(
        main_trunc_opt,
        "main_trunc",
        Some("opt"),
        &["foo"],
        0xc2,
        false
    );

    compile_asm!(main_phi, "main_phi", None, &["c", "c"], 0, false);

    compile_asm!(main_phi_dbg, "main_phi", Some("dbg"), &["c", "c"], 0, false);

    compile_asm!(main_phi_opt, "main_phi", Some("opt"), &["c", "c"], 0, false);

    compile_asm!(main_fibonacci, "main_fibonacci", None, &["foo"], 55, false);

    compile_asm!(
        main_fibonacci_dbg,
        "main_fibonacci",
        Some("dbg"),
        &["foo"],
        55,
        false
    );

    compile_asm!(
        main_fibonacci_opt,
        "main_fibonacci",
        Some("opt"),
        &["foo"],
        55,
        false
    );

    compile_asm!(
        main_global_var,
        "main_global_var",
        None,
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_global_var_dbg,
        "main_global_var",
        Some("dbg"),
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_global_var_opt,
        "main_global_var",
        Some("opt"),
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_global_var_array,
        "main_global_var_array",
        None,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_global_var_array_dbg,
        "main_global_var_array",
        Some("dbg"),
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_global_var_array_opt,
        "main_global_var_array",
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_global_var_struct,
        "main_global_var_struct",
        None,
        &["foo"],
        6,
        false
    );

    compile_asm!(
        main_global_var_struct_dbg,
        "main_global_var_struct",
        Some("dbg"),
        &["foo"],
        6,
        false
    );

    compile_asm!(
        main_global_var_struct_opt,
        "main_global_var_struct",
        Some("opt"),
        &["foo"],
        6,
        false
    );

    compile_asm!(main_fn_ptr, "main_fn_ptr", None, &["foo"], 42, false);

    compile_asm!(
        main_fn_ptr_dbg,
        "main_fn_ptr",
        Some("dbg"),
        &["foo"],
        42,
        false
    );

    compile_asm!(
        main_fn_ptr_opt,
        "main_fn_ptr",
        Some("opt"),
        &["foo"],
        42,
        false
    );

    compile_asm!(
        intrinsic_memcpy,
        "intrinsic_memcpy",
        None,
        &["foo"],
        55,
        false
    );

    compile_asm!(
        intrinsic_memcpy_dbg,
        "intrinsic_memcpy",
        Some("dbg"),
        &["foo"],
        55,
        false
    );

    compile_asm!(
        intrinsic_memcpy_opt,
        "intrinsic_memcpy",
        Some("opt"),
        &["foo"],
        55,
        false
    );

    compile_asm!(
        bubble_sort_generic,
        "bubble_sort_generic",
        None,
        &["foo"],
        3,
        false
    );

    compile_asm!(
        bubble_sort_generic_dbg,
        "bubble_sort_generic",
        Some("dbg"),
        &["foo"],
        3,
        false
    );

    compile_asm!(
        bubble_sort_generic_opt,
        "bubble_sort_generic",
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_asm!(main_strlen, "main_strlen", None, &["foo"], 3, false);

    compile_asm!(
        main_strlen_dbg,
        "main_strlen",
        Some("dbg"),
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_strlen_opt,
        "main_strlen",
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_asm!(
        main_strlen_extended,
        "main_strlen_extended",
        None,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_asm!(
        main_strlen_extended_dbg,
        "main_strlen_extended",
        Some("dbg"),
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_asm!(
        main_strlen_extended_opt,
        "main_strlen_extended",
        Some("opt"),
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_asm!(main_strcmp_0, "main_strcmp", None, &[], 254, false);

    compile_asm!(
        main_strcmp_0_dbg,
        "main_strcmp",
        Some("dbg"),
        &[],
        254,
        false
    );

    compile_asm!(
        main_strcmp_0_opt,
        "main_strcmp",
        Some("opt"),
        &[],
        254,
        false
    );

    compile_asm!(
        main_strcmp_1,
        "main_strcmp",
        None,
        &["123", "321"],
        255,
        false
    );

    compile_asm!(
        main_strcmp_1_dbg,
        "main_strcmp",
        Some("dbg"),
        &["123", "321"],
        255,
        false
    );

    compile_asm!(
        main_strcmp_1_opt,
        "main_strcmp",
        Some("opt"),
        &["123", "321"],
        255,
        false
    );

    compile_asm!(
        main_strcmp_2,
        "main_strcmp",
        None,
        &["321", "123"],
        1,
        false
    );

    compile_asm!(
        main_strcmp_2_dbg,
        "main_strcmp",
        Some("dbg"),
        &["321", "123"],
        1,
        false
    );

    compile_asm!(
        main_strcmp_2_opt,
        "main_strcmp",
        Some("opt"),
        &["321", "123"],
        1,
        false
    );

    compile_asm!(
        main_strcmp_3,
        "main_strcmp",
        None,
        &["123", "123"],
        0,
        false
    );

    compile_asm!(
        main_strcmp_3_dbg,
        "main_strcmp",
        Some("dbg"),
        &["123", "123"],
        0,
        false
    );

    compile_asm!(
        main_strcmp_3_opt,
        "main_strcmp",
        Some("opt"),
        &["123", "123"],
        0,
        false
    );

    compile_asm!(atoi_0, "atoi", None, &["0"], 0, false);

    compile_asm!(atoi_0_dbg, "atoi", Some("dbg"), &["0"], 0, false);

    compile_asm!(atoi_0_opt, "atoi", Some("opt"), &["0"], 0, false);

    compile_asm!(atoi_1, "atoi", None, &["42"], 42, false);

    compile_asm!(atoi_1_dbg, "atoi", Some("dbg"), &["42"], 42, false);

    compile_asm!(atoi_1_opt, "atoi", Some("opt"), &["42"], 42, false);

    compile_asm!(atoi_2, "atoi", None, &["-2"], 254, false);

    compile_asm!(atoi_2_dbg, "atoi", Some("dbg"), &["-2"], 254, false);

    compile_asm!(atoi_2_opt, "atoi", Some("opt"), &["-2"], 254, false);

    compile_asm!(main_div, "main_div", None, &["1", "2", "3",], 8, false);

    compile_asm!(
        main_div_dbg,
        "main_div",
        Some("dbg"),
        &["1", "2", "3",],
        8,
        false
    );

    compile_asm!(
        main_div_opt,
        "main_div",
        Some("opt"),
        &["1", "2", "3",],
        8,
        false
    );

    compile_asm!(jitty_spinlock, "jitty_spinlock", None, &[], 156, false);

    compile_asm!(
        jitty_spinlock_dbg,
        "jitty_spinlock",
        Some("dbg"),
        &[],
        156,
        false
    );

    compile_asm!(
        jitty_spinlock_opt,
        "jitty_spinlock",
        Some("opt"),
        &[],
        156,
        false
    );

    compile_asm!(main_spilling, "main_spilling", None, &[], 120, false);

    compile_asm!(
        parameter_on_stack,
        "parameter_on_stack",
        None,
        &[],
        36,
        false
    );

    compile_asm!(
        parameter_on_stack_dbg,
        "parameter_on_stack",
        Some("dbg"),
        &[],
        36,
        false
    );

    compile_asm!(
        parameter_on_stack_opt,
        "parameter_on_stack",
        Some("opt"),
        &[],
        36,
        false
    );

    compile_asm!(var_args, "var_args", None, &[], 36, false);

    compile_asm!(var_args_dbg, "var_args", Some("dbg"), &[], 36, false);

    // TODO: Error in Linear Scan
    // compile_asm!(var_args_opt, "var_args", Some("opt"), &[], 36, false);

    compile_asm!(jitty_ticketlock, "jitty_ticketlock", None, &[], 156, false);

    compile_asm!(
        jitty_ticketlock_dbg,
        "jitty_ticketlock",
        Some("dbg"),
        &[],
        156,
        false
    );

    compile_asm!(
        jitty_ticketlock_opt,
        "jitty_ticketlock",
        Some("opt"),
        &[],
        156,
        false
    );

    compile_asm!(
        var_args_stack_alignment,
        "var_args_stack_alignment",
        None,
        &[],
        0,
        false
    );

    compile_asm!(
        var_args_stack_alignment_dbg,
        "var_args_stack_alignment",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        var_args_stack_alignment_opt,
        "var_args_stack_alignment",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(libc_printf, "libc_printf", None, &[], 31, false);

    compile_asm!(libc_printf_dbg, "libc_printf", Some("dbg"), &[], 31, false);

    compile_asm!(libc_printf_opt, "libc_printf", Some("opt"), &[], 31, false);

    compile_asm!(
        list,
        "list",
        None,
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
        Some("dbg"),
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
        Some("opt"),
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

    compile_asm!(jitty_printf, "jitty_printf", None, &[], 0, false);

    compile_asm!(jitty_printf_dbg, "jitty_printf", Some("dbg"), &[], 0, false);

    // TODO: Requires support for additional attributes in parser
    // compile_asm!(jitty_printf_opt, "jitty_printf", Some("opt"), &[], 0, false);

    compile_asm!(
        libc_fprintf,
        "libc_fprintf",
        None,
        &["foo", "bar"],
        0,
        false
    );

    compile_asm!(
        libc_fprintf_dbg,
        "libc_fprintf",
        Some("dbg"),
        &["foo", "bar"],
        0,
        false
    );

    compile_asm!(
        libc_fprintf_opt,
        "libc_fprintf",
        Some("opt"),
        &["foo", "bar"],
        0,
        false
    );

    compile_asm!(
        main_reachable_no_return,
        "main_reachable_no_return",
        None,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_asm!(
        main_reachable_no_return_dbg,
        "main_reachable_no_return",
        Some("dbg"),
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_asm!(
        main_reachable_no_return_opt,
        "main_reachable_no_return",
        Some("opt"),
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_asm!(main_assert, "main_assert", None, &["42"], 42, false);

    compile_asm!(
        main_assert_dbg,
        "main_assert",
        Some("dbg"),
        &["42"],
        42,
        false
    );

    compile_asm!(
        main_assert_opt,
        "main_assert",
        Some("opt"),
        &["42"],
        42,
        false
    );

    compile_asm!(
        main_int_ptr_casts,
        "main_int_ptr_casts",
        None,
        &["42"],
        2,
        false
    );

    compile_asm!(
        main_int_ptr_casts_dbg,
        "main_int_ptr_casts",
        Some("dbg"),
        &["42"],
        2,
        false
    );

    compile_asm!(
        main_int_ptr_casts_opt,
        "main_int_ptr_casts",
        Some("opt"),
        &["42"],
        2,
        false
    );

    compile_asm!(atomic_add_sub, "atomic_add_sub", None, &[], 4, false);

    compile_asm!(
        atomic_add_sub_dbg,
        "atomic_add_sub",
        Some("dbg"),
        &[],
        4,
        false
    );

    compile_asm!(
        atomic_add_sub_opt,
        "atomic_add_sub",
        Some("opt"),
        &[],
        4,
        false
    );

    compile_asm!(atomic_or, "atomic_or", None, &[], 127, false);

    compile_asm!(atomic_or_dbg, "atomic_or", Some("dbg"), &[], 127, false);

    // TODO: Error in Linear Scan
    // compile_asm!(atomic_or_opt, "atomic_or", Some("opt"), &[], 127, false);

    compile_asm!(atomic_and, "atomic_and", None, &[], 128, false);

    compile_asm!(atomic_and_dbg, "atomic_and", Some("dbg"), &[], 128, false);

    // TODO: Errand in Linear Scan
    // compile_asm!(atomic_and_opt, "atomic_and", Some("opt"), &[], 128, false);

    compile_asm!(main_array_odd, "main_array_odd", None, &[], 0, false);

    compile_asm!(
        main_array_odd_dbg,
        "main_array_odd",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        main_array_odd_opt,
        "main_array_odd",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(
        main_ptr_constants,
        "main_ptr_constants",
        None,
        &[],
        0,
        false
    );

    compile_asm!(
        main_ptr_constants_dbg,
        "main_ptr_constants",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        main_ptr_constants_opt,
        "main_ptr_constants",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(main_callbacks_0, "main_callbacks", None, &[], 4, false);

    compile_asm!(
        main_callbacks_dbg_0,
        "main_callbacks",
        Some("dbg"),
        &[],
        4,
        false
    );

    compile_asm!(
        main_callbacks_opt_0,
        "main_callbacks",
        Some("opt"),
        &[],
        4,
        false
    );

    compile_asm!(main_callbacks_1, "main_callbacks", None, &["foo"], 9, false);

    compile_asm!(
        main_callbacks_dbg_1,
        "main_callbacks",
        Some("dbg"),
        &["foo"],
        9,
        false
    );

    compile_asm!(
        main_callbacks_opt_1,
        "main_callbacks",
        Some("opt"),
        &["foo"],
        9,
        false
    );

    compile_asm!(main_128_byte_reg, "main_128_byte_reg", None, &[], 66, false);

    compile_asm!(
        main_128_byte_reg_dbg,
        "main_128_byte_reg",
        Some("dbg"),
        &[],
        66,
        false
    );

    // TODO: Requires support for aggregated constants in parser
    // compile_asm!(main_128_byte_reg_opt, "main_128_byte_reg", Some("opt"), &[], 66, false);

    // XXX: Disable duffs device due to irreducable control flow
    // compile_asm!(duffs_device, "duffs_device", None, &[], 0, false);
    // compile_asm!(duffs_device_dbg, "duffs_device", Some("dbg"), &[], 0, false);
    // compile_asm!(duffs_device_opt, "duffs_device", Some("opt"), &[], 0, false);

    compile_asm!(
        intrinsic_memset,
        "intrinsic_memset",
        None,
        &["foo"],
        10,
        false
    );

    compile_asm!(
        intrinsic_memset_dbg,
        "intrinsic_memset",
        Some("dbg"),
        &["foo"],
        10,
        false
    );

    compile_asm!(
        intrinsic_memset_opt,
        "intrinsic_memset",
        Some("opt"),
        &["foo"],
        10,
        false
    );

    compile_asm!(atomic_fn, "atomic_fn", None, &["foo"], 0, false);

    compile_asm!(atomic_fn_dbg, "atomic_fn", Some("dbg"), &["foo"], 0, false);

    compile_asm!(atomic_fn_opt, "atomic_fn", Some("opt"), &["foo"], 0, false);

    compile_asm!(atomic_fence, "atomic_fence", None, &["foo"], 0, false);

    compile_asm!(
        atomic_fence_dbg,
        "atomic_fence",
        Some("dbg"),
        &["foo"],
        0,
        false
    );

    compile_asm!(
        atomic_fence_opt,
        "atomic_fence",
        Some("opt"),
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_large_intermediate,
        "main_large_intermediate",
        None::<&str>,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_large_intermediate_dbg,
        "main_large_intermediate",
        Some("dbg"),
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_large_intermediate_opt,
        "main_large_intermediate",
        Some("opt"),
        &["foo"],
        0,
        false
    );

    compile_asm!(
        jitty_struct_thread,
        "jitty_struct_thread",
        None::<&str>,
        &["foo"],
        0,
        false
    );

    compile_asm!(
        jitty_struct_thread_dbg,
        "jitty_struct_thread",
        Some("dbg"),
        &["foo"],
        0,
        false
    );

    compile_asm!(
        jitty_struct_thread_opt,
        "jitty_struct_thread",
        Some("opt"),
        &["foo"],
        0,
        false
    );

    compile_asm!(
        main_rev_for_loop,
        "main_rev_for_loop",
        None::<&str>,
        &["1", "2", "3"],
        4,
        false
    );

    compile_asm!(
        main_rev_for_loop_dbg,
        "main_rev_for_loop",
        Some("dbg"),
        &["1", "2", "3"],
        4,
        false
    );

    compile_asm!(
        main_rev_for_loop_opt,
        "main_rev_for_loop",
        Some("opt"),
        &["1", "2", "3"],
        4,
        false
    );

    compile_asm!(
        main_nested_call,
        "main_nested_call",
        None::<&str>,
        &[],
        5,
        false
    );

    compile_asm!(
        main_nested_call_dbg,
        "main_nested_call",
        Some("dbg"),
        &[],
        5,
        false
    );

    compile_asm!(
        main_nested_call_opt,
        "main_nested_call",
        Some("opt"),
        &[],
        5,
        false
    );

    compile_asm!(
        jitty_proc_fs_lookup,
        "jitty_proc_fs_lookup",
        None::<&str>,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_proc_fs_lookup_dbg,
        "jitty_proc_fs_lookup",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_proc_fs_lookup_opt,
        "jitty_proc_fs_lookup",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_net_ipv6_generate_flow_label,
        "jitty_net_ipv6_generate_flow_label",
        None::<&str>,
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_net_ipv6_generate_flow_label_dbg,
        "jitty_net_ipv6_generate_flow_label",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        jitty_net_ipv6_generate_flow_label_opt,
        "jitty_net_ipv6_generate_flow_label",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_returnaddress,
        "intrinsic_returnaddress",
        None::<&str>,
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_returnaddress_dbg,
        "intrinsic_returnaddress",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_returnaddress_opt,
        "intrinsic_returnaddress",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(intrinsic_clz, "intrinsic_clz", None::<&str>, &[], 0, false);

    compile_asm!(
        intrinsic_clz_dbg,
        "intrinsic_clz",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_clz_opt,
        "intrinsic_clz",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(intrinsic_ffs, "intrinsic_ffs", None::<&str>, &[], 0, false);

    compile_asm!(
        intrinsic_ffs_dbg,
        "intrinsic_ffs",
        Some("dbg"),
        &[],
        0,
        false
    );

    compile_asm!(
        intrinsic_ffs_opt,
        "intrinsic_ffs",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_asm!(
        tacle_adpcm_dec,
        "tacle_adpcm_dec",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_adpcm_enc,
        "tacle_adpcm_enc",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_ammunition,
        "tacle_ammunition",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(tacle_anagram, "tacle_anagram", None::<&str>, &[], 0, false);
    compile_asm!(
        tacle_cjpeg_transupp,
        "tacle_cjpeg_transupp",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_g723_enc,
        "tacle_g723_enc",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(tacle_gsm_enc, "tacle_gsm_enc", None::<&str>, &[], 0, false);
    compile_asm!(tacle_gsm_dec, "tacle_gsm_dec", None::<&str>, &[], 0, false);
    compile_asm!(
        tacle_cjpeg_wrbmp,
        "tacle_cjpeg_wrbmp",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_dijkstra,
        "tacle_dijkstra",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_huff_dec,
        "tacle_huff_dec",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_huff_enc,
        "tacle_huff_enc",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_petrinet,
        "tacle_petrinet",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_asm!(
        tacle_statemate,
        "tacle_statemate",
        None::<&str>,
        &[],
        0,
        false
    );

    // TODO: todo!() in lowering pass of llvm-ir-compiler
    // compile_asm!(tacle_h264_dec, "tacle_h264_dec", None::<&str>, &[], 0, false);
    // compile_asm!(tacle_ndes, "tacle_ndes", None::<&str>, &[], 0, false);
    // compile_asm!(tacle_rijndael_dec, "tacle_rijndael_dec", None::<&str>, &[], 0, false);
    // compile_asm!(tacle_rijndael_enc, "tacle_rijndael_enc", None::<&str>, &[], 0, false);

    // TODO: Error in Linear Scan
    // compile_asm!(tacle_mpeg2, "tacle_mpeg2", None::<&str>, &[], 0, false);

    // TODO: llvm-ir-parser fails
    // compile_asm!(tacle_audiobeam, "tacle_audiobeam", None::<&str>, &[], 0, false);
    // compile_asm!(tacle_epic, "tacle_epic", None::<&str>, &[], 0, false);
    // compile_asm!(tacle_fmref, "tacle_fmref", None::<&str>, &[], 0, false);
    // compile_asm!(tacle_susan, "tacle_susan", None::<&str>, &[], 0, false);

    mod spectrev1_mitigation {
        use super::*;

        compile_asm!(main_return_42, "main_return_42", None, &[], 42, true);

        compile_asm!(
            main_return_42_dbg,
            "main_return_42",
            Some("dbg"),
            &[],
            42,
            true
        );

        compile_asm!(
            main_return_42_opt,
            "main_return_42",
            Some("opt"),
            &[],
            42,
            true
        );

        compile_asm!(main_for_loop, "main_for_loop", None, &[], 8, true);

        compile_asm!(
            main_for_loop_dbg,
            "main_for_loop",
            Some("dbg"),
            &[],
            8,
            true
        );

        compile_asm!(
            main_for_loop_opt,
            "main_for_loop",
            Some("opt"),
            &[],
            8,
            true
        );

        compile_asm!(main_if_else_0, "main_if_else", None, &[], 1, true);

        compile_asm!(
            main_if_else_dbg_0,
            "main_if_else",
            Some("dbg"),
            &[],
            1,
            true
        );

        compile_asm!(
            main_if_else_opt_0,
            "main_if_else",
            Some("opt"),
            &[],
            1,
            true
        );

        compile_asm!(main_if_else_1, "main_if_else", None, &["foo"], 2, true);

        compile_asm!(
            main_if_else_dbg_1,
            "main_if_else",
            Some("dbg"),
            &["foo"],
            2,
            true
        );

        compile_asm!(
            main_if_else_opt_1,
            "main_if_else",
            Some("opt"),
            &["foo"],
            2,
            true
        );

        compile_asm!(
            main_if_else_2,
            "main_if_else",
            None,
            &["foo", "bar"],
            2,
            true
        );

        compile_asm!(
            main_if_else_dbg_2,
            "main_if_else",
            Some("dbg"),
            &["foo", "bar"],
            2,
            true
        );

        compile_asm!(
            main_if_else_opt_2,
            "main_if_else",
            Some("opt"),
            &["foo", "bar"],
            2,
            true
        );

        compile_asm!(main_switch_0, "main_switch", None, &[], 42, true);

        compile_asm!(main_switch_dbg_0, "main_switch", Some("dbg"), &[], 42, true);

        compile_asm!(main_switch_opt_0, "main_switch", Some("opt"), &[], 42, true);

        compile_asm!(main_switch_1, "main_switch", None, &["foo"], 64, true);

        compile_asm!(
            main_switch_dbg_1,
            "main_switch",
            Some("dbg"),
            &["foo"],
            64,
            true
        );

        compile_asm!(
            main_switch_opt_1,
            "main_switch",
            Some("opt"),
            &["foo"],
            64,
            true
        );

        compile_asm!(main_call, "main_call", None, &[], 3, true);

        compile_asm!(main_call_dbg, "main_call", Some("dbg"), &[], 3, true);

        compile_asm!(main_call_opt, "main_call", Some("opt"), &[], 3, true);

        compile_asm!(main_return_argc_0, "main_return_argc", None, &[], 1, true);

        compile_asm!(
            main_return_argc_dbg_0,
            "main_return_argc",
            Some("dbg"),
            &[],
            1,
            true
        );

        compile_asm!(
            main_return_argc_opt_0,
            "main_return_argc",
            Some("opt"),
            &[],
            1,
            true
        );

        compile_asm!(
            main_return_argc_1,
            "main_return_argc",
            None,
            &["foo", "bar"],
            3,
            true
        );

        compile_asm!(
            main_return_argc_dbg_1,
            "main_return_argc",
            Some("dbg"),
            &["foo", "bar"],
            3,
            true
        );

        compile_asm!(
            main_return_argc_opt_1,
            "main_return_argc",
            Some("opt"),
            &["foo", "bar"],
            3,
            true
        );

        compile_asm!(main_add, "main_add", None, &["foo", "bar"], 6, true);

        compile_asm!(
            main_add_dbg,
            "main_add",
            Some("dbg"),
            &["foo", "bar"],
            6,
            true
        );

        compile_asm!(
            main_add_opt,
            "main_add",
            Some("opt"),
            &["foo", "bar"],
            6,
            true
        );

        compile_asm!(main_sub, "main_sub", None, &["foo", "bar"], 78, true);

        compile_asm!(
            main_sub_dbg,
            "main_sub",
            Some("dbg"),
            &["foo", "bar"],
            78,
            true
        );

        compile_asm!(
            main_sub_opt,
            "main_sub",
            Some("opt"),
            &["foo", "bar"],
            78,
            true
        );

        compile_asm!(main_mul, "main_mul", None, &["foo", "bar"], 189, true);

        compile_asm!(
            main_mul_dbg,
            "main_mul",
            Some("dbg"),
            &["foo", "bar"],
            189,
            true
        );

        compile_asm!(
            main_mul_opt,
            "main_mul",
            Some("opt"),
            &["foo", "bar"],
            189,
            true
        );

        compile_asm!(main_or, "main_or", None, &["foo"], 11, true);

        compile_asm!(main_or_dbg, "main_or", Some("dbg"), &["foo"], 11, true);

        compile_asm!(main_or_opt, "main_or", Some("opt"), &["foo"], 11, true);

        compile_asm!(main_xor, "main_xor", None, &["foo"], 11, true);

        compile_asm!(main_xor_dbg, "main_xor", Some("dbg"), &["foo"], 11, true);

        compile_asm!(main_xor_opt, "main_xor", Some("opt"), &["foo"], 11, true);

        compile_asm!(main_array, "main_array", None, &["foo"], 3, true);

        compile_asm!(main_array_dbg, "main_array", Some("dbg"), &["foo"], 3, true);

        compile_asm!(main_array_opt, "main_array", Some("opt"), &["foo"], 3, true);

        compile_asm!(main_array_2d, "main_array_2d", None, &[], 0, true);

        compile_asm!(
            main_array_2d_dbg,
            "main_array_2d",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            main_array_2d_opt,
            "main_array_2d",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(main_struct, "main_struct", None, &["foo"], 74, true);

        compile_asm!(
            main_struct_dbg,
            "main_struct",
            Some("dbg"),
            &["foo"],
            74,
            true
        );

        compile_asm!(
            main_struct_opt,
            "main_struct",
            Some("opt"),
            &["foo"],
            74,
            true
        );

        compile_asm!(main_trunc, "main_trunc", None, &["foo"], 0xc2, true);

        compile_asm!(
            main_trunc_dbg,
            "main_trunc",
            Some("dbg"),
            &["foo"],
            0xc2,
            true
        );

        compile_asm!(
            main_trunc_opt,
            "main_trunc",
            Some("opt"),
            &["foo"],
            0xc2,
            true
        );

        compile_asm!(main_phi, "main_phi", None, &["c", "c"], 0, true);

        compile_asm!(main_phi_dbg, "main_phi", Some("dbg"), &["c", "c"], 0, true);

        compile_asm!(main_phi_opt, "main_phi", Some("opt"), &["c", "c"], 0, true);

        compile_asm!(main_fibonacci, "main_fibonacci", None, &["foo"], 55, true);

        compile_asm!(
            main_fibonacci_dbg,
            "main_fibonacci",
            Some("dbg"),
            &["foo"],
            55,
            true
        );

        compile_asm!(
            main_fibonacci_opt,
            "main_fibonacci",
            Some("opt"),
            &["foo"],
            55,
            true
        );

        compile_asm!(main_global_var, "main_global_var", None, &["foo"], 42, true);

        compile_asm!(
            main_global_var_dbg,
            "main_global_var",
            Some("dbg"),
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_global_var_opt,
            "main_global_var",
            Some("opt"),
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_global_var_array,
            "main_global_var_array",
            None,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_global_var_array_dbg,
            "main_global_var_array",
            Some("dbg"),
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_global_var_array_opt,
            "main_global_var_array",
            Some("opt"),
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_global_var_struct,
            "main_global_var_struct",
            None,
            &["foo"],
            6,
            true
        );

        compile_asm!(
            main_global_var_struct_dbg,
            "main_global_var_struct",
            Some("dbg"),
            &["foo"],
            6,
            true
        );

        compile_asm!(
            main_global_var_struct_opt,
            "main_global_var_struct",
            Some("opt"),
            &["foo"],
            6,
            true
        );

        compile_asm!(main_fn_ptr, "main_fn_ptr", None, &["foo"], 42, true);

        compile_asm!(
            main_fn_ptr_dbg,
            "main_fn_ptr",
            Some("dbg"),
            &["foo"],
            42,
            true
        );

        compile_asm!(
            main_fn_ptr_opt,
            "main_fn_ptr",
            Some("opt"),
            &["foo"],
            42,
            true
        );

        compile_asm!(
            intrinsic_memcpy,
            "intrinsic_memcpy",
            None,
            &["foo"],
            55,
            true
        );

        compile_asm!(
            intrinsic_memcpy_dbg,
            "intrinsic_memcpy",
            Some("dbg"),
            &["foo"],
            55,
            true
        );

        compile_asm!(
            intrinsic_memcpy_opt,
            "intrinsic_memcpy",
            Some("opt"),
            &["foo"],
            55,
            true
        );

        compile_asm!(
            bubble_sort_generic,
            "bubble_sort_generic",
            None,
            &["foo"],
            3,
            true
        );

        compile_asm!(
            bubble_sort_generic_dbg,
            "bubble_sort_generic",
            Some("dbg"),
            &["foo"],
            3,
            true
        );

        compile_asm!(
            bubble_sort_generic_opt,
            "bubble_sort_generic",
            Some("opt"),
            &["foo"],
            3,
            true
        );

        compile_asm!(main_strlen, "main_strlen", None, &["foo"], 3, true);

        compile_asm!(
            main_strlen_dbg,
            "main_strlen",
            Some("dbg"),
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_strlen_opt,
            "main_strlen",
            Some("opt"),
            &["foo"],
            3,
            true
        );

        compile_asm!(
            main_strlen_extended,
            "main_strlen_extended",
            None,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_asm!(
            main_strlen_extended_dbg,
            "main_strlen_extended",
            Some("dbg"),
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_asm!(
            main_strlen_extended_opt,
            "main_strlen_extended",
            Some("opt"),
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_asm!(main_strcmp_0, "main_strcmp", None, &[], 254, true);

        compile_asm!(
            main_strcmp_0_dbg,
            "main_strcmp",
            Some("dbg"),
            &[],
            254,
            true
        );

        compile_asm!(
            main_strcmp_0_opt,
            "main_strcmp",
            Some("opt"),
            &[],
            254,
            true
        );

        compile_asm!(
            main_strcmp_1,
            "main_strcmp",
            None,
            &["123", "321"],
            255,
            true
        );

        compile_asm!(
            main_strcmp_1_dbg,
            "main_strcmp",
            Some("dbg"),
            &["123", "321"],
            255,
            true
        );

        compile_asm!(
            main_strcmp_1_opt,
            "main_strcmp",
            Some("opt"),
            &["123", "321"],
            255,
            true
        );

        compile_asm!(main_strcmp_2, "main_strcmp", None, &["321", "123"], 1, true);

        compile_asm!(
            main_strcmp_2_dbg,
            "main_strcmp",
            Some("dbg"),
            &["321", "123"],
            1,
            true
        );

        compile_asm!(
            main_strcmp_2_opt,
            "main_strcmp",
            Some("opt"),
            &["321", "123"],
            1,
            true
        );

        compile_asm!(main_strcmp_3, "main_strcmp", None, &["123", "123"], 0, true);

        compile_asm!(
            main_strcmp_3_dbg,
            "main_strcmp",
            Some("dbg"),
            &["123", "123"],
            0,
            true
        );

        compile_asm!(
            main_strcmp_3_opt,
            "main_strcmp",
            Some("opt"),
            &["123", "123"],
            0,
            true
        );

        compile_asm!(atoi_0, "atoi", None, &["0"], 0, true);

        compile_asm!(atoi_0_dbg, "atoi", Some("dbg"), &["0"], 0, true);

        compile_asm!(atoi_0_opt, "atoi", Some("opt"), &["0"], 0, true);

        compile_asm!(atoi_1, "atoi", None, &["42"], 42, true);

        compile_asm!(atoi_1_dbg, "atoi", Some("dbg"), &["42"], 42, true);

        compile_asm!(atoi_1_opt, "atoi", Some("opt"), &["42"], 42, true);

        compile_asm!(atoi_2, "atoi", None, &["-2"], 254, true);

        compile_asm!(atoi_2_dbg, "atoi", Some("dbg"), &["-2"], 254, true);

        compile_asm!(atoi_2_opt, "atoi", Some("opt"), &["-2"], 254, true);

        compile_asm!(main_div, "main_div", None, &["1", "2", "3",], 8, true);

        compile_asm!(
            main_div_dbg,
            "main_div",
            Some("dbg"),
            &["1", "2", "3",],
            8,
            true
        );

        compile_asm!(
            main_div_opt,
            "main_div",
            Some("opt"),
            &["1", "2", "3",],
            8,
            true
        );

        compile_asm!(jitty_spinlock, "jitty_spinlock", None, &[], 156, true);

        compile_asm!(
            jitty_spinlock_dbg,
            "jitty_spinlock",
            Some("dbg"),
            &[],
            156,
            true
        );

        compile_asm!(
            jitty_spinlock_opt,
            "jitty_spinlock",
            Some("opt"),
            &[],
            156,
            true
        );

        compile_asm!(main_spilling, "main_spilling", None, &[], 120, true);

        compile_asm!(
            parameter_on_stack,
            "parameter_on_stack",
            None,
            &[],
            36,
            true
        );

        compile_asm!(
            parameter_on_stack_dbg,
            "parameter_on_stack",
            Some("dbg"),
            &[],
            36,
            true
        );

        compile_asm!(
            parameter_on_stack_opt,
            "parameter_on_stack",
            Some("opt"),
            &[],
            36,
            true
        );

        compile_asm!(var_args, "var_args", None, &[], 36, true);

        compile_asm!(var_args_dbg, "var_args", Some("dbg"), &[], 36, true);

        // TODO: Error in Linear Scan
        // compile_asm!(var_args_opt, "var_args", Some("opt"), &[], 36, true);

        compile_asm!(jitty_ticketlock, "jitty_ticketlock", None, &[], 156, true);

        compile_asm!(
            jitty_ticketlock_dbg,
            "jitty_ticketlock",
            Some("dbg"),
            &[],
            156,
            true
        );

        compile_asm!(
            jitty_ticketlock_opt,
            "jitty_ticketlock",
            Some("opt"),
            &[],
            156,
            true
        );

        compile_asm!(
            var_args_stack_alignment,
            "var_args_stack_alignment",
            None,
            &[],
            0,
            true
        );

        compile_asm!(
            var_args_stack_alignment_dbg,
            "var_args_stack_alignment",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            var_args_stack_alignment_opt,
            "var_args_stack_alignment",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(libc_printf, "libc_printf", None, &[], 31, true);

        compile_asm!(libc_printf_dbg, "libc_printf", Some("dbg"), &[], 31, true);

        compile_asm!(libc_printf_opt, "libc_printf", Some("opt"), &[], 31, true);

        compile_asm!(
            list,
            "list",
            None,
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
            Some("dbg"),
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
            Some("opt"),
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

        compile_asm!(jitty_printf, "jitty_printf", None, &[], 0, true);

        compile_asm!(jitty_printf_dbg, "jitty_printf", Some("dbg"), &[], 0, true);

        // TODO: Requires support for additional attributes in parser
        // compile_asm!(jitty_printf_opt, "jitty_printf", Some("opt"), &[], 0, true);

        compile_asm!(libc_fprintf, "libc_fprintf", None, &["foo", "bar"], 0, true);

        compile_asm!(
            libc_fprintf_dbg,
            "libc_fprintf",
            Some("dbg"),
            &["foo", "bar"],
            0,
            true
        );

        compile_asm!(
            libc_fprintf_opt,
            "libc_fprintf",
            Some("opt"),
            &["foo", "bar"],
            0,
            true
        );

        compile_asm!(
            main_reachable_no_return,
            "main_reachable_no_return",
            None,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_asm!(
            main_reachable_no_return_dbg,
            "main_reachable_no_return",
            Some("dbg"),
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_asm!(
            main_reachable_no_return_opt,
            "main_reachable_no_return",
            Some("opt"),
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_asm!(main_assert, "main_assert", None, &["42"], 42, true);

        compile_asm!(
            main_assert_dbg,
            "main_assert",
            Some("dbg"),
            &["42"],
            42,
            true
        );

        compile_asm!(
            main_assert_opt,
            "main_assert",
            Some("opt"),
            &["42"],
            42,
            true
        );

        compile_asm!(
            main_int_ptr_casts,
            "main_int_ptr_casts",
            None,
            &["42"],
            2,
            true
        );

        compile_asm!(
            main_int_ptr_casts_dbg,
            "main_int_ptr_casts",
            Some("dbg"),
            &["42"],
            2,
            true
        );

        compile_asm!(
            main_int_ptr_casts_opt,
            "main_int_ptr_casts",
            Some("opt"),
            &["42"],
            2,
            true
        );

        compile_asm!(atomic_add_sub, "atomic_add_sub", None, &[], 4, true);

        compile_asm!(
            atomic_add_sub_dbg,
            "atomic_add_sub",
            Some("dbg"),
            &[],
            4,
            true
        );

        compile_asm!(
            atomic_add_sub_opt,
            "atomic_add_sub",
            Some("opt"),
            &[],
            4,
            true
        );

        compile_asm!(atomic_or, "atomic_or", None, &[], 127, true);

        compile_asm!(atomic_or_dbg, "atomic_or", Some("dbg"), &[], 127, true);

        // TODO: Error in Linear Scan
        // compile_asm!(atomic_or_opt, "atomic_or", Some("opt"), &[], 127, true);

        compile_asm!(atomic_and, "atomic_and", None, &[], 128, true);

        compile_asm!(atomic_and_dbg, "atomic_and", Some("dbg"), &[], 128, true);

        // TODO: Errand in Linear Scan
        // compile_asm!(atomic_and_opt, "atomic_and", Some("opt"), &[], 128, true);

        compile_asm!(main_array_odd, "main_array_odd", None, &[], 0, true);

        compile_asm!(
            main_array_odd_dbg,
            "main_array_odd",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            main_array_odd_opt,
            "main_array_odd",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(main_ptr_constants, "main_ptr_constants", None, &[], 0, true);

        compile_asm!(
            main_ptr_constants_dbg,
            "main_ptr_constants",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            main_ptr_constants_opt,
            "main_ptr_constants",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(main_callbacks_0, "main_callbacks", None, &[], 4, true);

        compile_asm!(
            main_callbacks_dbg_0,
            "main_callbacks",
            Some("dbg"),
            &[],
            4,
            true
        );

        compile_asm!(
            main_callbacks_opt_0,
            "main_callbacks",
            Some("opt"),
            &[],
            4,
            true
        );

        compile_asm!(main_callbacks_1, "main_callbacks", None, &["foo"], 9, true);

        compile_asm!(
            main_callbacks_dbg_1,
            "main_callbacks",
            Some("dbg"),
            &["foo"],
            9,
            true
        );

        compile_asm!(
            main_callbacks_opt_1,
            "main_callbacks",
            Some("opt"),
            &["foo"],
            9,
            true
        );

        compile_asm!(main_128_byte_reg, "main_128_byte_reg", None, &[], 66, true);

        compile_asm!(
            main_128_byte_reg_dbg,
            "main_128_byte_reg",
            Some("dbg"),
            &[],
            66,
            true
        );

        // TODO: Requires support for aggregated constants in parser
        // compile_asm!(main_128_byte_reg_opt, "main_128_byte_reg", Some("opt"), &[], 66, true);

        // XXX: Disable duffs device due to irreducable control flow
        // compile_asm!(duffs_device, "duffs_device", None, &[], 0, true);
        // compile_asm!(duffs_device_dbg, "duffs_device", Some("dbg"), &[], 0, true);
        // compile_asm!(duffs_device_opt, "duffs_device", Some("opt"), &[], 0, true);

        compile_asm!(
            intrinsic_memset,
            "intrinsic_memset",
            None,
            &["foo"],
            10,
            true
        );

        compile_asm!(
            intrinsic_memset_dbg,
            "intrinsic_memset",
            Some("dbg"),
            &["foo"],
            10,
            true
        );

        compile_asm!(
            intrinsic_memset_opt,
            "intrinsic_memset",
            Some("opt"),
            &["foo"],
            10,
            true
        );

        compile_asm!(atomic_fn, "atomic_fn", None, &["foo"], 0, true);

        compile_asm!(atomic_fn_dbg, "atomic_fn", Some("dbg"), &["foo"], 0, true);

        compile_asm!(atomic_fn_opt, "atomic_fn", Some("opt"), &["foo"], 0, true);

        compile_asm!(atomic_fence, "atomic_fence", None, &["foo"], 0, true);

        compile_asm!(
            atomic_fence_dbg,
            "atomic_fence",
            Some("dbg"),
            &["foo"],
            0,
            true
        );

        compile_asm!(
            atomic_fence_opt,
            "atomic_fence",
            Some("opt"),
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_large_intermediate,
            "main_large_intermediate",
            None::<&str>,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_large_intermediate_dbg,
            "main_large_intermediate",
            Some("dbg"),
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_large_intermediate_opt,
            "main_large_intermediate",
            Some("opt"),
            &["foo"],
            0,
            true
        );

        compile_asm!(
            jitty_struct_thread,
            "jitty_struct_thread",
            None::<&str>,
            &["foo"],
            0,
            true
        );

        compile_asm!(
            jitty_struct_thread_dbg,
            "jitty_struct_thread",
            Some("dbg"),
            &["foo"],
            0,
            true
        );

        compile_asm!(
            jitty_struct_thread_opt,
            "jitty_struct_thread",
            Some("opt"),
            &["foo"],
            0,
            true
        );

        compile_asm!(
            main_rev_for_loop,
            "main_rev_for_loop",
            None::<&str>,
            &["1", "2", "3"],
            4,
            true
        );

        compile_asm!(
            main_rev_for_loop_dbg,
            "main_rev_for_loop",
            Some("dbg"),
            &["1", "2", "3"],
            4,
            true
        );

        compile_asm!(
            main_rev_for_loop_opt,
            "main_rev_for_loop",
            Some("opt"),
            &["1", "2", "3"],
            4,
            true
        );

        compile_asm!(
            main_nested_call,
            "main_nested_call",
            None::<&str>,
            &[],
            5,
            true
        );

        compile_asm!(
            main_nested_call_dbg,
            "main_nested_call",
            Some("dbg"),
            &[],
            5,
            true
        );

        compile_asm!(
            main_nested_call_opt,
            "main_nested_call",
            Some("opt"),
            &[],
            5,
            true
        );

        compile_asm!(
            jitty_proc_fs_lookup,
            "jitty_proc_fs_lookup",
            None::<&str>,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_proc_fs_lookup_dbg,
            "jitty_proc_fs_lookup",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_proc_fs_lookup_opt,
            "jitty_proc_fs_lookup",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_net_ipv6_generate_flow_label,
            "jitty_net_ipv6_generate_flow_label",
            None::<&str>,
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_net_ipv6_generate_flow_label_dbg,
            "jitty_net_ipv6_generate_flow_label",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            jitty_net_ipv6_generate_flow_label_opt,
            "jitty_net_ipv6_generate_flow_label",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_returnaddress,
            "intrinsic_returnaddress",
            None::<&str>,
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_returnaddress_dbg,
            "intrinsic_returnaddress",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_returnaddress_opt,
            "intrinsic_returnaddress",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(intrinsic_clz, "intrinsic_clz", None::<&str>, &[], 0, true);

        compile_asm!(
            intrinsic_clz_dbg,
            "intrinsic_clz",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_clz_opt,
            "intrinsic_clz",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(intrinsic_ffs, "intrinsic_ffs", None::<&str>, &[], 0, true);

        compile_asm!(
            intrinsic_ffs_dbg,
            "intrinsic_ffs",
            Some("dbg"),
            &[],
            0,
            true
        );

        compile_asm!(
            intrinsic_ffs_opt,
            "intrinsic_ffs",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_asm!(
            tacle_adpcm_dec,
            "tacle_adpcm_dec",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_adpcm_enc,
            "tacle_adpcm_enc",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_asm!(
            tacle_ammunition,
            "tacle_ammunition",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_asm!(tacle_anagram, "tacle_anagram", None::<&str>, &[], 0, true);
        compile_asm!(
            tacle_cjpeg_transupp,
            "tacle_cjpeg_transupp",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_asm!(tacle_g723_enc, "tacle_g723_enc", None::<&str>, &[], 0, true);
        compile_asm!(tacle_gsm_enc, "tacle_gsm_enc", None::<&str>, &[], 0, true);
        compile_asm!(tacle_gsm_dec, "tacle_gsm_dec", None::<&str>, &[], 0, true);
        compile_asm!(
            tacle_cjpeg_wrbmp,
            "tacle_cjpeg_wrbmp",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_asm!(tacle_dijkstra, "tacle_dijkstra", None::<&str>, &[], 0, true);
        compile_asm!(tacle_huff_dec, "tacle_huff_dec", None::<&str>, &[], 0, true);
        compile_asm!(tacle_huff_enc, "tacle_huff_enc", None::<&str>, &[], 0, true);
        compile_asm!(tacle_petrinet, "tacle_petrinet", None::<&str>, &[], 0, true);
        compile_asm!(
            tacle_statemate,
            "tacle_statemate",
            None::<&str>,
            &[],
            0,
            true
        );

        // TODO: todo!() in lowering pass of llvm-ir-compiler
        // compile_asm!(tacle_h264_dec, "tacle_h264_dec", None::<&str>, &[], 0, true);
        // compile_asm!(tacle_ndes, "tacle_ndes", None::<&str>, &[], 0, true);
        // compile_asm!(tacle_rijndael_dec, "tacle_rijndael_dec", None::<&str>, &[], 0, true);
        // compile_asm!(tacle_rijndael_enc, "tacle_rijndael_enc", None::<&str>, &[], 0, true);

        // TODO: Error in Linear Scan
        // compile_asm!(tacle_mpeg2, "tacle_mpeg2", None::<&str>, &[], 0, true);

        // TODO: llvm-ir-parser fails
        // compile_asm!(tacle_audiobeam, "tacle_audiobeam", None::<&str>, &[], 0, true);
        // compile_asm!(tacle_epic, "tacle_epic", None::<&str>, &[], 0, true);
        // compile_asm!(tacle_fmref, "tacle_fmref", None::<&str>, &[], 0, true);
        // compile_asm!(tacle_susan, "tacle_susan", None::<&str>, &[], 0, true);
    }
}

mod obj {
    use super::*;

    fn __compile_obj(
        fn_name: &'static str,
        test_name: &'static str,
        version: Option<&'static str>,
        args: &[&'static str],
        exit_value: i32,
        spectrev1_mitigation: bool,
    ) {
        // Prepare (optional) logging
        common::init();

        // Get suffix based on version (dbg/opt/...)
        let suffix = match version {
            Some(suffix) => std::format!("-{}", suffix),
            None => String::new(),
        };
        let ignore_metadata = version != Some("dbg");

        // Compile assembly file
        let output = OsString::from(std::format!(
            "./test_outputs/obj/{}{}.elf",
            test_name,
            suffix
        ));
        let function = move || {
            let input_bc_str = std::format!("./test_inputs/{}/test{}.bc", test_name, suffix);
            let input_bc_path = Path::new(input_bc_str.as_str());

            let output_obj_str = std::format!("./test_outputs/obj/{}{}.o", test_name, suffix);
            let output_obj_path = Path::new(output_obj_str.as_str());

            let output_elf_str = std::format!("./test_outputs/obj/{}{}.elf", test_name, suffix);
            let output_elf_path = Path::new(output_elf_str.as_str());

            let output_txt_str = std::format!("./test_outputs/obj/{}.txt", fn_name);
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
            command.arg(OsString::from(output_obj_str));
            command.arg(OsString::from("-no-pie"));
            command.arg(OsString::from("-o"));
            command.arg(OsString::from(output_elf_str));
            match command.status() {
                Ok(result) if result.success() => true,
                _ => false,
            }
        };
        let compile_query = Query::new(function, output);
        let elf = match QUERY_EXECUTOR.compile(compile_query) {
            Some(elf) => elf,
            None => panic!("Compiler invocation failed!"),
        };

        // Run ELF
        let output = Command::new(elf)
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
        let output_txt_str = std::format!("./test_outputs/obj/{}.txt", fn_name);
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
            fn $fn_name() {}
        };
    }

    compile_obj!(main_return_42, "main_return_42", None, &[], 42, false);

    compile_obj!(
        main_return_42_opt,
        main_return_42,
        Some("opt"),
        &[],
        42,
        false
    );

    compile_obj!(main_for_loop, "main_for_loop", None, &[], 8, false);

    compile_obj!(
        main_for_loop_opt,
        "main_for_loop",
        Some("opt"),
        &[],
        8,
        false
    );

    compile_obj!(main_if_else_0, "main_if_else", None, &[], 1, false);

    compile_obj!(
        main_if_else_opt_0,
        "main_if_else",
        Some("opt"),
        &[],
        1,
        false
    );

    compile_obj!(main_if_else_1, "main_if_else", None, &["foo"], 2, false);

    compile_obj!(
        main_if_else_opt_1,
        main_if_else,
        Some("opt"),
        &["foo"],
        2,
        false
    );

    compile_obj!(
        main_if_else_2,
        main_if_else,
        None,
        &["foo", "bar"],
        2,
        false
    );

    compile_obj!(
        main_if_else_opt_2,
        main_if_else,
        Some("opt"),
        &["foo", "bar"],
        2,
        false
    );

    compile_obj!(main_switch_0, "main_switch", None, &[], 42, false);

    compile_obj!(
        main_switch_opt_0,
        "main_switch",
        Some("opt"),
        &[],
        42,
        false
    );

    compile_obj!(main_switch_1, "main_switch", None, &["foo"], 64, false);

    compile_obj!(
        main_switch_opt_1,
        main_switch,
        Some("opt"),
        &["foo"],
        64,
        false
    );

    compile_obj!(main_call, "main_call", None, &[], 3, false);

    compile_obj!(main_call_opt, "main_call", Some("opt"), &[], 3, false);

    compile_obj!(main_return_argc_0, "main_return_argc", None, &[], 1, false);

    compile_obj!(
        main_return_argc_opt_0,
        main_return_argc,
        Some("opt"),
        &[],
        1,
        false
    );

    compile_obj!(
        main_return_argc_1,
        main_return_argc,
        None,
        &["foo", "bar"],
        3,
        false
    );

    compile_obj!(
        main_return_argc_opt_1,
        main_return_argc,
        Some("opt"),
        &["foo", "bar"],
        3,
        false
    );

    compile_obj!(main_add, "main_add", None, &["foo", "bar"], 6, false);

    compile_obj!(
        main_add_opt,
        main_add,
        Some("opt"),
        &["foo", "bar"],
        6,
        false
    );

    compile_obj!(main_sub, "main_sub", None, &["foo", "bar"], 78, false);

    compile_obj!(
        main_sub_opt,
        main_sub,
        Some("opt"),
        &["foo", "bar"],
        78,
        false
    );

    compile_obj!(main_mul, "main_mul", None, &["foo", "bar"], 189, false);

    compile_obj!(
        main_mul_opt,
        main_mul,
        Some("opt"),
        &["foo", "bar"],
        189,
        false
    );

    compile_obj!(main_or, "main_or", None, &["foo"], 11, false);

    compile_obj!(main_or_opt, "main_or", Some("opt"), &["foo"], 11, false);

    compile_obj!(main_xor, "main_xor", None, &["foo"], 11, false);

    compile_obj!(main_xor_opt, "main_xor", Some("opt"), &["foo"], 11, false);

    compile_obj!(main_array, "main_array", None, &["foo"], 3, false);

    compile_obj!(
        main_array_opt,
        "main_array",
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_obj!(main_array_2d, "main_array_2d", None, &[], 0, false);

    compile_obj!(
        main_array_2d_opt,
        "main_array_2d",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(main_struct, "main_struct", None, &["foo"], 74, false);

    compile_obj!(
        main_struct_opt,
        main_struct,
        Some("opt"),
        &["foo"],
        74,
        false
    );

    compile_obj!(main_trunc, "main_trunc", None, &["foo"], 0xc2, false);

    compile_obj!(
        main_trunc_opt,
        main_trunc,
        Some("opt"),
        &["foo"],
        0xc2,
        false
    );

    compile_obj!(main_phi, "main_phi", None, &["c", "c"], 0, false);

    compile_obj!(main_phi_opt, "main_phi", Some("opt"), &["c", "c"], 0, false);

    compile_obj!(main_fibonacci, "main_fibonacci", None, &["foo"], 55, false);

    compile_obj!(
        main_fibonacci_opt,
        main_fibonacci,
        Some("opt"),
        &["foo"],
        55,
        false
    );

    compile_obj!(
        main_global_var,
        "main_global_var",
        None,
        &["foo"],
        42,
        false
    );

    compile_obj!(
        main_global_var_opt,
        main_global_var,
        Some("opt"),
        &["foo"],
        42,
        false
    );

    compile_obj!(
        main_global_var_array,
        main_global_var_array,
        None,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_global_var_array_opt,
        main_global_var_array,
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_global_var_struct,
        main_global_var_struct,
        None,
        &["foo"],
        6,
        false
    );

    compile_obj!(
        main_global_var_struct_opt,
        main_global_var_struct,
        Some("opt"),
        &["foo"],
        6,
        false
    );

    compile_obj!(main_fn_ptr, "main_fn_ptr", None, &["foo"], 42, false);

    compile_obj!(
        main_fn_ptr_opt,
        main_fn_ptr,
        Some("opt"),
        &["foo"],
        42,
        false
    );

    compile_obj!(
        intrinsic_memcpy,
        intrinsic_memcpy,
        None,
        &["foo"],
        55,
        false
    );

    compile_obj!(
        intrinsic_memcpy_opt,
        intrinsic_memcpy,
        Some("opt"),
        &["foo"],
        55,
        false
    );

    compile_obj!(
        bubble_sort_generic,
        bubble_sort_generic,
        None,
        &["foo"],
        3,
        false
    );

    compile_obj!(
        bubble_sort_generic_opt,
        bubble_sort_generic,
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_obj!(main_strlen, "main_strlen", None, &["foo"], 3, false);

    compile_obj!(
        main_strlen_opt,
        main_strlen,
        Some("opt"),
        &["foo"],
        3,
        false
    );

    compile_obj!(
        main_strlen_extended,
        main_strlen_extended,
        None,
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_obj!(
        main_strlen_extended_opt,
        main_strlen_extended,
        Some("opt"),
        &["foo", "bar", "baz"],
        9,
        false
    );

    compile_obj!(main_strcmp_0, "main_strcmp", None, &[], 254, false);

    compile_obj!(
        main_strcmp_0_opt,
        "main_strcmp",
        Some("opt"),
        &[],
        254,
        false
    );

    compile_obj!(
        main_strcmp_1,
        main_strcmp,
        None,
        &["123", "321"],
        255,
        false
    );

    compile_obj!(
        main_strcmp_1_opt,
        main_strcmp,
        Some("opt"),
        &["123", "321"],
        255,
        false
    );

    compile_obj!(
        main_strcmp_2,
        "main_strcmp",
        None,
        &["321", "123"],
        1,
        false
    );

    compile_obj!(
        main_strcmp_2_opt,
        main_strcmp,
        Some("opt"),
        &["321", "123"],
        1,
        false
    );

    compile_obj!(
        main_strcmp_3,
        "main_strcmp",
        None,
        &["123", "123"],
        0,
        false
    );

    compile_obj!(
        main_strcmp_3_opt,
        main_strcmp,
        Some("opt"),
        &["123", "123"],
        0,
        false
    );

    compile_obj!(atoi_0, "atoi", None, &["0"], 0, false);

    compile_obj!(atoi_0_opt, "atoi", Some("opt"), &["0"], 0, false);

    compile_obj!(atoi_1, "atoi", None, &["42"], 42, false);

    compile_obj!(atoi_1_opt, "atoi", Some("opt"), &["42"], 42, false);

    compile_obj!(atoi_2, "atoi", None, &["-2"], 254, false);

    compile_obj!(atoi_2_opt, "atoi", Some("opt"), &["-2"], 254, false);

    compile_obj!(main_div, "main_div", None, &["1", "2", "3",], 8, false);

    compile_obj!(
        main_div_opt,
        main_div,
        Some("opt"),
        &["1", "2", "3",],
        8,
        false
    );

    compile_obj!(jitty_spinlock, "jitty_spinlock", None, &[], 156, false);

    compile_obj!(
        jitty_spinlock_opt,
        jitty_spinlock,
        Some("opt"),
        &[],
        156,
        false
    );

    compile_obj!(main_spilling, "main_spilling", None, &[], 120, false);

    compile_obj!(
        parameter_on_stack,
        "parameter_on_stack",
        None,
        &[],
        36,
        false
    );

    compile_obj!(
        parameter_on_stack_opt,
        parameter_on_stack,
        Some("opt"),
        &[],
        36,
        false
    );

    compile_obj!(var_args, "var_args", None, &[], 36, false);

    // TODO: Error in Linear Scan
    // compile_obj!(var_args_opt, "var_args", Some("opt"), &[], 36, false);

    compile_obj!(jitty_ticketlock, "jitty_ticketlock", None, &[], 156, false);

    compile_obj!(
        jitty_ticketlock_opt,
        jitty_ticketlock,
        Some("opt"),
        &[],
        156,
        false
    );

    compile_obj!(
        var_args_stack_alignment,
        var_args_stack_alignment,
        None,
        &[],
        0,
        false
    );

    compile_obj!(
        var_args_stack_alignment_opt,
        var_args_stack_alignment,
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(libc_printf, "libc_printf", None, &[], 31, false);

    compile_obj!(libc_printf_opt, "libc_printf", Some("opt"), &[], 31, false);

    compile_obj!(
        list,
        list,
        None,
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
        list,
        Some("opt"),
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

    compile_obj!(jitty_printf, "jitty_printf", None, &[], 0, false);

    // TODO: Requires support for additional attributes in parser
    // compile_obj!(jitty_printf_opt, "jitty_printf", Some("opt"), &[], 0, false);

    compile_obj!(
        libc_fprintf,
        "libc_fprintf",
        None,
        &["foo", "bar"],
        0,
        false
    );

    compile_obj!(
        libc_fprintf_opt,
        libc_fprintf,
        Some("opt"),
        &["foo", "bar"],
        0,
        false
    );

    compile_obj!(
        main_reachable_no_return,
        main_reachable_no_return,
        None,
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_obj!(
        main_reachable_no_return_opt,
        main_reachable_no_return,
        Some("opt"),
        &[],
        5, /* SIGTRAP */
        false
    );

    compile_obj!(main_assert, "main_assert", None, &["42"], 42, false);

    compile_obj!(
        main_assert_opt,
        main_assert,
        Some("opt"),
        &["42"],
        42,
        false
    );

    compile_obj!(
        main_int_ptr_casts,
        main_int_ptr_casts,
        None,
        &["42"],
        2,
        false
    );

    compile_obj!(
        main_int_ptr_casts_opt,
        main_int_ptr_casts,
        Some("opt"),
        &["42"],
        2,
        false
    );

    compile_obj!(atomic_add_sub, "atomic_add_sub", None, &[], 4, false);

    compile_obj!(
        atomic_add_sub_opt,
        atomic_add_sub,
        Some("opt"),
        &[],
        4,
        false
    );

    compile_obj!(atomic_or, "atomic_or", None, &[], 127, false);

    // TODO: Error in Linear Scan
    // compile_obj!(atomic_or_opt, "atomic_or", Some("opt"), &[], 127, false);
    //
    compile_obj!(atomic_and, "atomic_and", None, &[], 128, false);

    // TODO: Errand in Linear Scan
    // compile_obj!(atomic_and_opt, "atomic_and", Some("opt"), &[], 128, false);

    compile_obj!(main_array_odd, "main_array_odd", None, &[], 0, false);

    compile_obj!(
        main_array_odd_opt,
        main_array_odd,
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(
        main_ptr_constants,
        "main_ptr_constants",
        None,
        &[],
        0,
        false
    );

    compile_obj!(
        main_ptr_constants_opt,
        main_ptr_constants,
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(main_callbacks_0, "main_callbacks", None, &[], 4, false);

    compile_obj!(
        main_callbacks_opt_0,
        main_callbacks,
        Some("opt"),
        &[],
        4,
        false
    );

    compile_obj!(main_callbacks_1, "main_callbacks", None, &["foo"], 9, false);

    compile_obj!(
        main_callbacks_opt_1,
        main_callbacks,
        Some("opt"),
        &["foo"],
        9,
        false
    );

    compile_obj!(main_128_byte_reg, "main_128_byte_reg", None, &[], 66, false);

    // TODO: Requires support for aggregated constants in parser
    // compile_obj!(main_128_byte_reg_opt, "main_128_byte_reg", Some("opt"), &[], 66, false);

    // XXX: Disable duffs device due to irreducable control flow
    // compile_obj!(duffs_device, "duffs_device", None, &[], 0, false);
    // compile_obj!(duffs_device_opt, "duffs_device", Some("opt"), &[], 0, false);

    compile_obj!(
        intrinsic_memset,
        intrinsic_memset,
        None,
        &["foo"],
        10,
        false
    );

    compile_obj!(
        intrinsic_memset_opt,
        intrinsic_memset,
        Some("opt"),
        &["foo"],
        10,
        false
    );

    compile_obj!(atomic_fn, "atomic_fn", None, &["foo"], 0, false);

    compile_obj!(atomic_f_opt, "atomic_fn", Some("opt"), &["foo"], 0, false);

    compile_obj!(atomic_fence, "atomic_fence", None, &["foo"], 0, false);

    compile_obj!(
        atomic_fence_opt,
        atomic_fence,
        Some("opt"),
        &["foo"],
        0,
        false
    );

    compile_obj!(
        main_large_intermediate,
        main_large_intermediate,
        None::<&str>,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        main_large_intermediate_opt,
        main_large_intermediate,
        Some("opt"),
        &["foo"],
        0,
        false
    );

    compile_obj!(
        jitty_struct_thread,
        jitty_struct_thread,
        None::<&str>,
        &["foo"],
        0,
        false
    );

    compile_obj!(
        jitty_struct_thread_opt,
        jitty_struct_thread,
        Some("opt"),
        &["foo"],
        0,
        false
    );

    compile_obj!(
        main_rev_for_loop,
        main_rev_for_loop,
        None::<&str>,
        &["1", "2", "3"],
        4,
        false
    );

    compile_obj!(
        main_rev_for_loop_opt,
        main_rev_for_loop,
        Some("opt"),
        &["1", "2", "3"],
        4,
        false
    );

    compile_obj!(
        main_nested_call,
        main_nested_call,
        None::<&str>,
        &[],
        5,
        false
    );

    compile_obj!(
        main_nested_call_opt,
        main_nested_call,
        Some("opt"),
        &[],
        5,
        false
    );

    compile_obj!(
        jitty_proc_fs_lookup,
        jitty_proc_fs_lookup,
        None::<&str>,
        &[],
        0,
        false
    );

    compile_obj!(
        jitty_proc_fs_lookup_opt,
        jitty_proc_fs_lookup,
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(
        jitty_net_ipv6_generate_flow_label,
        jitty_net_ipv6_generate_flow_label,
        None::<&str>,
        &[],
        0,
        false
    );

    compile_obj!(
        jitty_net_ipv6_generate_flow_label_opt,
        jitty_net_ipv6_generate_flow_label,
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_returnaddress,
        intrinsic_returnaddress,
        None::<&str>,
        &[],
        0,
        false
    );

    compile_obj!(
        intrinsic_returnaddress_opt,
        intrinsic_returnaddress,
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(intrinsic_clz, "intrinsic_clz", None::<&str>, &[], 0, false);

    compile_obj!(
        intrinsic_clz_opt,
        "intrinsic_clz",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(intrinsic_ffs, "intrinsic_ffs", None::<&str>, &[], 0, false);

    compile_obj!(
        intrinsic_ffs_opt,
        "intrinsic_ffs",
        Some("opt"),
        &[],
        0,
        false
    );

    compile_obj!(
        tacle_adpcm_dec,
        tacle_adpcm_dec,
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_adpcm_enc,
        tacle_adpcm_enc,
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_ammunition,
        tacle_ammunition,
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(tacle_anagram, "tacle_anagram", None::<&str>, &[], 0, false);
    compile_obj!(
        tacle_cjpeg_transupp,
        tacle_cjpeg_transupp,
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_g723_enc,
        "tacle_g723_enc",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(tacle_gsm_enc, "tacle_gsm_enc", None::<&str>, &[], 0, false);
    compile_obj!(tacle_gsm_dec, "tacle_gsm_dec", None::<&str>, &[], 0, false);
    compile_obj!(
        tacle_cjpeg_wrbmp,
        tacle_cjpeg_wrbmp,
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_dijkstra,
        "tacle_dijkstra",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_huff_dec,
        "tacle_huff_dec",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_huff_enc,
        "tacle_huff_enc",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_petrinet,
        "tacle_petrinet",
        None::<&str>,
        &[],
        0,
        false
    );
    compile_obj!(
        tacle_statemate,
        tacle_statemate,
        None::<&str>,
        &[],
        0,
        false
    );

    // TODO: todo!() in lowering pass of llvm-ir-compiler
    // compile_obj!(tacle_h264_dec, "tacle_h264_dec", None::<&str>, &[], 0, false);
    // compile_obj!(tacle_ndes, "tacle_ndes", None::<&str>, &[], 0, false);
    // compile_obj!(tacle_rijndael_dec, "tacle_rijndael_dec", None::<&str>, &[], 0, false);
    // compile_obj!(tacle_rijndael_enc, "tacle_rijndael_enc", None::<&str>, &[], 0, false);

    // TODO: Error in Linear Scan
    // compile_obj!(tacle_mpeg2, "tacle_mpeg2", None::<&str>, &[], 0, false);

    // TODO: llvm-ir-parser fails
    // compile_obj!(tacle_audiobeam, "tacle_audiobeam", None::<&str>, &[], 0, false);
    // compile_obj!(tacle_epic, "tacle_epic", None::<&str>, &[], 0, false);
    // compile_obj!(tacle_fmref, "tacle_fmref", None::<&str>, &[], 0, false);
    // compile_obj!(tacle_susan, "tacle_susan", None::<&str>, &[], 0, false);

    mod spectrev1_mitigation {
        compile_obj!(main_return_42, "main_return_42", None, &[], 42, true);

        compile_obj!(
            main_return_42_opt,
            "main_return_42",
            Some("opt"),
            &[],
            42,
            true
        );

        compile_obj!(main_for_loop, "main_for_loop", None, &[], 8, true);

        compile_obj!(
            main_for_loop_opt,
            "main_for_loop",
            Some("opt"),
            &[],
            8,
            true
        );

        compile_obj!(main_if_else_0, "main_if_else", None, &[], 1, true);

        compile_obj!(
            main_if_else_opt_0,
            "main_if_else",
            Some("opt"),
            &[],
            1,
            true
        );

        compile_obj!(main_if_else_1, "main_if_else", None, &["foo"], 2, true);

        compile_obj!(
            main_if_else_opt_1,
            "main_if_else",
            Some("opt"),
            &["foo"],
            2,
            true
        );

        compile_obj!(
            main_if_else_2,
            "main_if_else",
            None,
            &["foo", "bar"],
            2,
            true
        );

        compile_obj!(
            main_if_else_opt_2,
            "main_if_else",
            Some("opt"),
            &["foo", "bar"],
            2,
            true
        );

        compile_obj!(main_switch_0, "main_switch", None, &[], 42, true);

        compile_obj!(main_switch_opt_0, "main_switch", Some("opt"), &[], 42, true);

        compile_obj!(main_switch_1, "main_switch", None, &["foo"], 64, true);

        compile_obj!(
            main_switch_opt_1,
            "main_switch",
            Some("opt"),
            &["foo"],
            64,
            true
        );

        compile_obj!(main_call, "main_call", None, &[], 3, true);

        compile_obj!(main_call_opt, "main_call", Some("opt"), &[], 3, true);

        compile_obj!(main_return_argc_0, "main_return_argc", None, &[], 1, true);

        compile_obj!(
            main_return_argc_opt_0,
            "main_return_argc",
            Some("opt"),
            &[],
            1,
            true
        );

        compile_obj!(
            main_return_argc_1,
            "main_return_argc",
            None,
            &["foo", "bar"],
            3,
            true
        );

        compile_obj!(
            main_return_argc_opt_1,
            "main_return_argc",
            Some("opt"),
            &["foo", "bar"],
            3,
            true
        );

        compile_obj!(main_add, "main_add", None, &["foo", "bar"], 6, true);

        compile_obj!(
            main_add_opt,
            "main_add",
            Some("opt"),
            &["foo", "bar"],
            6,
            true
        );

        compile_obj!(main_sub, "main_sub", None, &["foo", "bar"], 78, true);

        compile_obj!(
            main_sub_opt,
            "main_sub",
            Some("opt"),
            &["foo", "bar"],
            78,
            true
        );

        compile_obj!(main_mul, "main_mul", None, &["foo", "bar"], 189, true);

        compile_obj!(
            main_mul_opt,
            "main_mul",
            Some("opt"),
            &["foo", "bar"],
            189,
            true
        );

        compile_obj!(main_or, "main_or", None, &["foo"], 11, true);

        compile_obj!(main_or_opt, "main_or", Some("opt"), &["foo"], 11, true);

        compile_obj!(main_xor, "main_xor", None, &["foo"], 11, true);

        compile_obj!(main_xor_opt, "main_xor", Some("opt"), &["foo"], 11, true);

        compile_obj!(main_array, "main_array", None, &["foo"], 3, true);

        compile_obj!(main_array_opt, "main_array", Some("opt"), &["foo"], 3, true);

        compile_obj!(main_array_2d, "main_array_2d", None, &[], 0, true);

        compile_obj!(
            main_array_2d_opt,
            "main_array_2d",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(main_struct, "main_struct", None, &["foo"], 74, true);

        compile_obj!(
            main_struct_opt,
            "main_struct",
            Some("opt"),
            &["foo"],
            74,
            true
        );

        compile_obj!(main_trunc, "main_trunc", None, &["foo"], 0xc2, true);

        compile_obj!(
            main_trunc_opt,
            "main_trunc",
            Some("opt"),
            &["foo"],
            0xc2,
            true
        );

        compile_obj!(main_phi, "main_phi", None, &["c", "c"], 0, true);

        compile_obj!(main_phi_opt, "main_phi", Some("opt"), &["c", "c"], 0, true);

        compile_obj!(main_fibonacci, "main_fibonacci", None, &["foo"], 55, true);

        compile_obj!(
            main_fibonacci_opt,
            "main_fibonacci",
            Some("opt"),
            &["foo"],
            55,
            true
        );

        compile_obj!(main_global_var, "main_global_var", None, &["foo"], 42, true);

        compile_obj!(
            main_global_var_opt,
            "main_global_var",
            Some("opt"),
            &["foo"],
            42,
            true
        );

        compile_obj!(
            main_global_var_array,
            "main_global_var_array",
            None,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_global_var_array_opt,
            "main_global_var_array",
            Some("opt"),
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_global_var_struct,
            "main_global_var_struct",
            None,
            &["foo"],
            6,
            true
        );

        compile_obj!(
            main_global_var_struct_opt,
            "main_global_var_struct",
            Some("opt"),
            &["foo"],
            6,
            true
        );

        compile_obj!(main_fn_ptr, "main_fn_ptr", None, &["foo"], 42, true);

        compile_obj!(
            main_fn_ptr_opt,
            "main_fn_ptr",
            Some("opt"),
            &["foo"],
            42,
            true
        );

        compile_obj!(
            intrinsic_memcpy,
            "intrinsic_memcpy",
            None,
            &["foo"],
            55,
            true
        );

        compile_obj!(
            intrinsic_memcpy_opt,
            "intrinsic_memcpy",
            Some("opt"),
            &["foo"],
            55,
            true
        );

        compile_obj!(
            bubble_sort_generic,
            "bubble_sort_generic",
            None,
            &["foo"],
            3,
            true
        );

        compile_obj!(
            bubble_sort_generic_opt,
            "bubble_sort_generic",
            Some("opt"),
            &["foo"],
            3,
            true
        );

        compile_obj!(main_strlen, "main_strlen", None, &["foo"], 3, true);

        compile_obj!(
            main_strlen_opt,
            "main_strlen",
            Some("opt"),
            &["foo"],
            3,
            true
        );

        compile_obj!(
            main_strlen_extended,
            "main_strlen_extended",
            None,
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_obj!(
            main_strlen_extended_opt,
            "main_strlen_extended",
            Some("opt"),
            &["foo", "bar", "baz"],
            9,
            true
        );

        compile_obj!(main_strcmp_0, "main_strcmp", None, &[], 254, true);

        compile_obj!(
            main_strcmp_0_opt,
            "main_strcmp",
            Some("opt"),
            &[],
            254,
            true
        );

        compile_obj!(
            main_strcmp_1,
            "main_strcmp",
            None,
            &["123", "321"],
            255,
            true
        );

        compile_obj!(
            main_strcmp_1_opt,
            "main_strcmp",
            Some("opt"),
            &["123", "321"],
            255,
            true
        );

        compile_obj!(main_strcmp_2, "main_strcmp", None, &["321", "123"], 1, true);

        compile_obj!(
            main_strcmp_2_opt,
            "main_strcmp",
            Some("opt"),
            &["321", "123"],
            1,
            true
        );

        compile_obj!(main_strcmp_3, "main_strcmp", None, &["123", "123"], 0, true);

        compile_obj!(
            main_strcmp_3_opt,
            "main_strcmp",
            Some("opt"),
            &["123", "123"],
            0,
            true
        );

        compile_obj!(atoi_0, "atoi", None, &["0"], 0, true);

        compile_obj!(atoi_0_opt, "atoi", Some("opt"), &["0"], 0, true);

        compile_obj!(atoi_1, "atoi", None, &["42"], 42, true);

        compile_obj!(atoi_1_opt, "atoi", Some("opt"), &["42"], 42, true);

        compile_obj!(atoi_2, "atoi", None, &["-2"], 254, true);

        compile_obj!(atoi_2_opt, "atoi", Some("opt"), &["-2"], 254, true);

        compile_obj!(main_div, "main_div", None, &["1", "2", "3",], 8, true);

        compile_obj!(
            main_div_opt,
            "main_div",
            Some("opt"),
            &["1", "2", "3",],
            8,
            true
        );

        compile_obj!(jitty_spinlock, "jitty_spinlock", None, &[], 156, true);

        compile_obj!(
            jitty_spinlock_opt,
            "jitty_spinlock",
            Some("opt"),
            &[],
            156,
            true
        );

        compile_obj!(main_spilling, "main_spilling", None, &[], 120, true);

        compile_obj!(
            parameter_on_stack,
            "parameter_on_stack",
            None,
            &[],
            36,
            true
        );

        compile_obj!(
            parameter_on_stack_opt,
            "parameter_on_stack",
            Some("opt"),
            &[],
            36,
            true
        );

        compile_obj!(var_args, "var_args", None, &[], 36, true);

        // TODO: Error in Linear Scan
        // compile_obj!(var_args_opt, "var_args", Some("opt"), &[], 36, true);

        compile_obj!(jitty_ticketlock, "jitty_ticketlock", None, &[], 156, true);

        compile_obj!(
            jitty_ticketlock_opt,
            "jitty_ticketlock",
            Some("opt"),
            &[],
            156,
            true
        );

        compile_obj!(
            var_args_stack_alignment,
            "var_args_stack_alignment",
            None,
            &[],
            0,
            true
        );

        compile_obj!(
            var_args_stack_alignment_opt,
            "var_args_stack_alignment",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(libc_printf, "libc_printf", None, &[], 31, true);

        compile_obj!(libc_printf_opt, "libc_printf", Some("opt"), &[], 31, true);

        compile_obj!(
            list,
            "list",
            None,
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
            Some("opt"),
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

        compile_obj!(jitty_printf, "jitty_printf", None, &[], 0, true);

        // TODO: Requires support for additional attributes in parser
        // compile_obj!(jitty_printf_opt, "jitty_printf", Some("opt"), &[], 0, true);

        compile_obj!(libc_fprintf, "libc_fprintf", None, &["foo", "bar"], 0, true);

        compile_obj!(
            libc_fprintf_opt,
            "libc_fprintf",
            Some("opt"),
            &["foo", "bar"],
            0,
            true
        );

        compile_obj!(
            main_reachable_no_return,
            "main_reachable_no_return",
            None,
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_obj!(
            main_reachable_no_return_opt,
            "main_reachable_no_return",
            Some("opt"),
            &[],
            5, /* SIGTRAP */
            true
        );

        compile_obj!(main_assert, "main_assert", None, &["42"], 42, true);

        compile_obj!(
            main_assert_opt,
            "main_assert",
            Some("opt"),
            &["42"],
            42,
            true
        );

        compile_obj!(
            main_int_ptr_casts,
            "main_int_ptr_casts",
            None,
            &["42"],
            2,
            true
        );

        compile_obj!(
            main_int_ptr_casts_opt,
            "main_int_ptr_casts",
            Some("opt"),
            &["42"],
            2,
            true
        );

        compile_obj!(atomic_add_sub, "atomic_add_sub", None, &[], 4, true);

        compile_obj!(
            atomic_add_sub_opt,
            "atomic_add_sub",
            Some("opt"),
            &[],
            4,
            true
        );

        compile_obj!(atomic_or, "atomic_or", None, &[], 127, true);

        // TODO: Error in Linear Scan
        // compile_obj!(atomic_or_opt, "atomic_or", Some("opt"), &[], 127, true);
        //
        compile_obj!(atomic_and, "atomic_and", None, &[], 128, true);

        // TODO: Errand in Linear Scan
        // compile_obj!(atomic_and_opt, "atomic_and", Some("opt"), &[], 128, true);

        compile_obj!(main_array_odd, "main_array_odd", None, &[], 0, true);

        compile_obj!(
            main_array_odd_opt,
            "main_array_odd",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(main_ptr_constants, "main_ptr_constants", None, &[], 0, true);

        compile_obj!(
            main_ptr_constants_opt,
            "main_ptr_constants",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(main_callbacks_0, "main_callbacks", None, &[], 4, true);

        compile_obj!(
            main_callbacks_opt_0,
            "main_callbacks",
            Some("opt"),
            &[],
            4,
            true
        );

        compile_obj!(main_callbacks_1, "main_callbacks", None, &["foo"], 9, true);

        compile_obj!(
            main_callbacks_opt_1,
            "main_callbacks",
            Some("opt"),
            &["foo"],
            9,
            true
        );

        compile_obj!(main_128_byte_reg, "main_128_byte_reg", None, &[], 66, true);

        // TODO: Requires support for aggregated constants in parser
        // compile_obj!(main_128_byte_reg_opt, "main_128_byte_reg", Some("opt"), &[], 66, true);

        // XXX: Disable duffs device due to irreducable control flow
        // compile_obj!(duffs_device, "duffs_device", None, &[], 0, true);
        // compile_obj!(duffs_device_opt, "duffs_device", Some("opt"), &[], 0, true);

        compile_obj!(
            intrinsic_memset,
            "intrinsic_memset",
            None,
            &["foo"],
            10,
            true
        );

        compile_obj!(
            intrinsic_memset_opt,
            "intrinsic_memset",
            Some("opt"),
            &["foo"],
            10,
            true
        );

        compile_obj!(atomic_fn, "atomic_fn", None, &["foo"], 0, true);

        compile_obj!(atomic_f_opt, "atomic_fn", Some("opt"), &["foo"], 0, true);

        compile_obj!(atomic_fence, "atomic_fence", None, &["foo"], 0, true);

        compile_obj!(
            atomic_fence_opt,
            "atomic_fence",
            Some("opt"),
            &["foo"],
            0,
            true
        );

        compile_obj!(
            main_large_intermediate,
            "main_large_intermediate",
            None::<&str>,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            main_large_intermediate_opt,
            "main_large_intermediate",
            Some("opt"),
            &["foo"],
            0,
            true
        );

        compile_obj!(
            jitty_struct_thread,
            "jitty_struct_thread",
            None::<&str>,
            &["foo"],
            0,
            true
        );

        compile_obj!(
            jitty_struct_thread_opt,
            "jitty_struct_thread",
            Some("opt"),
            &["foo"],
            0,
            true
        );

        compile_obj!(
            main_rev_for_loop,
            "main_rev_for_loop",
            None::<&str>,
            &["1", "2", "3"],
            4,
            true
        );

        compile_obj!(
            main_rev_for_loop_opt,
            "main_rev_for_loop",
            Some("opt"),
            &["1", "2", "3"],
            4,
            true
        );

        compile_obj!(
            main_nested_call,
            "main_nested_call",
            None::<&str>,
            &[],
            5,
            true
        );

        compile_obj!(
            main_nested_call_opt,
            "main_nested_call",
            Some("opt"),
            &[],
            5,
            true
        );

        compile_obj!(
            jitty_proc_fs_lookup,
            "jitty_proc_fs_lookup",
            None::<&str>,
            &[],
            0,
            true
        );

        compile_obj!(
            jitty_proc_fs_lookup_opt,
            "jitty_proc_fs_lookup",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(
            jitty_net_ipv6_generate_flow_label,
            "jitty_net_ipv6_generate_flow_label",
            None::<&str>,
            &[],
            0,
            true
        );

        compile_obj!(
            jitty_net_ipv6_generate_flow_label_opt,
            "jitty_net_ipv6_generate_flow_label",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_returnaddress,
            "intrinsic_returnaddress",
            None::<&str>,
            &[],
            0,
            true
        );

        compile_obj!(
            intrinsic_returnaddress_opt,
            "intrinsic_returnaddress",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(intrinsic_clz, "intrinsic_clz", None::<&str>, &[], 0, true);

        compile_obj!(
            intrinsic_clz_opt,
            "intrinsic_clz",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(intrinsic_ffs, "intrinsic_ffs", None::<&str>, &[], 0, true);

        compile_obj!(
            intrinsic_ffs_opt,
            "intrinsic_ffs",
            Some("opt"),
            &[],
            0,
            true
        );

        compile_obj!(
            tacle_adpcm_dec,
            "tacle_adpcm_dec",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_adpcm_enc,
            "tacle_adpcm_enc",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_obj!(
            tacle_ammunition,
            "tacle_ammunition",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_obj!(tacle_anagram, "tacle_anagram", None::<&str>, &[], 0, true);
        compile_obj!(
            tacle_cjpeg_transupp,
            "tacle_cjpeg_transupp",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_obj!(tacle_g723_enc, "tacle_g723_enc", None::<&str>, &[], 0, true);
        compile_obj!(tacle_gsm_enc, "tacle_gsm_enc", None::<&str>, &[], 0, true);
        compile_obj!(tacle_gsm_dec, "tacle_gsm_dec", None::<&str>, &[], 0, true);
        compile_obj!(
            tacle_cjpeg_wrbmp,
            "tacle_cjpeg_wrbmp",
            None::<&str>,
            &[],
            0,
            true
        );
        compile_obj!(tacle_dijkstra, "tacle_dijkstra", None::<&str>, &[], 0, true);
        compile_obj!(tacle_huff_dec, "tacle_huff_dec", None::<&str>, &[], 0, true);
        compile_obj!(tacle_huff_enc, "tacle_huff_enc", None::<&str>, &[], 0, true);
        compile_obj!(tacle_petrinet, "tacle_petrinet", None::<&str>, &[], 0, true);
        compile_obj!(
            tacle_statemate,
            "tacle_statemate",
            None::<&str>,
            &[],
            0,
            true
        );

        // TODO: todo!() in lowering pass of llvm-ir-compiler
        // compile_obj!(tacle_h264_dec, "tacle_h264_dec", None::<&str>, &[], 0, true);
        // compile_obj!(tacle_ndes, "tacle_ndes", None::<&str>, &[], 0, true);
        // compile_obj!(tacle_rijndael_dec, "tacle_rijndael_dec", None::<&str>, &[], 0, true);
        // compile_obj!(tacle_rijndael_enc, "tacle_rijndael_enc", None::<&str>, &[], 0, true);

        // TODO: Error in Linear Scan
        // compile_obj!(tacle_mpeg2, "tacle_mpeg2", None::<&str>, &[], 0, true);

        // TODO: llvm-ir-parser fails
        // compile_obj!(tacle_audiobeam, "tacle_audiobeam", None::<&str>, &[], 0, true);
        // compile_obj!(tacle_epic, "tacle_epic", None::<&str>, &[], 0, true);
        // compile_obj!(tacle_fmref, "tacle_fmref", None::<&str>, &[], 0, true);
        // compile_obj!(tacle_susan, "tacle_susan", None::<&str>, &[], 0, true);
    }
}
