//! Just-In-Time and Ahead-Of-Time Compiler.

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
use std::{fs::File, io::Error as IOError, io::Write};

use core::error::Error;
use core::ffi::c_int;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;

use alloc::collections::BTreeSet;
use alloc::fmt;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembler::assembler::AssemblerError;
use crate::assembly::function::Function as AsmFunction;
use crate::assembly::global_variable::GlobalVariable as AsmGlobalVariable;
use crate::assembly::operand::Operand;
use crate::compiler::symbol::Symbols;
use crate::debug::state::Seed as DebugInfoSeed;
use crate::lowered::function::Function as LirFunction;
use crate::lowered::operand::GlobalVariable as LirGlobalVariable;
use crate::passes::analysis::cfg::CFG;
use crate::passes::analysis::def_use::DefinitionUses;
use crate::passes::analysis::dfn::DFN;
use crate::passes::analysis::dom::DomTree;
use crate::passes::analysis::lifetime::Lifetimes;
use crate::passes::analysis::loops::Loops;
use crate::passes::manager::PassManager;
use crate::passes::pass::PassError;
use crate::passes::transformations::code_generation::CodeGenerationPass;
use crate::passes::transformations::lowering::LoweringPass;

use llvm_ir_parser::bitcode::bitcode::Bitcode;

use super::symbol::SymbolType;

/// Errors related to Just-In-Time compiling.
#[derive(Debug)]
pub enum CompilerError {
    #[cfg(feature = "std")]
    /// Error during related to [IO](std::io).
    IO(IOError),

    /// Error during related to pass execution.
    PassError(PassError),
    /// Error during related to pass execution.
    AssemblerError(AssemblerError),
}

impl fmt::Display for CompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "std")]
            CompilerError::IO(err) => write!(f, "IO Error: {}", err),

            CompilerError::PassError(err) => write!(f, "Pass Error: {}", err),
            CompilerError::AssemblerError(err) => write!(f, "Assembler Error: {}", err),
        }
    }
}

impl Error for CompilerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

/// State of [`Compiler`] associated with a single function.
#[derive(Debug)]
pub struct CompilerFnState<'a, Alloc: Allocator, Asm: Assembler<Alloc>> {
    compiler: &'a Compiler<Alloc, Asm>,

    /// Lowered Function.
    lowered_function: Option<LirFunction>,

    /// Definition and Uses of each [`VirtualRegister`](crate::lowered::operand::VirtualRegister).
    def_uses: Option<DefinitionUses>,

    /// Control-Flow Graph.
    cfg: Option<CFG>,

    /// Depth-First Numbering.
    dfn: Option<DFN>,

    /// Dominator Tree.
    dom: Option<DomTree>,

    /// Loop Information.
    loops: Option<Loops>,

    /// Lifetime Information for each [`VirtualRegister`](crate::lowered::operand::VirtualRegister).
    lifetimes: Option<Lifetimes>,

    /// Assembly Function..
    assembly_function: Option<AsmFunction>,
}

impl<'a, Alloc: Allocator, Asm: Assembler<Alloc>> CompilerFnState<'a, Alloc, Asm> {
    /// Create new [`CompilerFnState`] instance.
    pub fn new(compiler: &'a Compiler<Alloc, Asm>) -> Self {
        Self {
            compiler,
            lowered_function: None,
            def_uses: None,
            cfg: None,
            dfn: None,
            dom: None,
            loops: None,
            lifetimes: None,
            assembly_function: None,
        }
    }
    /// Get [`Bitcode`] instance.
    pub fn bitcode(&self) -> &Bitcode {
        &self.compiler.bitcode
    }

    /// Get [`Compiler`] instance.
    pub fn compiler(&self) -> &Compiler<Alloc, Asm> {
        self.compiler
    }

    /// Get [`Symbols`] instance from underlying [`Compiler].
    pub fn symbols(&self) -> &Symbols {
        &self.compiler.symbols
    }

