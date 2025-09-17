#![feature(c_size_t)]

use std::path;
use std::process;
use std::process::ExitCode;

use llvm_ir_jit::compiler::compiler::Compiler;
use llvm_ir_jit::compiler::compiler::CompilerConfiguration;
use llvm_ir_jit::jit;
use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

use clap::Parser;

#[allow(dead_code)]
const STACK_SIZE: usize = 16 * 1024 * 1024;

/// LLVM IR Parser on command-line.
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    /// Print additional debugging information of compilation.
    #[clap(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Produce debugging information.
    #[clap(short = 'g', value_parser)]
    debugging: bool,

    /// Compile source file, but do not assemble (must not be combinded with -c).
    #[clap(short = 'S', value_parser)]
    asm: bool,

    /// Compile or assemble source file, but do not link (must not be combinded with -S).
    #[clap(short = 'c', value_parser)]
    obj: bool,

    /// Place the primary output in file FILE.
    #[clap(short = 'o', value_parser, value_name = "FILE")]
    output: Option<String>,

    #[clap(flatten)]
    machine_options: MachineOptions,

    #[clap(flatten)]
    optimization_options: OptimizationOptions,

    #[clap(flatten)]
    jit_options: JITOptions,

    /// Bitcode name to operate on.
    #[clap(value_parser)]
    file: String,

    /// Command line arguments passed to JIT
    #[clap(value_parser, value_name = "ARGS")]
    args: Vec<String>,
}

/// Machine-specific options
#[derive(Parser, Debug)]
struct MachineOptions {
    /// Mitigate SpectreV1 CPU bug(s).
    #[clap(
        long = "mspectrev1-mitigation",
        value_parser,
        value_name = "spectrev1-mitigation"
    )]
    spectrev1_mitigation: bool,
}

/// Optimization options
#[derive(Parser, Debug)]
struct OptimizationOptions {
    /// Devirtualize indirect calls.
    #[clap(long = "fstatic-call", value_parser, value_name = "static-call")]
    static_call: bool,
}

/// JIT-related options
#[derive(Parser, Debug)]
struct JITOptions {
    /// Enable interpreter-only mode.
    #[clap(
        long = "jinterpreter-only",
        value_parser,
        value_name = "interpreter-only"
    )]
    interpreter_only: bool,
}

fn main() -> process::ExitCode {
    // Process command line arguments
    let mut cli = Cli::parse();

    // Initialize environment logger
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

    // Read bitcode file
    let file = path::Path::new(&cli.file);
    let bitcode = match std::fs::read(file) {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to read bitcode file: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    // Create bitcode reader
    let bitreader = BitReader::new(&bitcode[..]);

    // Create compiler configuartion
    let mut compiler_config = CompilerConfiguration::default();

    // Enable passed passes
    compiler_config.spectrev1_mitigation = cli.machine_options.spectrev1_mitigation;
    compiler_config.static_call = cli.optimization_options.static_call;
    compiler_config.interpreter_only = cli.jit_options.interpreter_only;

    // Create bitcode abstraction
    let ignore_metadata = !cli.debugging;
    let mut bitcode_reader = BitcodeReader::new(bitreader, ignore_metadata);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return process::ExitCode::FAILURE;
        }
    };
    // Prepare arguments
    let mut args = std::vec![cli.file.clone()];
    args.extend_from_slice(&cli.args[..]);

    // Compile source file, but do not assemble
    if cli.asm {
        let file = match cli.output.take() {
            Some(file) => file,
            None => {
                let mut file = cli.file.clone();
                file.push_str(".S");
                file
            }
        };
        let file = match std::fs::File::options()
            .write(true)
            .create(true)
            .open(file.as_str())
        {
            Ok(file) => file,
            Err(error) => {
                log::error!("Unable to open {}: {}", file, error);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };

        match Compiler::asm(bitcode, file, &compiler_config) {
            Ok(_) => {
                return process::ExitCode::from(ExitCode::SUCCESS);
            }
            Err(err) => {
                log::error!("Unable to perform dry run: {}", err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        }
    };

    // Compile or assemble source file, but do not link
    if cli.obj {
        let file = match cli.output.take() {
            Some(file) => file,
            None => {
                let mut file = cli.file.clone();
                file.push_str(".o");
                file
            }
        };
        let file = match std::fs::File::options()
            .write(true)
            .create(true)
            .open(file.as_str())
        {
            Ok(file) => file,
            Err(error) => {
                log::error!("Unable to open {}: {}", file, error);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };

        match Compiler::obj(bitcode, file, &compiler_config) {
            Ok(_) => {
                return process::ExitCode::from(ExitCode::SUCCESS);
            }
            Err(err) => {
                log::error!("Unable to perform dry run: {}", err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        }
    };

    // Run JIT compiler
    match jit::jit::userspace::execute(bitcode, &args[..], &compiler_config) {
        Ok(exit_code) => ExitCode::from(exit_code as u8),
        Err(error) => {
            eprintln!("Unable to run JIT compiler: {}", error);
            return process::ExitCode::FAILURE;
        }
    }
}
