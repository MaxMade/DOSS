//! Just-In-Time and Ahead-Of-Time Compiler.

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
use std::{fs::File, io::Error as IOError, io::Write as IOWrite};

#[cfg(feature = "std")]
use crate::assembler::gnu::GNUAssembler;

use core::error::Error;

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::fmt;
use alloc::string::ToString;

use crate::assembler::assembler::AssemblerError;
use crate::assembly::function::Function as AsmFunction;
use crate::assembly::global_variable::GlobalVariable as AsmGlobalVariable;
use crate::assembly::operand::Operand as AsmOperand;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::compiler::symbol::Symbols;
use crate::compiler::symbol::TemporarySymbol;
use crate::debug::state::Seed as DebugInfoSeed;
use crate::lowered::function::Function as LirFunction;
use crate::lowered::operand::GlobalVariable as LirGlobalVariable;
use crate::lowered::operand::Operand as LirOperand;
use crate::passes::analysis::cfg::CFG;
use crate::passes::analysis::def_use::DefinitionUses;
use crate::passes::analysis::dfn::DFN;
use crate::passes::analysis::dom::DomTree;
use crate::passes::analysis::lifetime::Lifetimes;
use crate::passes::analysis::loops::Loops;
use crate::passes::analysis::static_call::StaticCallInfo;
use crate::passes::manager::PassManager;
use crate::passes::pass::PassError;
use crate::passes::transformations::code_generation::CodeGenerationPass;
use crate::passes::transformations::lowering::LoweringPass;
use crate::passes::transformations::static_call::StaticCallResults;

use llvm_ir_parser::bitcode::bitcode::Bitcode;

/// Errors related to Ahead-of-Time compiling.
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
pub struct CompilerState {
    /// Lowered Function.
    lowered_function: Option<LirFunction>,

    /// Information for static-call optimisation.
    static_call_info: Option<StaticCallInfo>,

