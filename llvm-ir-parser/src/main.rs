mod bitcode;
mod error;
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

    Ok(process::ExitCode::from(0))
}
