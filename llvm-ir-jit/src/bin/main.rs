#![feature(c_size_t)]

use std::path;
use std::process;
use std::process::ExitCode;

use llvm_ir_jit::compiler::compiler::Compiler;
use llvm_ir_jit::jit::jit::JIT;
use llvm_ir_jit::jit::user_allocator::DefaultUserspaceAllocator;
use llvm_ir_jit::jit::user_callbacks::UserspaceCallbacks;
use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

use clap::Parser;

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
    #[clap(short = 'g', value_parser, value_name = "ignore-metadata")]
    debugging: bool,

    /// Compile source file, but do not assemble (must not be combinded with -c).
    #[clap(short = 'S', value_parser, value_name = "FILE")]
    asm: Option<String>,

    /// Compile or assemble source file, but do not link (must not be combinded with -S).
    #[clap(short = 'c', value_parser, value_name = "DIR")]
    obj: Option<String>,

    /// Bitcode name to operate on.
    #[clap(value_parser)]
    file: String,

    /// Command line arguments passed to JIT
    #[clap(value_parser, value_name = "ARGS")]
    args: Vec<String>,
}

fn main() -> process::ExitCode {
    // Process command line arguments
    let cli = Cli::parse();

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
    let mut args = std::vec![cli.file];
    args.extend_from_slice(&cli.args[..]);

    // Compile source file, but do not assemble
    if let Some(file) = cli.asm {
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

        match Compiler::asm(bitcode, file) {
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
    if let Some(file) = cli.obj {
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

        match Compiler::obj(bitcode, file) {
            Ok(_) => {
                return process::ExitCode::from(ExitCode::SUCCESS);
            }
            Err(err) => {
                log::error!("Unable to perform dry run: {}", err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        }
    };

    // Prepare JIT compiler
    let allocator = match DefaultUserspaceAllocator::new() {
        Ok(allocator) => allocator,
        Err(error) => {
            eprintln!("Unable to initialize allocator: {}", error);
            return process::ExitCode::FAILURE;
        }
    };
    let compiler = Compiler::new(bitcode);
    let mut jit: JIT<UserspaceCallbacks, DefaultUserspaceAllocator> =
        match JIT::new(compiler, allocator) {
            Ok(jit) => jit,
            Err(error) => {
                eprintln!("Unable to initialize JIT compiler: {}", error);
                return process::ExitCode::FAILURE;
            }
        };

    // Run JIT compiler
    match jit.run(&args[..]) {
        Ok(exit_code) => ExitCode::from(exit_code as u8),
        Err(error) => {
            eprintln!("Unable to run JIT compiler: {}", error);
            return process::ExitCode::FAILURE;
        }
    }
}
