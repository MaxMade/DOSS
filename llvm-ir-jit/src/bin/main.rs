#![feature(c_size_t)]

use std::io;
use std::path;
use std::process;

use std::io::Write;

use llvm_ir_jit::jit::JITCompiler;
use llvm_ir_jit::passes::manager::PassManager;
use llvm_ir_jit::passes::transformations::lowering::LoweringPass;
use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

use clap::Parser;
use env_logger;

#[allow(dead_code)]
const STACK_SIZE: usize = 16 * 1024 * 1024;

/// LLVM IR Parser on command-line.
#[derive(Parser)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    /// Turn debugging information on.
    #[clap(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Ignore metadata.
    #[clap(long, value_parser, value_name = "ignore-metadata")]
    ignore_metadata: bool,

    /// Bitcode name to operate on.
    #[clap(value_parser)]
    file: String,

    /// Command line arguments passed to JIT
    #[clap(value_parser, value_name = "ARGS")]
    args: Vec<String>,
}

/// Wrapper for `std::io::Stdout` to implement `core::fmt::write`.
struct StdioWrapper {}
impl core::fmt::Write for StdioWrapper {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let mut stdout = io::stdout();
        match stdout.write(s.as_bytes()) {
            Ok(_) => Ok(()),
            Err(error) => panic!("Unable to write to stdout: {}", error),
        }
    }
}

fn main() -> process::ExitCode {
    /* Process command line arguments */
    let cli = Cli::parse();

    /* Initialize environment logger */
    let verbose = cli.verbose;
    let mut builder = env_logger::Builder::from_default_env();
    if verbose == 0 {
        builder.init();
    } else if verbose == 1 {
        builder.filter(None, log::LevelFilter::Info).init();
    } else if verbose == 2 {
        builder.filter(None, log::LevelFilter::Debug).init();
    } else {
        builder.filter(None, log::LevelFilter::Trace).init();
    }

    /* Read bitcode file */
    let file = path::Path::new(&cli.file);
    let bitcode = match std::fs::read(file) {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to read bitcode file: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    /* Create bitcode reader */
    let bitreader = BitReader::new(&bitcode[..]);

    /* Create bitcode abstraction */
    let ignore_metadata = cli.ignore_metadata;
    let mut bitcode_reader = BitcodeReader::new(bitreader, ignore_metadata);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    /* Prepare pass manager */
    let mut pass_manager = PassManager::new();
    let lowering_pass = LoweringPass::new();
    pass_manager.register_pass(lowering_pass);

    /* Prepare JIT */
    let mut jit = JITCompiler::new(bitcode);

    /* Prepare arguments */
    let mut args = std::vec![String::from("test")];
    args.extend_from_slice(&cli.args[..]);

    /* Run passes */
    if let Err(error) = pass_manager.run_passes(&mut jit) {
        eprintln!("Pass failed: {}", error);
        return process::ExitCode::FAILURE;
    }

    /* TODO: Start JIT */

    let exit_value = process::ExitCode::SUCCESS;
    process::ExitCode::from(exit_value)
}
