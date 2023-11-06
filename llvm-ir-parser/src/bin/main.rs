use llvm_ir_parser::bitcode::bitcode::DumpIR;
use llvm_ir_parser::parser;
use llvm_ir_parser::resolve::resolver;

use std::io;
use std::io::Write;
use std::path;
use std::process;

use clap::Parser;
use env_logger;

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
    let bitreader = parser::bit_reader::BitReader::new(&bitcode[..]);

    /* Create bitcode abstraction */
    let ignore_metadata = cli.ignore_metadata;
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, ignore_metadata);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return process::ExitCode::FAILURE;
        }
    };
    let mut resolver = resolver::BitcodeResolver::new();
    let bitcode = resolver.resolve_bitcode(bitcode);

    /* Dump LLVM IR code */
    bitcode.dump_ir(&mut StdioWrapper {});
    return process::ExitCode::SUCCESS;
}
