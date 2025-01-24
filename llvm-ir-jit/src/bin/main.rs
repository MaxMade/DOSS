#![feature(c_size_t)]

use std::fs::OpenOptions;
use std::io::Write;
use std::path;
use std::process;

use std::process::ExitCode;

use llvm_ir_jit::assembler::user_allocator::DefaultUserspaceAllocator;
use llvm_ir_jit::assembler::user_allocator::UserspaceAllocator;
use llvm_ir_jit::assembler::user_assembler::UserspaceAssembler;
use llvm_ir_jit::compiler::compiler::Compiler;
use llvm_ir_jit::passes::manager::PassManager;
use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

use clap::Parser;

#[allow(dead_code)]
const STACK_SIZE: usize = 16 * 1024 * 1024;

struct WriteAdapter<T: std::io::Write>(T);

impl<T: std::io::Write> core::fmt::Write for WriteAdapter<T> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        write!(self.0, "{}", s).unwrap();
        Ok(())
    }
}

impl<T: std::io::Write> llvm_ir_jit::utils::write::Write for WriteAdapter<T> {
    fn write(&mut self, buf: &[u8]) {
        <T as std::io::Write>::write(&mut self.0, buf).unwrap();
    }
}

/// LLVM IR Parser on command-line.
#[derive(Parser)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    /// Turn debugging information on.
    #[clap(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Run passes but do not JIT compile code.
    #[clap(long, value_parser, value_name = "dry-run")]
    dry_run: bool,

    /// Run passes and assembler (must not be combinded with --dry-run).
    #[clap(long, value_parser, value_name = "compile")]
    compile: Option<String>,

    /// Ignore metadata.
    #[clap(long, value_parser, value_name = "ignore-metadata")]
    ignore_metadata: bool,

    /// Dump lowered code
    #[clap(long, value_parser, value_name = "dump-lowered-code")]
    dump_lowered_code: Option<String>,

    /// Dump control-flow graph
    #[clap(long, value_parser, value_name = "dump-cfgs")]
    dump_cfgs: Option<String>,

    /// Dump result of depth-first search
    #[clap(long, value_parser, value_name = "dump-dfn")]
    dump_dfn: Option<String>,

    /// Dump result of lifetime analysis
    #[clap(long, value_parser, value_name = "dump-lifetimes")]
    dump_lifetimes: Option<String>,

    /// Dump dominator tree
    #[clap(long, value_parser, value_name = "dump-dom")]
    dump_dom: Option<String>,

    /// Dump dominator tree
    #[clap(long, value_parser, value_name = "dump-asm")]
    dump_asm: Option<String>,

    /// Bitcode name to operate on.
    #[clap(value_parser)]
    file: String,

    /// Command line arguments passed to JIT
    #[clap(value_parser, value_name = "ARGS")]
    args: Vec<String>,
}

type UserspaceCompiler =
    Compiler<DefaultUserspaceAllocator, UserspaceAssembler<DefaultUserspaceAllocator>>;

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
    let ignore_metadata = cli.ignore_metadata;
    let mut bitcode_reader = BitcodeReader::new(bitreader, ignore_metadata);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    // Prepare pass manager
    let mut pass_manager = match PassManager::all() {
        Ok(pass_manager) => pass_manager,
        Err(error) => {
            eprintln!("Unable to initialize pass manager: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    // Prepare JIT
    let allocator = match UserspaceAllocator::new() {
        Ok(allocator) => allocator,
        Err(error) => {
            eprintln!("Unable to initialize allocator: {}", error);
            return process::ExitCode::FAILURE;
        }
    };
    let mut jit = match UserspaceCompiler::new(bitcode, allocator) {
        Ok(jit) => jit,
        Err(error) => {
            eprintln!("Unable to create JIT compiler instance: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    // Prepare arguments
    let mut args = std::vec![cli.file];
    args.extend_from_slice(&cli.args[..]);

    // Prepare JIT
    let dry_run = cli.dry_run;
    let compile = cli.compile;
    let exit_code = if dry_run {
        match jit.dry_run(&mut pass_manager) {
            Ok(_) => process::ExitCode::from(ExitCode::SUCCESS),
            Err(err) => {
                log::error!("Unable to perform dry run: {}", err);
                process::ExitCode::from(ExitCode::FAILURE)
            }
        }
    } else if let Some(directory) = compile {
        match jit.compile(&mut pass_manager) {
            Ok(elfs) => {
                for (identifier, mut elf) in elfs {
                    let buffer = elf.serialize(true, true);

                    let file_name = format!("{}/{}.o", directory, identifier);
                    let mut file = match std::fs::File::options()
                        .write(true)
                        .create(true)
                        .open(file_name.as_str())
                    {
                        Ok(file) => file,
                        Err(error) => {
                            log::error!("Unable to open {}: {}", file_name, error);
                            return process::ExitCode::from(ExitCode::FAILURE);
                        }
                    };

                    if let Err(error) = file.write(buffer.as_slice()) {
                        log::error!("Unable to write {}: {}", file_name, error);
                        return process::ExitCode::from(ExitCode::FAILURE);
                    }
                }
                process::ExitCode::from(ExitCode::SUCCESS)
            }
            Err(error) => {
                log::error!("Unable to perform dry run: {}", error);
                process::ExitCode::from(ExitCode::FAILURE)
            }
        }
    } else {
        match jit.run(&mut pass_manager, args.iter().map(|arg| arg.as_str())) {
            Ok(exit_code) => ExitCode::from(exit_code as u8),
            Err(err) => {
                log::error!("Unable to invoke JIT compiler: {}", err);
                process::ExitCode::from(ExitCode::FAILURE)
            }
        }
    };

    // Dump lowered code (if necessary)
    if let Some(file_name) = cli.dump_lowered_code {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(file_name.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", file_name, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_lowered_code(&mut file);
    }

    // Dump CFG (if necessary)
    if let Some(file_name) = cli.dump_cfgs {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(file_name.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", file_name, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_cfgs(&mut file);
    }

    // Dump DFN (if necessary)
    if let Some(file_name) = cli.dump_dfn {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(file_name.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", file_name, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_dfn(&mut file);
    }

    // Dump DOM (if necessary)
    if let Some(file_name) = cli.dump_dom {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(file_name.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", file_name, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_dom(&mut file);
    }

    // Dump Lifetimes (if necessary)
    if let Some(file_name) = cli.dump_lifetimes {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(file_name.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", file_name, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_lifetimes(&mut file);
    }

    // Dump assembly (if necessary)
    if let Some(assembly) = cli.dump_asm {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(assembly.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", assembly, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_asm(&mut file);
    }

    return exit_code;
}