    /// Results of static-call optimisation.
    static_call_results: Option<StaticCallResults>,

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

impl CompilerState {
    /// Create new [`CompilerState`] instance.
    pub fn new() -> Self {
        Self {
            lowered_function: None,
            def_uses: None,
            cfg: None,
            dfn: None,
            dom: None,
            loops: None,
            lifetimes: None,
            assembly_function: None,
            static_call_info: None,
            static_call_results: None,
        }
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

    /// Get [`LirFunction`].
    /// # Panics
    ///
    /// This function will panic, if no [`LirFunction`] is currently set.
    pub fn lowered_function(&self) -> &LirFunction {
        self.lowered_function.as_ref().unwrap()
    }

    /// Take [`LirFunction`].
    /// # Panics
    ///
    /// This function will panic, if no [`LirFunction`] is currently set.
    pub fn take_lowered_function(&mut self) -> LirFunction {
        self.lowered_function.take().unwrap()
    }

    /// Invalidate [`LirFunction`].
    pub fn invalidate_lowered_function(&mut self) {
        self.lowered_function = None;
    }

    /// Set [`StaticCallInfo`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`StaticCallInfo`] is already set.
    pub fn set_static_call_info(&mut self, static_call: StaticCallInfo) {
        if self.static_call_info.is_some() {
            panic!("Existing lowered function must not be overwritten");
        }

        self.static_call_info = Some(static_call);
    }

    /// Get [`StaticCallInfo`].
    /// # Panics
    ///
    /// This function will panic, if no [`StaticCallInfo`] is currently set.
    pub fn static_call_info(&self) -> &StaticCallInfo {
        self.static_call_info.as_ref().unwrap()
    }

    /// Take [`StaticCallInfo`].
    pub fn take_static_call_info(&mut self) -> Option<StaticCallInfo> {
        self.static_call_info.take()
    }

    /// Invalidate [`StaticCallInfo`].
    pub fn invalidate_static_call_info(&mut self) {
        self.static_call_info = None;
    }

    /// Set [`StaticCallResults`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`StaticCallResults`] is already set.
    pub fn set_static_call_results(&mut self, static_call: StaticCallResults) {
        if self.static_call_results.is_some() {
            panic!("Existing lowered function must not be overwritten");
        }

        self.static_call_results = Some(static_call);
    }

    /// Get [`StaticCallResults`].
    pub fn static_call_results(&self) -> Option<&StaticCallResults> {
        self.static_call_results.as_ref()
    }

    /// Take [`StaticCallResults`].
    /// # Panics
    ///
    /// This function will panic, if no [`StaticCallResults`] is currently set.
    pub fn take_static_call_results(&mut self) -> StaticCallResults {
        self.static_call_results.take().unwrap()
    }

    /// Invalidate [`StaticCallResults`].
    pub fn invalidate_static_call_results(&mut self) {
        self.static_call_results = None;
    }

    /// Set [`DefinitionUses`].
    pub fn set_def_uses(&mut self, def_uses: DefinitionUses) {
        self.def_uses = Some(def_uses);
    }

    /// Get [`DefinitionUses`].
    /// # Panics
    ///
    /// This function will panic, if no [`DefinitionUses`] is currently set.
    pub fn def_uses(&self) -> &DefinitionUses {
        self.def_uses.as_ref().unwrap()
    }

    /// Take [`DefinitionUses`].
    /// # Panics
    ///
    /// This function will panic, if no [`DefinitionUses`] is currently set.
    pub fn take_def_uses(&mut self) -> DefinitionUses {
        self.def_uses.take().unwrap()
    }

    /// Invalidate [`DefinitionUses`].
    pub fn invalidate_def_uses(&mut self) {
        self.def_uses = None;
    }

    /// Set [`CFG`].
    pub fn set_cfg(&mut self, cfg: CFG) {
        self.cfg = Some(cfg);
    }

    /// Get [`CFG`].
    /// # Panics
    ///
    /// This function will panic, if no [`CFG`] is currently set.
    pub fn cfg(&self) -> &CFG {
        self.cfg.as_ref().unwrap()
    }

    /// Take [`CFG`].
    /// # Panics
    ///
    /// This function will panic, if no [`CFG`] is currently set.
    pub fn take_cfg(&mut self) -> CFG {
        self.cfg.take().unwrap()
    }

    /// Invalidate [`CFG`].
    pub fn invalidate_cfg(&mut self) {
        self.cfg = None;
    }

    /// Set [`DFN`].
    pub fn set_dfn(&mut self, dfn: DFN) {
        self.dfn = Some(dfn);
    }

    /// Get [`DFN`].
    pub fn dfn(&self) -> &DFN {
        self.dfn.as_ref().unwrap()
    }

    /// Take [`DFN`].
    /// # Panics
    ///
    /// This function will panic, if no [`DFN`] is currently set.
    pub fn take_dfn(&mut self) -> DFN {
        self.dfn.take().unwrap()
    }

    /// Invalidate [`DFN`].
    pub fn invalidate_dfn(&mut self) {
        self.dfn = None;
    }

    /// Set [`DomTree`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`DomTree`] is already set.
    pub fn set_dom(&mut self, dom: DomTree) {
        self.dom = Some(dom);
    }

    /// Get [`DomTree`].
    /// # Panics
    ///
    /// This function will panic, if no [`DomTree`] is currently set.
    pub fn dom(&self) -> &DomTree {
        self.dom.as_ref().unwrap()
    }

    /// Take [`DomTree`].
    /// # Panics
    ///
    /// This function will panic, if no [`DomTree`] is currently set.
    pub fn take_dom(&mut self) -> DomTree {
        self.dom.take().unwrap()
    }

    /// Invalidate [`DomTree`].
    pub fn invalidate_dom(&mut self) {
        self.dom = None;
    }

    /// Set [`Loops`].
    pub fn set_loops(&mut self, loops: Loops) {
        self.loops = Some(loops);
    }

    /// Get [`Loops`].
    /// # Panics
    ///
    /// This function will panic, if no [`Loops`] is currently set.
    pub fn loops(&self) -> &Loops {
        self.loops.as_ref().unwrap()
    }

    /// Take [`Loops`].
    /// # Panics
    ///
    /// This function will panic, if no [`Loops`] is currently set.
    pub fn take_loops(&mut self) -> Loops {
        self.loops.take().unwrap()
    }

    /// Invalidate [`Loops`].
    pub fn invalidate_loops(&mut self) {
        self.loops = None;
    }

    /// Set [`Lifetimes`].
    pub fn set_lifetimes(&mut self, lifetimes: Lifetimes) {
        self.lifetimes = Some(lifetimes);
    }

    /// Get [`Lifetimes`].
    /// # Panics
    ///
    /// This function will panic, if no [`Lifetimes`] is currently set.
    pub fn lifetimes(&self) -> &Lifetimes {
        self.lifetimes.as_ref().unwrap()
    }

    /// Take [`Lifetimes`].
    /// # Panics
    ///
    /// This function will panic, if no [`Lifetimes`] is currently set.
    pub fn take_lifetimes(&mut self) -> Lifetimes {
        self.lifetimes.take().unwrap()
    }

    /// Invalidate [`Lifetimes`].
    pub fn invalidate_lifetimes(&mut self) {
        self.lifetimes = None;
    }

    /// Set [`AsmFunction`].
    ///
    /// # Panics
    ///
    /// This function will panic, if another [`AsmFunction`] is already set.
    pub fn set_assembly_function(&mut self, assembly_function: AsmFunction) {
        self.assembly_function = Some(assembly_function);
    }

    /// Get [`AsmFunction`].
    /// # Panics
    ///
    /// This function will panic, if no [`AsmFunction`] is currently set.
    pub fn assembly_function(&self) -> &AsmFunction {
        self.assembly_function.as_ref().unwrap()
    }

    /// Take [`AsmFunction`].
    /// # Panics
    ///
    /// This function will panic, if no [`AsmFunction`] is currently set.
    pub fn take_assembly_function(&mut self) -> AsmFunction {
        self.assembly_function.take().unwrap()
    }

    /// Invalidate [`AsmFunction`].
    pub fn invalidate_assembly_function(&mut self) {
        self.assembly_function = None;
    }
}

/// Ahead-Of-Time Compiler Interface.
pub struct Compiler {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: Bitcode,

