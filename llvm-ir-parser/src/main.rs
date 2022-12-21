mod bitcode;
mod codes;
mod error;
mod interpreter;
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

    /// Load (optional) libary
    #[clap(long, value_parser, value_name = "libary-name")]
    lib: Option<String>,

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

    /* Prepare execution environment */
    let entry_fn = cli.entry_fn.clone();
    let mut args = vec![String::from(file.file_stem().unwrap().to_str().unwrap())];
    args.extend(cli.args.iter().cloned());

    /* Create bitcode reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(bitcode);

    /* Create bitcode abstraction */
    let ignore_metadata = cli.ignore_metadata;
    let bitcode = match bitcode::bitcode::Bitcode::new(&mut bitreader, ignore_metadata) {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return Err(error);
        }
    };

    /* Dump LLVM IR code */
    let dump = cli.dump_ir;
    if dump {
        /* Dump Module Information */
        if let Some(source_file) = &bitcode.source_filename {
            println!("source_filename = \"{}\"", source_file)
        }
        if let Some(target_datalayout) = &bitcode.data_layout {
            println!("target datalayout = \"{}\"", target_datalayout)
        }
        if let Some(target_triple) = &bitcode.triple {
            println!("target triple = \"{}\"", target_triple)
        }

        println!();

        /* Dump Global Variables */
        for global_variable in bitcode.global_variables.iter().map(|e| e.as_ref()) {
            println!(
                "{} = {} {} {}, align {}",
                global_variable,
                global_variable.linkage,
                global_variable.visibility,
                global_variable.initializer.as_ref().unwrap(),
                global_variable.alignment
            );
        }

        println!();

        /* Dump Functions */
        for function in bitcode.declared_functions.iter().map(|e| e.as_ref()) {
            /* Dump Function Attributes */
            let attributes: Vec<String> =
                function.attributes.iter().map(|e| e.to_string()).collect();
            println!("; Function Attrs: {}", attributes.join(", "));

            /* Dump Function Signature */
            let parameters: Vec<String> = function
                .parameters
                .iter()
                .map(|e| {
                    let e = e.as_ref();
                    let parameter_attributes: Vec<String> =
                        e.attributes.iter().map(|e| e.clone().to_string()).collect();
                    format!("{} {} {}", e.ty, parameter_attributes.join(", "), e)
                })
                .collect();
            print!(
                "define {} {} {}({})",
                function.preemption_specifier,
                function.ret_ty,
                function,
                parameters.join(", ")
            );

            /* Dump IR Code (if possible) */
            if function.prototype {
                println!(";");
            } else {
                println!(" {{");
                for basic_block in function.basic_blocks.iter() {
                    match basic_block.as_ref().get_id() {
                        0 => { /* Nothing to do here */ }
                        x => {
                            println!("  {}:", x);
                        }
                    }
                    for instruction in basic_block.as_ref().instructions.iter().map(|e| e.as_ref())
                    {
                        println!("    {}", instruction);
                    }
                }
                println!("}}");
            }

            println!();
        }
    }

    /* Prepare libary */
    let lib_name = cli.lib.clone();
    let lib_data = match lib_name {
        Some(lib_name) => match std::fs::read(lib_name) {
            Ok(file_data) => Some(file_data),
            Err(error) => {
                log::error!("Unable to read shared libary: {}", error);
                return Ok(process::ExitCode::from(1));
            }
        },
        None => None,
    };

    /* Prepare interpreter */
    let only_parse = cli.only_parse;
    if !only_parse {
        let mut interpreter =
            match interpreter::interpreter::Interpreter::new(bitcode, 10 * 1024 * 1024, lib_data) {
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