    /// Get [`CompilerInfoSeed`] instance.
    pub fn debug_info_seed(&self) -> &DebugInfoSeed {
        &self.compiler.debug_info_seed
    }

    /// Set [`LirFunction`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`LirFunction`] is already set.
    pub fn set_lowered_function(&mut self, lowered_function: LirFunction) {
        if self.lowered_function.is_some() {
            panic!("Existing lowered function must not be overwritten");
        }

        self.lowered_function = Some(lowered_function);
    }

    /// Get [`LirFunction].
    /// # Panics
    ///
    /// This function will panic, if no [`LirFunction`] is currently set.
    pub fn lowered_function(&self) -> &LirFunction {
        self.lowered_function.as_ref().unwrap()
    }

    /// Take [`LirFunction].
    /// # Panics
    ///
    /// This function will panic, if no [`LirFunction`] is currently set.
    pub fn take_lowered_function(&mut self) -> LirFunction {
        self.lowered_function.take().unwrap()
    }

    /// Set [`DefinitionUses`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`DefinitionUses`] is already set.
    pub fn set_def_uses(&mut self, def_uses: DefinitionUses) {
        if self.def_uses.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.def_uses = Some(def_uses);
    }

    /// Get [`DefinitionUses].
    /// # Panics
    ///
    /// This function will panic, if no [`DefinitionUses`] is currently set.
    pub fn def_uses(&self) -> &DefinitionUses {
        self.def_uses.as_ref().unwrap()
    }

    /// Take [`DefinitionUses].
    /// # Panics
    ///
    /// This function will panic, if no [`DefinitionUses`] is currently set.
    pub fn take_def_uses(&mut self) -> DefinitionUses {
        self.def_uses.take().unwrap()
    }

    /// Set [`CFG`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`CFG`] is already set.
    pub fn set_cfg(&mut self, cfg: CFG) {
        if self.cfg.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.cfg = Some(cfg);
    }

    /// Get [`CFG].
    /// # Panics
    ///
    /// This function will panic, if no [`CFG`] is currently set.
    pub fn cfg(&self) -> &CFG {
        self.cfg.as_ref().unwrap()
    }

    /// Take [`CFG].
    /// # Panics
    ///
    /// This function will panic, if no [`CFG`] is currently set.
    pub fn take_cfg(&mut self) -> CFG {
        self.cfg.take().unwrap()
    }

    /// Set [`DFN`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`DFN`] is already set.
    pub fn set_dfn(&mut self, dfn: DFN) {
        if self.dfn.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.dfn = Some(dfn);
    }

    /// Get [`DFN].
    /// # Panics
    ///
    /// This function will panic, if no [`DFN`] is currently set.
    pub fn dfn(&self) -> &DFN {
        self.dfn.as_ref().unwrap()
    }

    /// Take [`DFN].
    /// # Panics
    ///
    /// This function will panic, if no [`DFN`] is currently set.
    pub fn take_dfn(&mut self) -> DFN {
        self.dfn.take().unwrap()
    }

    /// Set [`DomTree`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`DomTree`] is already set.
    pub fn set_dom(&mut self, dom: DomTree) {
        if self.dom.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.dom = Some(dom);
    }

    /// Get [`DomTree].
    /// # Panics
    ///
    /// This function will panic, if no [`DomTree`] is currently set.
    pub fn dom(&self) -> &DomTree {
        self.dom.as_ref().unwrap()
    }

    /// Take [`DomTree].
    /// # Panics
    ///
    /// This function will panic, if no [`DomTree`] is currently set.
    pub fn take_dom(&mut self) -> DomTree {
        self.dom.take().unwrap()
    }

    /// Set [`Loops`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`Loops`] is already set.
    pub fn set_loops(&mut self, loops: Loops) {
        if self.loops.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.loops = Some(loops);
    }

    /// Get [`Loops].
    /// # Panics
    ///
    /// This function will panic, if no [`Loops`] is currently set.
    pub fn loops(&self) -> &Loops {
        self.loops.as_ref().unwrap()
    }

