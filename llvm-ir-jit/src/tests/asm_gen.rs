#![cfg(test)]

extern crate std;

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io;
use std::io::BufRead;
use std::path;
use std::path::Path;
use std::process::Command;
use std::string::String;
use std::sync::{Condvar, Mutex};
use std::{fs, thread};

use crate::jit::JITCompiler;
use crate::passes::analysis::cfg::CFGPass;
use crate::passes::analysis::dfs::DFSPass;
use crate::passes::analysis::dom::DomTreePass;
use crate::passes::analysis::lifetime::LifetimePass;
use crate::passes::analysis::loops::LoopsPass;
use crate::passes::manager::PassManager;
use crate::passes::transformations::asm_gen::AsmGenPass;
use crate::passes::transformations::intrinsics::IntrinsicPass;
use crate::passes::transformations::linear_scan::LinearScanPass;
use crate::passes::transformations::lowering::LoweringPass;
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
    pub fn new<F: FnOnce() -> bool + Send + Sync + 'static>(function: F, output: OsString) -> Self {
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

struct WriteAdapter<T: std::io::Write>(T);

impl<T: std::io::Write> core::fmt::Write for WriteAdapter<T> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        write!(self.0, "{}", s).expect("Unable to write to output");
        Ok(())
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

macro_rules! compile_and_execute {
    ($fn_name:ident, $test_name:ident, $version:expr, $args:expr, $exit_value:expr, $symbol_map:expr) => {
        #[test]
        fn $fn_name() {
            // Prepare (optional) logging
            common::init();

            // Get suffix based on version(dbg/opt/...)
            let suffix = match $version {
                Some(suffix) => std::format!("-{}", suffix),
                None => String::new(),
            };

            // Compile assembly file
            let output = OsString::from(std::format!(
                "./test_outputs/{}{}.elf",
                stringify!($test_name),
                suffix
            ));
            let function = move || {
                let input_bc_str =
                    std::format!("./test_inputs/{}/test{}.bc", stringify!($test_name), suffix);
                let input_bc_path = Path::new(input_bc_str.as_str());

                let output_asm_str =
                    std::format!("./test_outputs/{}{}.S", stringify!($test_name), suffix);
                let output_asm_path = Path::new(output_asm_str.as_str());

                let output_elf_str =
                    std::format!("./test_outputs/{}{}.elf", stringify!($test_name), suffix);
                let output_elf_path = Path::new(output_elf_str.as_str());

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
                let mut bitcode_reader = BitcodeReader::new(bit_reader, true);
                let bitcode = bitcode_reader.parse();
                assert!(bitcode.is_ok());
                let bitcode = bitcode.expect("Unable to process bitcode");

                // Open output file
                log::info!("{}: Open output file", stringify!($fn_name));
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

                // Create JIT
                log::info!("{}: Prepare JITCompiler instance", stringify!($fn_name));
                let mut jit = JITCompiler::new(bitcode);

                // Register passes
                let mut pass_manager = PassManager::new();

                let lowering_pass = LoweringPass::new();
                pass_manager.register_pass(lowering_pass);

                let cfg_pass = CFGPass::new();
                pass_manager.register_pass(cfg_pass);

                let dfs_pass = DFSPass::new();
                pass_manager.register_pass(dfs_pass);

                let dom_pass = DomTreePass::new();
                pass_manager.register_pass(dom_pass);

                let loop_pass = LoopsPass::new();
                pass_manager.register_pass(loop_pass);

                let lifetime_pass = LifetimePass::new();
                pass_manager.register_pass(lifetime_pass);

                let linear_scan = LinearScanPass::new();
                pass_manager.register_pass(linear_scan);

                let asm_gen = AsmGenPass::new();
                pass_manager.register_pass(asm_gen);

                let intrinsic_pass = IntrinsicPass::new();
                pass_manager.register_pass(intrinsic_pass);

                // Run passes
                pass_manager
                    .run_passes(&mut jit)
                    .expect("Unable to run JIT");

                // Generate assembly file
                let mut output_writer = WriteAdapter(output);
                jit.dump_asm(&mut output_writer);

                let mut command = Command::new("gcc");
                command.arg(OsString::from(output_asm_str));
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
            let args: &[&str] = $args;
            let output = Command::new(elf)
                .args(args)
                .output()
                .expect("Unable to run command");
            assert!(output.status.code().unwrap() == $exit_value);

            // Compare output
            let input_txt_str = std::format!("./test_inputs/{}/stdout.txt", stringify!($test_name));
            let input_txt_path = Path::new(input_txt_str.as_str());
            let output_txt_str = std::format!("./test_outputs/{}.txt", stringify!($fn_name));
            let output_txt_path = Path::new(output_txt_str.as_str());
            compare_output(output_txt_path, input_txt_path);
        }
    };
}

compile_and_execute!(
    main_return_42,
    main_return_42,
    None::<&str>,
    &[],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_42_dbg,
    main_return_42,
    Some("dbg"),
    &[],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_42_opt,
    main_return_42,
    Some("opt"),
    &[],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_for_loop,
    main_for_loop,
    None::<&str>,
    &[],
    8,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_for_loop_dbg,
    main_for_loop,
    Some("dbg"),
    &[],
    8,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_for_loop_opt,
    main_for_loop,
    Some("opt"),
    &[],
    8,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_0,
    main_if_else,
    None::<&str>,
    &[],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_dbg_0,
    main_if_else,
    Some("dbg"),
    &[],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_opt_0,
    main_if_else,
    Some("opt"),
    &[],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_1,
    main_if_else,
    None::<&str>,
    &["foo"],
    2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_dbg_1,
    main_if_else,
    Some("dbg"),
    &["foo"],
    2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_opt_1,
    main_if_else,
    Some("opt"),
    &["foo"],
    2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_2,
    main_if_else,
    None::<&str>,
    &["foo", "bar"],
    2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_dbg_2,
    main_if_else,
    Some("dbg"),
    &["foo", "bar"],
    2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_if_else_opt_2,
    main_if_else,
    Some("opt"),
    &["foo", "bar"],
    2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_switch_0,
    main_switch,
    None::<&str>,
    &[],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_switch_dbg_0,
    main_switch,
    Some("dbg"),
    &[],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_switch_opt_0,
    main_switch,
    Some("opt"),
    &[],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_switch_1,
    main_switch,
    None::<&str>,
    &["foo"],
    64,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_switch_dbg_1,
    main_switch,
    Some("dbg"),
    &["foo"],
    64,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_switch_opt_1,
    main_switch,
    Some("opt"),
    &["foo"],
    64,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_call,
    main_call,
    None::<&str>,
    &[],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_call_dbg,
    main_call,
    Some("dbg"),
    &[],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_call_opt,
    main_call,
    Some("opt"),
    &[],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_argc_0,
    main_return_argc,
    None::<&str>,
    &[],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_argc_dbg_0,
    main_return_argc,
    Some("dbg"),
    &[],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_argc_opt_0,
    main_return_argc,
    Some("opt"),
    &[],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_argc_1,
    main_return_argc,
    None::<&str>,
    &["foo", "bar"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_argc_dbg_1,
    main_return_argc,
    Some("dbg"),
    &["foo", "bar"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_return_argc_opt_1,
    main_return_argc,
    Some("opt"),
    &["foo", "bar"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_add,
    main_add,
    None::<&str>,
    &["foo", "bar"],
    6,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_add_dbg,
    main_add,
    Some("dbg"),
    &["foo", "bar"],
    6,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_add_opt,
    main_add,
    Some("opt"),
    &["foo", "bar"],
    6,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_sub,
    main_sub,
    None::<&str>,
    &["foo", "bar"],
    78,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_sub_dbg,
    main_sub,
    Some("dbg"),
    &["foo", "bar"],
    78,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_sub_opt,
    main_sub,
    Some("opt"),
    &["foo", "bar"],
    78,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_mul,
    main_mul,
    None::<&str>,
    &["foo", "bar"],
    189,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_mul_dbg,
    main_mul,
    Some("dbg"),
    &["foo", "bar"],
    189,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_mul_opt,
    main_mul,
    Some("opt"),
    &["foo", "bar"],
    189,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_or,
    main_or,
    None::<&str>,
    &["foo"],
    11,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_or_dbg,
    main_or,
    Some("dbg"),
    &["foo"],
    11,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_or_opt,
    main_or,
    Some("opt"),
    &["foo"],
    11,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_xor,
    main_xor,
    None::<&str>,
    &["foo"],
    11,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_xor_dbg,
    main_xor,
    Some("dbg"),
    &["foo"],
    11,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_xor_opt,
    main_xor,
    Some("opt"),
    &["foo"],
    11,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_array,
    main_array,
    None::<&str>,
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_array_dbg,
    main_array,
    Some("dbg"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_array_opt,
    main_array,
    Some("opt"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_struct,
    main_struct,
    None::<&str>,
    &["foo"],
    74,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_struct_dbg,
    main_struct,
    Some("dbg"),
    &["foo"],
    74,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_struct_opt,
    main_struct,
    Some("opt"),
    &["foo"],
    74,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_trunc,
    main_trunc,
    None::<&str>,
    &["foo"],
    0xc2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_trunc_dbg,
    main_trunc,
    Some("dbg"),
    &["foo"],
    0xc2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_trunc_opt,
    main_trunc,
    Some("opt"),
    &["foo"],
    0xc2,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_fibonacci,
    main_fibonacci,
    None::<&str>,
    &["foo"],
    55,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_fibonacci_dbg,
    main_fibonacci,
    Some("dbg"),
    &["foo"],
    55,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_fibonacci_opt,
    main_fibonacci,
    Some("opt"),
    &["foo"],
    55,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var,
    main_global_var,
    None::<&str>,
    &["foo"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_dbg,
    main_global_var,
    Some("dbg"),
    &["foo"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_opt,
    main_global_var,
    Some("opt"),
    &["foo"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_array,
    main_global_var_array,
    None::<&str>,
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_array_dbg,
    main_global_var_array,
    Some("dbg"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_array_opt,
    main_global_var_array,
    Some("opt"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_struct,
    main_global_var_struct,
    None::<&str>,
    &["foo"],
    6,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_struct_dbg,
    main_global_var_struct,
    Some("dbg"),
    &["foo"],
    6,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_global_var_struct_opt,
    main_global_var_struct,
    Some("opt"),
    &["foo"],
    6,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_fn_ptr,
    main_fn_ptr,
    None::<&str>,
    &["foo"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_fn_ptr_dbg,
    main_fn_ptr,
    Some("dbg"),
    &["foo"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_fn_ptr_opt,
    main_fn_ptr,
    Some("opt"),
    &["foo"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    intrinsic_memcpy,
    intrinsic_memcpy,
    None::<&str>,
    &["foo"],
    4,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    intrinsic_memcpy_dbg,
    intrinsic_memcpy,
    Some("dbg"),
    &["foo"],
    4,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    intrinsic_memcpy_opt,
    intrinsic_memcpy,
    Some("opt"),
    &["foo"],
    4,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    bubble_sort_generic,
    bubble_sort_generic,
    None::<&str>,
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    bubble_sort_generic_dbg,
    bubble_sort_generic,
    Some("dbg"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

// TODO: REQUIRES vector instructions
// compile_and_execute!(
//     bubble_sort_generic_opt,
//     bubble_sort_generic,
//     Some("opt"),
//     &["foo"],
//     2,
//     llvm_ir_symbol_map::SymbolMap::new()
// );

compile_and_execute!(
    main_strlen,
    main_strlen,
    None::<&str>,
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strlen_dbg,
    main_strlen,
    Some("dbg"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strlen_opt,
    main_strlen,
    Some("opt"),
    &["foo"],
    3,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strlen_extended,
    main_strlen_extended,
    None::<&str>,
    &["foo", "bar", "baz"],
    9,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strlen_extended_dbg,
    main_strlen_extended,
    Some("dbg"),
    &["foo", "bar", "baz"],
    9,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strlen_extended_opt,
    main_strlen_extended,
    Some("opt"),
    &["foo", "bar", "baz"],
    9,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_0,
    main_strcmp,
    None::<&str>,
    &[],
    254,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_0_dbg,
    main_strcmp,
    Some("dbg"),
    &[],
    254,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_0_opt,
    main_strcmp,
    Some("opt"),
    &[],
    254,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_1,
    main_strcmp,
    None::<&str>,
    &["123", "321"],
    255,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_1_dbg,
    main_strcmp,
    Some("dbg"),
    &["123", "321"],
    255,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_1_opt,
    main_strcmp,
    Some("opt"),
    &["123", "321"],
    255,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_2,
    main_strcmp,
    None::<&str>,
    &["321", "123"],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_2_dbg,
    main_strcmp,
    Some("dbg"),
    &["321", "123"],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_2_opt,
    main_strcmp,
    Some("opt"),
    &["321", "123"],
    1,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_3,
    main_strcmp,
    None::<&str>,
    &["123", "123"],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_3_dbg,
    main_strcmp,
    Some("dbg"),
    &["123", "123"],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_strcmp_3_opt,
    main_strcmp,
    Some("opt"),
    &["123", "123"],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_0,
    atoi,
    None::<&str>,
    &["0"],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_0_dbg,
    atoi,
    Some("dbg"),
    &["0"],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_0_opt,
    atoi,
    Some("opt"),
    &["0"],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_1,
    atoi,
    None::<&str>,
    &["42"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_1_dbg,
    atoi,
    Some("dbg"),
    &["42"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_1_opt,
    atoi,
    Some("opt"),
    &["42"],
    42,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_2,
    atoi,
    None::<&str>,
    &["-2"],
    254,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_2_dbg,
    atoi,
    Some("dbg"),
    &["-2"],
    254,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    atoi_2_opt,
    atoi,
    Some("opt"),
    &["-2"],
    254,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_div,
    main_div,
    None::<&str>,
    &["1", "2", "3",],
    8,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_div_dbg,
    main_div,
    Some("dbg"),
    &["1", "2", "3",],
    8,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_div_opt,
    main_div,
    Some("opt"),
    &["1", "2", "3",],
    8,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    spinlock,
    spinlock,
    None::<&str>,
    &[],
    156,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    spinlock_dbg,
    spinlock,
    Some("dbg"),
    &[],
    156,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    spinlock_opt,
    spinlock,
    Some("opt"),
    &[],
    156,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    main_spilling_0,
    main_spilling_0,
    None::<&str>,
    &[],
    120,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    parameter_on_stack,
    parameter_on_stack,
    None::<&str>,
    &[],
    36,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    parameter_on_stack_dbg,
    parameter_on_stack,
    Some("dbg"),
    &[],
    36,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    parameter_on_stack_opt,
    parameter_on_stack,
    Some("opt"),
    &[],
    36,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    var_args,
    var_args,
    None::<&str>,
    &[],
    36,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    var_args_dbg,
    var_args,
    Some("dbg"),
    &[],
    36,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    var_args_opt,
    var_args,
    Some("opt"),
    &[],
    36,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    ticketlock,
    ticketlock,
    None::<&str>,
    &[],
    156,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    ticketlock_dbg,
    ticketlock,
    Some("dbg"),
    &[],
    156,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    ticketlock_opt,
    ticketlock,
    Some("opt"),
    &[],
    156,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    var_args_stack_alignment,
    var_args_stack_alignment,
    None::<&str>,
    &[],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    var_args_stack_alignment_dbg,
    var_args_stack_alignment,
    Some("dbg"),
    &[],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);

compile_and_execute!(
    var_args_stack_alignment_opt,
    var_args_stack_alignment,
    Some("opt"),
    &[],
    0,
    llvm_ir_symbol_map::SymbolMap::new()
);