    /// List of all lowered global variables (excluding functions)
    pub(crate) lowered_global_variables: BTreeSet<LirGlobalVariable>,

    /// Generated assembly global variables.
    pub(crate) assembly_gloabl_variables: BTreeSet<AsmGlobalVariable>,

    /// Symbol map.
    pub(crate) symbols: Symbols,

    /// Pass manager
    pub(crate) pass_manager: PassManager,

    /// Seed for deriving shared debug information.
    pub(crate) debug_info_seed: DebugInfoSeed,
}

impl Compiler {
    /// Compile file and ouput GNU assembly.
    #[cfg(feature = "std")]
    pub fn asm(bitcode: Bitcode, output: File) -> Result<(), CompilerError> {
        //
        // Create Compiler
        //

        use alloc::vec::Vec;
        let pass_manager = PassManager::default();
        let mut compiler = Self::raw(bitcode, pass_manager);
        let mut assembler = GNUAssembler::new(output);

        //
        // Write global variables
        //
        for symbol in compiler.symbols.iter() {
            // Skip all non global variables

            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Skip all external global variables
            if symbol.external() {
                continue;
            }

            let global_var = compiler
                .assembly_gloabl_variables
                .get(&symbol.id())
                .unwrap();

            if let Err(error) = assembler.process_global_variable(&compiler, global_var) {
                log::error!("Unable to output global variables: {}", error);
                return Err(CompilerError::IO(error));
            }
        }

        //
        // Execute passes for all functions
        //
        let mut states = Vec::new();
        for symbol in compiler.symbols.iter() {
            // Skip all non-function entries
            if symbol.ty() != crate::compiler::symbol::SymbolType::Function {
                continue;
            }

            // Skip all external functions
            if symbol.external() {
                if !Self::is_callable_intrinsic(symbol) {
                    continue;
                }
            }

            // Run passes
            let state = match compiler.run_passes(symbol.id()) {
                Ok(state) => state,
                Err(error) => {
                    log::error!(
                        "Unable to execute passes on \"{}\": {}",
                        symbol.identifier(),
                        error
                    );
                    return Err(error);
                }
            };

            let function = state.assembly_function();

            // Output function
            if let Err(error) = assembler.process_function(function) {
                log::error!(
                    "Unable to output function \"{}\": {}",
                    symbol.identifier(),
                    error
                );
                return Err(CompilerError::IO(error));
            }

            states.push(state);
        }

        for state in states {
            if let Some(static_call) = state.static_call_results() {
                for result in static_call.iter() {
                    let symbol = compiler.promote_temporary(result.symbol().clone());

                    let global_var = compiler
                        .assembly_gloabl_variables
                        .get(&symbol.id())
                        .unwrap();

                    if let Err(error) = assembler.process_global_variable(&compiler, global_var) {
                        log::error!("Unable to output global variables: {}", error);
                        return Err(CompilerError::IO(error));
                    }
                }
            }
        }

        Ok(())
    }