    /// Take [`Loops].
    /// # Panics
    ///
    /// This function will panic, if no [`Loops`] is currently set.
    pub fn take_loops(&mut self) -> Loops {
        self.loops.take().unwrap()
    }

    /// Set [`Lifetimes`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`Lifetimes`] is already set.
    pub fn set_lifetimes(&mut self, lifetimes: Lifetimes) {
        if self.lifetimes.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.lifetimes = Some(lifetimes);
    }

    /// Get [`Lifetimes].
    /// # Panics
    ///
    /// This function will panic, if no [`Lifetimes`] is currently set.
    pub fn lifetimes(&self) -> &Lifetimes {
        self.lifetimes.as_ref().unwrap()
    }

    /// Take [`Lifetimes].
    /// # Panics
    ///
    /// This function will panic, if no [`Lifetimes`] is currently set.
    pub fn take_lifetimes(&mut self) -> Lifetimes {
        self.lifetimes.take().unwrap()
    }

    /// Set [`AsmFunction`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`AsmFunction`] is already set.
    pub fn set_assembly_function(&mut self, assembly_function: AsmFunction) {
        if self.assembly_function.is_some() {
            panic!("Existing defintion-uses information must not be overwritten");
        }

        self.assembly_function = Some(assembly_function);
    }

    /// Get [`AsmFunction].
    /// # Panics
    ///
    /// This function will panic, if no [`AsmFunction`] is currently set.
    pub fn assembly_function(&self) -> &AsmFunction {
        self.assembly_function.as_ref().unwrap()
    }

    /// Take [`AsmFunction].
    /// # Panics
    ///
    /// This function will panic, if no [`AsmFunction`] is currently set.
    pub fn take_assembly_function(&mut self) -> AsmFunction {
        self.assembly_function.take().unwrap()
    }

}

/// Just-In-Time and Ahead-Of-Time Compiler.
#[derive(Debug)]
pub struct Compiler<Alloc: Allocator, Asm: Assembler<Alloc>> {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: Bitcode,

    /// List of all lowered global variables (excluding functions)
    pub(crate) lowered_global_variables: BTreeSet<LirGlobalVariable>,

    /// Generated assembly global variables.
    pub(crate) assembly_gloabl_variables: BTreeSet<AsmGlobalVariable>,

    /// Symbol map.
    pub(crate) symbols: Symbols,

    /// Seed for deriving shared debug information.
    pub(crate) debug_info_seed: DebugInfoSeed,

    /// Assembler.
    pub(crate) assembler: Asm,
    allocator: PhantomData<Alloc>,
}

