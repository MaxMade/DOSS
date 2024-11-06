#![feature(c_size_t)]

use std::fs::OpenOptions;
use std::path;
use std::process;

use std::process::ExitCode;

use llvm_ir_jit::assembler::user_allocator::DefaultUserspaceAllocator;
use llvm_ir_jit::assembler::user_allocator::UserspaceAllocator;
use llvm_ir_jit::assembler::user_assembler::UserspaceAssembler;
use llvm_ir_jit::jit::JITCompiler;
use llvm_ir_jit::passes::analysis::cfg::CFGPass;
use llvm_ir_jit::passes::analysis::def_use::DefinitionUsesPass;
use llvm_ir_jit::passes::analysis::dfs::DFSPass;
use llvm_ir_jit::passes::analysis::dom::DomTreePass;
use llvm_ir_jit::passes::analysis::lifetime::LifetimePass;
use llvm_ir_jit::passes::analysis::loops::LoopsPass;
use llvm_ir_jit::passes::manager::PassManager;
use llvm_ir_jit::passes::transformations::asm_gen::AsmGenPass;
use llvm_ir_jit::passes::transformations::calling_convention::CallingConventionPass;
use llvm_ir_jit::passes::transformations::dce::DCEPass;
use llvm_ir_jit::passes::transformations::intrinsics::IntrinsicPass;
use llvm_ir_jit::passes::transformations::linear_scan::LinearScanPass;
use llvm_ir_jit::passes::transformations::lowering::LoweringPass;
use llvm_ir_jit::passes::transformations::post_simplifications::PostSimplificationPass;
use llvm_ir_jit::passes::transformations::pre_simplifications::PreSimplificationPass;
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
    #[clap(long, value_parser, value_name = "dump-dfs")]
    dump_dfs: Option<String>,

    /// Dump result of lifetime analysis
    #[clap(long, value_parser, value_name = "dump-lifetimes")]
    dump_lifetimes: Option<String>,

    /// Dump dominator tree
    #[clap(long, value_parser, value_name = "dump-dom")]
    dump_dom: Option<String>,

    /// Dump dominator tree
    #[clap(long, value_parser, value_name = "dump-asm")]
    dump_asm: Option<String>,

    /// Dump ELF
    #[clap(long, value_parser, value_name = "dump-asm")]
    dump_elf: Option<String>,

    /// Bitcode name to operate on.
    #[clap(value_parser)]
    file: String,

    /// Command line arguments passed to JIT
    #[clap(value_parser, value_name = "ARGS")]
    args: Vec<String>,
}

type UserspaceJITCompiler =
    JITCompiler<DefaultUserspaceAllocator, UserspaceAssembler<DefaultUserspaceAllocator>>;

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
    let mut pass_manager = PassManager::new();

    let lowering_pass = LoweringPass::new();
    pass_manager.register_pass(lowering_pass);

    let def_uses_pass = DefinitionUsesPass::new();
    pass_manager.register_pass(def_uses_pass);

    let pre_simplification_pass = PreSimplificationPass::new();
    pass_manager.register_pass(pre_simplification_pass);

    let cfg_pass = CFGPass::new();
    pass_manager.register_pass(cfg_pass);

    let dce_pass = DCEPass::new();
    pass_manager.register_pass(dce_pass);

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

    let calling_convention = CallingConventionPass::new();
    pass_manager.register_pass(calling_convention);

    let asm_gen = AsmGenPass::new();
    pass_manager.register_pass(asm_gen);

    let intrinsic_pass = IntrinsicPass::new();
    pass_manager.register_pass(intrinsic_pass);

    let post_simplification_pass = PostSimplificationPass::new();
    pass_manager.register_pass(post_simplification_pass);

    // Prepare JIT
    let allocator = match UserspaceAllocator::new() {
        Ok(allocator) => allocator,
        Err(error) => {
            eprintln!("Unable to initialize allocator: {}", error);
            return process::ExitCode::FAILURE;
        }
    };
    let mut jit = match UserspaceJITCompiler::new(bitcode, allocator) {
        Ok(jit) => jit,
        Err(error) => {
            eprintln!("Unable to create JIT compiler instance: {}", error);
            return process::ExitCode::FAILURE;
        }
    };

    // Prepare arguments
    let mut args = std::vec![cli.file];
    args.extend_from_slice(&cli.args[..]);

    // Run passes
    if let Err(error) = pass_manager.run_passes(&mut jit) {
        eprintln!("Pass failed: {}", error);
        return process::ExitCode::FAILURE;
    }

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

    // Dump DFS (if necessary)
    if let Some(file_name) = cli.dump_dfs {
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
        jit.dump_dfs(&mut file);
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

    // Prepare JIT
    let dry_run = cli.dry_run;
    let exit_code = match dry_run {
        true => process::ExitCode::SUCCESS,
        false => match jit.run(args.iter().map(|arg| arg.as_str())) {
            Ok(exit_code) => ExitCode::from(exit_code as u8),
            Err(err) => {
                log::error!("Unable to invoke JIT compiler: {}", err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        },
    };

    // Dump ELF (if necessary)
    if let Some(elf) = cli.dump_elf {
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(elf.as_str())
        {
            Ok(file) => file,
            Err(err) => {
                log::error!("Unable to open file {}: {}", elf, err);
                return process::ExitCode::from(ExitCode::FAILURE);
            }
        };
        let mut file = WriteAdapter(file);
        jit.dump_elf(&mut file);
    }

    return exit_code;
}