    /// Compile file and ouput relocatable object file.
    #[cfg(feature = "std")]
    pub fn obj(bitcode: Bitcode, file: File) -> Result<(), CompilerError> {
        let mut file = file;

        //
        // Create Compiler
        //

        use alloc::vec::Vec;

        use crate::assembler::assembler::ObjAssembler;

        let pass_manager = PassManager::default();
        let mut compiler = Self::raw(bitcode, pass_manager);

        let mut assembler = ObjAssembler::new();

        //
        // Assemble global variables
        //
        for global_var in compiler.assembly_gloabl_variables.iter() {
            assembler.global_variable(global_var);
        }

        //
        // Assemble functions
        //

        // Execute passes for all functions
        let mut states = Vec::new();
        for symbol in compiler.symbols.iter() {
            // Skip all non-function entries
            if symbol.ty() != crate::compiler::symbol::SymbolType::Function {
                continue;
            }

            // Skip all external functions
            if symbol.external() {
                if !Self::is_callable_intrinsic(symbol) {
                    continue;
                }
            }

            // Run passes
            let state = match compiler.run_passes(symbol.id()) {
                Ok(state) => state,
                Err(error) => {
                    log::error!(
                        "Unable to execute passes on \"{}\": {}",
                        symbol.identifier(),
                        error
                    );
                    return Err(error);
                }
            };

            states.push(state);
        }

        // Assemble function
        for state in states.iter_mut() {
            if let Some(static_call_results) = state.static_call_results() {
                for static_call in static_call_results.iter() {
                    let tmp_symbol = static_call.symbol();
                    let symbol = compiler.promote_temporary(tmp_symbol.clone());

                    let global_var = compiler
                        .assembly_gloabl_variables
                        .get(&symbol.id())
                        .unwrap();

                    assembler.global_variable(global_var);
                }
            }

            let function = state.take_assembly_function();
            assembler.function(&function);
        }

        //
        // Write resulting ELF to file
        //
        let mut elf = assembler.generate(&compiler);
        let buffer = elf.serialize();
        if let Err(error) = file.write_all(buffer.as_slice()) {
            log::error!("Unable to write ELF to file: {}", error);
            return Err(CompilerError::IO(error));
        }

        Ok(())
    }

    /// Create a default [`Compiler`] instance.
    pub fn new(bitcode: Bitcode) -> Self {
        let pass_manager = PassManager::default();
        Self::raw(bitcode, pass_manager)
    }

    /// Create a new [`Compiler`] instance.
    fn raw(bitcode: Bitcode, pass_manager: PassManager) -> Self {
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
            pass_manager,
            debug_info_seed: DebugInfoSeed::new(),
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

        compiler
    }

    /// Promote [`TemporarySymbol`] to [`Symbol`].
    pub fn promote_temporary(&mut self, tmp_symbol: TemporarySymbol) -> Symbol {
        let symbol = self.symbols.promote_temporary(tmp_symbol);

        match symbol.ty() {
            SymbolType::GlobalVariable => {
                // Generate lowered global variable
                let initializer = Box::new(LirOperand::Null(symbol.size() as _));
                let lir_global_var = LirGlobalVariable::new(
                    symbol.identifier().to_string(),
                    symbol.clone(),
                    symbol.size() as _,
                    symbol.alignment() as _,
                    initializer,
                    symbol.constant(),
                    symbol.global(),
                    symbol.external(),
                );

                let unique = self.lowered_global_variables.insert(lir_global_var.clone());
                assert!(unique);

                // Generate assembled global variable
                let initializer = AsmOperand::Null(symbol.size() as _);
                let asm_global_var = AsmGlobalVariable::new(symbol.clone(), initializer);

                let unique = self.assembly_gloabl_variables.insert(asm_global_var);
                assert!(unique);
            }
            SymbolType::Function => todo!(),
        };

        symbol
    }

    /// Run all registered [`Pass`](crate::passes::pass::Pass) on [`SymbolID`].
    pub fn run_passes(&self, symbol: SymbolID) -> Result<CompilerState, CompilerError> {
        let mut compiler_state = CompilerState::new();
        match self
            .pass_manager
            .run_passes(symbol, self, &mut compiler_state)
        {
            Ok(_) => Ok(compiler_state),
            Err(error) => Err(CompilerError::PassError(error)),
        }
    }

    /// Check if [`Symbol`] is a callable intrinsic.
    pub fn is_callable_intrinsic(symbol: &Symbol) -> bool {
        let identifier = symbol.identifier();
        if !identifier.starts_with("llvm.") {
            return false;
        }

        let cmd = &identifier[5..];
        if cmd.starts_with("dbg") || cmd.starts_with("lifetime") || cmd.starts_with("va_") {
            return false;
        }

        return true;
    }
}