impl<'a, Alloc: Allocator, Asm: Assembler<Alloc>> Compiler<Alloc, Asm> {
    /// Create a new [`Compiler`] instance.
    pub fn new(bitcode: Bitcode, allocator: Alloc) -> Result<Self, CompilerError> {
        // Initialize symbol map
        let mut symbols = Symbols::new();
        for global_var in bitcode.global_variables.iter().cloned() {
            symbols.register_global_variable(global_var);
        }
        for function in bitcode.declared_functions.iter().cloned() {
            symbols.register_function(function);
        }

        // Initialize compiler instance
        let mut compiler = Self {
            bitcode,
            lowered_global_variables: BTreeSet::new(),
            assembly_gloabl_variables: BTreeSet::new(),
            symbols,
            debug_info_seed: DebugInfoSeed::new(),
            assembler: Assembler::new(allocator),
            allocator: PhantomData,
        };

        // Lower Global Variables
        for llvm_global_var in compiler.bitcode.global_variables.iter().cloned() {
            let lir_global_var = LoweringPass::lower_global_variable(&compiler, llvm_global_var);
            let unique = compiler
                .lowered_global_variables
                .insert(lir_global_var.clone());
            assert!(unique);

            let asm_global_var =
                CodeGenerationPass::assemble_global_variable(&compiler, lir_global_var);
            let unique = compiler.assembly_gloabl_variables.insert(asm_global_var);
            assert!(unique);
        }

        Ok(compiler)
    }

    #[cfg(feature = "std")]
    fn write_operand(&self, file: &mut File, operand: &Operand) -> Result<(), CompilerError> {
        match operand {
            crate::assembly::operand::Operand::Immediate(immediate) => match immediate {
                crate::assembly::operand::Immediate::Immediate8(immediate) => {
                    writeln!(file, ".byte {}", immediate).map_err(|err| CompilerError::IO(err))?;
                }
                crate::assembly::operand::Immediate::Immediate16(immediate) => {
                    writeln!(file, ".value {}", immediate).map_err(|err| CompilerError::IO(err))?;
                }
                crate::assembly::operand::Immediate::Immediate32(immediate) => {
                    writeln!(file, ".long {}", immediate).map_err(|err| CompilerError::IO(err))?;
                }
                crate::assembly::operand::Immediate::Immediate64(immediate) => {
                    writeln!(file, ".quad {}", immediate).map_err(|err| CompilerError::IO(err))?;
                }
            },
            crate::assembly::operand::Operand::Memory(memory) => {
                match (&memory.symbol, &memory.displacement) {
                    (Some(symbol), Some(displacement)) => {
                        let displacement: i64 = (*displacement).try_into().unwrap();
                        writeln!(file, ".quad {}{:+}", symbol.identifier(), displacement)
                            .map_err(|err| CompilerError::IO(err))?;
                    }
                    (Some(symbol), None) => {
                        writeln!(file, ".quad {}", symbol).map_err(|err| CompilerError::IO(err))?;
                    }
                    _ => todo!(),
                };
            }
            crate::assembly::operand::Operand::Symbol(symbol) => {
                writeln!(file, ".quad {}", symbol.identifier())
                    .map_err(|err| CompilerError::IO(err))?;
            }
            crate::assembly::operand::Operand::String(string) => {
                write!(file, ".byte ").map_err(|err| CompilerError::IO(err))?;
                let len = string.len();
                assert!(len != 0);
                let mut characters = string.chars().peekable();
                while let Some(character) = characters.next() {
                    write!(file, "0x{:02x}", character as u8)
                        .map_err(|err| CompilerError::IO(err))?;
                    if characters.peek().is_some() {
                        write!(file, ", ").map_err(|err| CompilerError::IO(err))?;
                    }
                }
                writeln!(file, "").map_err(|err| CompilerError::IO(err))?;
            }
            crate::assembly::operand::Operand::Null(size) => {
                if *size > 0 {
                    writeln!(file, ".zero {}", size).map_err(|err| CompilerError::IO(err))?;
                }
            }
            crate::assembly::operand::Operand::Blob(operands) => {
                for operand in operands {
                    self.write_operand(file, operand)?;
                }
            }
            _ => panic!("Expected immediate, memory, or symbol as initializer of global variable"),
        }

        Ok(())
    }

    /// Compile file and ouput GNU assembly.
    #[cfg(feature = "std")]
    pub fn assemble(&self, file: std::fs::File) -> Result<(), CompilerError> {
        let mut file = file;

        //
        // Step 1: Write prologue
        //

        // Dump globally visible symbols
        for symbol in self.symbols.iter() {
            if symbol.global() {
                writeln!(file, ".global {}", symbol.identifier())
                    .map_err(|err| CompilerError::IO(err))?;
            }
        }
        writeln!(file, "").map_err(|err| CompilerError::IO(err))?;

        //
        // Step 2: Write global variables
        //

        // Dump read-only global symbols
        writeln!(file, ".section .rodata").map_err(|err| CompilerError::IO(err))?;
        for symbol in self.symbols.iter() {
            // Check if symbol belongs to global variable
            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Check if non-external symbol
            if symbol.external() {
                continue;
            }
            // Check if constant symbol
            if !symbol.constant() {
                continue;
            }
            writeln!(file, ".align {}", symbol.alignment())
                .map_err(|err| CompilerError::IO(err))?;
            writeln!(file, "{}:", symbol.identifier()).map_err(|err| CompilerError::IO(err))?;

            let global_var = self.assembly_gloabl_variables.get(&symbol.id()).unwrap();
            self.write_operand(&mut file, global_var.initializer())?;
        }
        writeln!(file, "").map_err(|err| CompilerError::IO(err))?;

        // Dump zero-initialized global symbols
        writeln!(file, ".section .bss").map_err(|err| CompilerError::IO(err))?;
        for symbol in self.symbols.iter() {
            // Check if symbol belongs to global variable
            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Check if non-external symbol
            if symbol.external() {
                continue;
            }
            // Check if non-constant symbol
            if symbol.constant() {
                continue;
            }

            let global_var = self.assembly_gloabl_variables.get(&symbol.id()).unwrap();

            // Check if zero initialized symbol symbol
            if !matches!(global_var.initializer(), Operand::Null(_)) {
                continue;
            }

            writeln!(file, ".align {}", symbol.alignment())
                .map_err(|err| CompilerError::IO(err))?;
            writeln!(file, "{}:", symbol.identifier()).map_err(|err| CompilerError::IO(err))?;

            self.write_operand(&mut file, global_var.initializer())?;
        }
        writeln!(file, "").map_err(|err| CompilerError::IO(err))?;

        // Dump remaining global symbols
        writeln!(file, ".section .data").map_err(|err| CompilerError::IO(err))?;
        for symbol in self.symbols.iter() {
            // Check if symbol belongs to global variable
            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Check if non-external symbol
            if symbol.external() {
                continue;
            }
            // Check if non-constant symbol
            if symbol.constant() {
                continue;
            }

            let global_var = self.assembly_gloabl_variables.get(&symbol.id()).unwrap();

            // Check if non-zero-initialized symbol symbol
            if matches!(global_var.initializer(), Operand::Null(_)) {
                continue;
            }

            writeln!(file, ".align {}", symbol.alignment())
                .map_err(|err| CompilerError::IO(err))?;
            writeln!(file, "{}:", symbol.identifier()).map_err(|err| CompilerError::IO(err))?;

            self.write_operand(&mut file, global_var.initializer())?;
        }
        writeln!(file, "").map_err(|err| CompilerError::IO(err))?;

        //
        // Step 3: Write functions
        //

        todo!();

    }

    /// Run the `main` function with the specified `args`.
    #[cfg(feature = "std")]
    pub fn run<'b, Iter: Iterator<Item = &'a str> + Clone>(
        &mut self,
        args: Iter,
    ) -> Result<c_int, CompilerError>
    where
        Alloc: 'b,
        Asm: 'b,
    {
        // Run passes for "main" function.
        let main = self.symbols.get_by_identifier("main").unwrap();

        // Create pass manager
        let mut pass_manager = match PassManager::all() {
            Ok(pass_manager) => pass_manager,
            Err(error) => {
                log::error!("Unable to create pass manager: {}", error);
                return Err(CompilerError::PassError(error));
            }
        };

        // Prepare global function pointer table
        let jit_ptr: NonNull<Self> = NonNull::new(self as _).unwrap();
        let pass_manager_ptr: NonNull<PassManager<'b, Alloc, Asm>> =
            NonNull::new(&mut pass_manager as _).unwrap();
        let compile_ptr: NonNull<fn(*mut Compiler<Alloc, Asm>, u64)> =
            NonNull::new(compile::<Alloc, Asm> as _).unwrap();
        let mut functions = Vec::new();
        for symbol in self.symbols.iter() {
            if !symbol.is_function() {
                continue;
            }

            if symbol.external() {
                // XXX: Intrinsiscs should be resolvable at this point!
                if !symbol.identifier().starts_with("llvm.") {
                    continue;
                }
            }

            functions.push(symbol.clone());
        }
        if let Err(error) = self.assembler.prepare_function_table(
            functions.iter(),
            jit_ptr,
            pass_manager_ptr,
            compile_ptr,
        ) {
            log::error!("Unable to initialize function pointer table: {}", error);
            return Err(CompilerError::AssemblerError(error));
        }

        // Prepare global variables
        let global_vars = self.assembly_gloabl_variables.iter();
        if let Err(error) = self.assembler.prepare_global_variables(global_vars) {
            log::error!("Unable to initialize function pointer table: {}", error);
            return Err(CompilerError::AssemblerError(error));
        }

        // Resolve external functions
        for symbol in self.symbols.iter() {
            if symbol.external() && !symbol.identifier().starts_with("llvm.") {
                let identifier = symbol.identifier();
                log::trace!("Resolving external symbol \"{}\"", identifier);
                match identifier {
                    "printf" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::printf as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "puts" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::puts as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "putchar" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::putchar as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "fprintf" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::fprintf as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "strcmp" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::strcmp as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "strcpy" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::strcpy as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "strlen" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::strlen as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "atoi" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::atoi as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "strtol" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::strtol as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "clock_gettime" => {
                        let addr: NonNull<c_void> = NonNull::new(libc::clock_gettime as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "stdout" => {
                        let stdout = unsafe { libc::fdopen(libc::STDOUT_FILENO, c"w".as_ptr()) };
                        let addr: NonNull<c_void> = NonNull::new(stdout as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    "stderr" => {
                        let stderr = unsafe { libc::fdopen(libc::STDERR_FILENO, c"w".as_ptr()) };
                        let addr: NonNull<c_void> = NonNull::new(stderr as _).unwrap();
                        self.assembler.add_external_symbol(symbol.id(), addr);
                    }
                    _ => {
                        log::error!(
                            "Unable to resolve external symbol \"{}\"",
                            symbol.identifier()
                        );
                        return Err(CompilerError::AssemblerError(
                            AssemblerError::InvalidRelocation,
                        ));
                    }
                };
            }
        }

        log::info!("Run main function");
        let main_ptr: NonNull<c_void> = self.assembler.get_function(main.id());
        let main: fn(c_int, *mut c_void) -> c_int =
            unsafe { core::mem::transmute(main_ptr.as_ptr()) };

        // Prepare parameters
        let argc = args.clone().count();
        let num_bytes: usize = args.clone().map(|string| string.as_bytes().len() + 1).sum();
        let mut strings = Vec::new();
        strings.resize(num_bytes, 0u8);
        let mut strings = strings.into_boxed_slice();

        let mut ptrs = Vec::new();
        ptrs.resize(8 * (argc + 1), 0u8);
        let mut ptrs = ptrs.into_boxed_slice();

        let mut offset = 0;
        for (i, string) in args.enumerate() {
            let ptr = unsafe { strings.as_ptr().add(offset) };
            ptrs[i * 8..(i + 1) * 8].copy_from_slice(&(ptr as u64).to_le_bytes());

            strings[offset..offset + string.bytes().len()].copy_from_slice(string.as_bytes());

            offset += string.bytes().len() + 1;
        }
        let argv: *mut c_void = ptrs.as_mut_ptr().cast();

        let result = Ok(main(argc as i32, argv));

        result
    }
}

/// Compile routine of [`Compiler`].
///
/// # Safety
/// This function will be directly called from the *global function pointer* table (*GFP*) which
/// is generated using [`prepare_function_table`](Assembler::prepare_function_table) at runtime.
///
/// The embedded code does not/can not known the restrictions imposed by the Rust's safety
/// guarantees. Thus, it is the responsibility of the programmer to enforce these, e.g. to ensure
/// that, there is only one mutable reference to the `jit` object.
pub(crate) unsafe extern "C" fn compile<'a, Alloc: Allocator + 'a, Asm: Assembler<Alloc> + 'a>(
    _: *mut Compiler<Alloc, Asm>,
    _: *mut PassManager<'a, Alloc, Asm>,
    _: u64,
) {
    todo!()
}
