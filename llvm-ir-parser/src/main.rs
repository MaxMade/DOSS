#![feature(atomic_from_mut)]

mod bitcode;
mod error;
mod interpreter;
mod parser;
mod tests;

use std::path;

use clap::Parser;
use env_logger;
use std::process;

#[derive(Parser)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    /// Turn debugging information on.
    #[clap(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Dump parsed information.
    #[clap(long, value_parser, value_name = "dump-ir")]
    dump_ir: bool,

    /// Only parse input file. Do not try to execute LLVM IR.
    #[clap(long, value_parser, value_name = "only-parse")]
    only_parse: bool,

    /// Bitcode name to operate on.
    #[clap(
        long,
        value_parser,
        value_name = "function-name",
        default_value = "main"
    )]
    entry_fn: String,

    /// Ignore metadata.
    #[clap(long, value_parser, value_name = "ignore-metadata")]
    ignore_metadata: bool,

    /// Bitcode name to operate on.
    #[clap(value_parser)]
    file: String,

    args: Vec<String>,
}

fn main() -> Result<process::ExitCode, error::JitError> {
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
            return Ok(process::ExitCode::FAILURE);
        }
    };

    /* Create bitcode reader */
    let bitreader = parser::bit_reader::BitReader::new(bitcode);

    /* Create bitcode abstraction */
    let ignore_metadata = cli.ignore_metadata;
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, ignore_metadata);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return Err(error);
        }
    };

    /* Dump LLVM IR code */
    let dump = cli.dump_ir;
    if dump {
        let mut stdout = std::io::stdout();
        bitcode.dump_ir(&mut stdout);
    }

    /* Prepare interpreter */
    let only_parse = cli.only_parse;
    if !only_parse {
        /* Prepare execution environment */
        let entry_fn = cli.entry_fn.clone();
        let mut args = vec![String::from(file.file_stem().unwrap().to_str().unwrap())];
        args.extend(cli.args.iter().cloned());

        let mut interpreter =
            match interpreter::interpreter::Interpreter::new(bitcode, 10 * 1024 * 1024) {
                Ok(interpreter) => interpreter,
                Err(error) => {
                    eprintln!("Unable to create interpreter: {}", error);
                    return Err(error);
                }
            };
        let exit_status = match interpreter.interpret(entry_fn, args) {
            Ok(exit_status) => exit_status,
            Err(error) => {
                eprintln!("Unable to interpret LLVM IR: {}", error);
                return Err(error);
            }
        };

        return Ok(process::ExitCode::from(exit_status));
    }

    Ok(process::ExitCode::from(0))
}
