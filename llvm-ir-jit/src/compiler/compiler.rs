//! Just-In-Time and Ahead-Of-Time Compiler.

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
use std::{
    fs::File,
    io::Error as IOError,
    io::Write as IOWrite,
    sync::{Arc, Mutex},
};

#[cfg(feature = "std")]
use crate::{
    compiler::elf::ELF, jit::assembler::Assembler, passes::transformations::assembly::AssemblyPass,
};

use core::error::Error;

use alloc::fmt;
use alloc::{collections::BTreeSet, vec};

use crate::assembly::function::Function as AsmFunction;
use crate::assembly::global_variable::GlobalVariable as AsmGlobalVariable;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::Symbols;
use crate::debug::state::Seed as DebugInfoSeed;
use crate::jit::assembler::AssemblerError;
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

use llvm_ir_parser::bitcode::instructions::instruction::Instruction;
use llvm_ir_parser::bitcode::{bitcode::Bitcode, operand::Operand};

#[cfg(feature = "spectrev1-mitigation")]
use core::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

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
pub struct CompilerFnState {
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

    #[cfg(feature = "spectrev1-mitigation")]
    spectrev1_mitigation: bool,
}

impl CompilerFnState {
    /// Create new [`CompilerFnState`] instance.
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

            #[cfg(feature = "spectrev1-mitigation")]
            spectrev1_mitigation: false,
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
    pub fn set_def_uses(&mut self, def_uses: DefinitionUses) {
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
    pub fn set_cfg(&mut self, cfg: CFG) {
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
    pub fn set_dfn(&mut self, dfn: DFN) {
        self.dfn = Some(dfn);
    }

    /// Get [`DFN].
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
    pub fn set_loops(&mut self, loops: Loops) {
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
    pub fn set_lifetimes(&mut self, lifetimes: Lifetimes) {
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

    #[cfg(feature = "spectrev1-mitigation")]
    /// Enable/disable SpectreV1 mitigations
    pub fn set_spectrev1_mitigation_enabled(&mut self, enabled: bool) -> bool {
        let prev = self.spectrev1_mitigation;
        self.spectrev1_mitigation = enabled;
        prev
    }

    #[cfg(feature = "spectrev1-mitigation")]
    /// Check if SpectreV1 mitigations are enabled
    pub fn is_spectrev1_mitigation_enabled(&self) -> bool {
        self.spectrev1_mitigation
    }
}

/// [`Compiler`] Configuration options.
#[derive(Debug, Clone, Default)]
pub struct CompilerConfiguration {
    #[cfg(feature = "spectrev1-mitigation")]
    /// Mitigate SpectreV1 CPU bug(s).
    pub spectrev1_mitigation: bool,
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

    #[cfg(feature = "spectrev1-mitigation")]
    spectrev1_mitigation: AtomicBool,
}

impl Compiler {
    /// Compile file and ouput GNU assembly.
    #[cfg(feature = "std")]
    pub fn asm(
        bitcode: Bitcode,
        output: File,
        config: &CompilerConfiguration,
    ) -> Result<(), CompilerError> {
        let file = Arc::new(Mutex::new(output));

        //
        // Create Compiler
        //
        let pass_manager = PassManager::aot_asm(file.clone());
        let compiler = Self::raw(bitcode, pass_manager, config);

        //
        // Write global variables
        //
        if let Err(error) = AssemblyPass::output_global_variables(&compiler, file.clone()) {
            log::error!("Unable to output global variables: {}", error);
            return Err(CompilerError::PassError(error));
        }

        //
        // Write functions
        //

        // Execute passes for all functions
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

            if let Err(error) = compiler.run_passes(symbol.id()) {
                log::error!(
                    "Unable to execute passes on \"{}\": {}",
                    symbol.identifier(),
                    error
                );
                return Err(error);
            }
        }

        Ok(())
    }

    /// Compile file and ouput relocatable object file.
    #[cfg(feature = "std")]
    pub fn obj(
        bitcode: Bitcode,
        file: File,
        config: &CompilerConfiguration,
    ) -> Result<(), CompilerError> {
        let mut file = file;

        //
        // Create Compiler
        //

        use alloc::vec::Vec;

        let pass_manager = PassManager::default();
        let compiler = Self::raw(bitcode, pass_manager, config);

        let mut elf = ELF::new();

        //
        // Assemble global variables
        //
        Assembler::global_variables(
            &compiler,
            compiler.assembly_gloabl_variables.iter(),
            &mut elf,
        );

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
            let mut state = match compiler.run_passes(symbol.id()) {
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

            states.push(state.take_assembly_function());
        }
        Assembler::functions(&compiler, states.iter(), &mut elf);

        //
        // Write resulting ELF to file
        //
        let buffer = elf.serialize();
        if let Err(error) = file.write_all(buffer.as_slice()) {
            log::error!("Unable to write ELF to file: {}", error);
            return Err(CompilerError::IO(error));
        }

        Ok(())
    }

    /// Create a default [`Compiler`] instance.
    pub fn new(bitcode: Bitcode, config: &CompilerConfiguration) -> Self {
        let pass_manager = PassManager::default();
        Self::raw(bitcode, pass_manager, config)
    }

    /// Create a new [`Compiler`] instance.
    #[allow(unused_variables)]
    fn raw(bitcode: Bitcode, pass_manager: PassManager, config: &CompilerConfiguration) -> Self {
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

            #[cfg(feature = "spectrev1-mitigation")]
            spectrev1_mitigation: AtomicBool::new(config.spectrev1_mitigation),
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

    /// Run all registered [`Pass`](crate::passes::pass::Pass) on [`SymbolID`].
    pub fn run_passes(&self, symbol: SymbolID) -> Result<CompilerFnState, CompilerError> {
        let mut compiler_state = CompilerFnState::new();

        #[cfg(feature = "spectrev1-mitigation")]
        {
            compiler_state.spectrev1_mitigation = self.is_spectrev1_mitigation_enabled();
        }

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

    /// Execute `f` for every from `symbol` reachable function.
    ///
    /// Call `f` with the [`SymbolID`] of every from `symbol` reachable function symbol along with
    /// a boolean flag whether symbol was reached indirectly.
    pub fn for_each_reachable_function_symbol_id<
        Callback: FnMut(SymbolID, bool),
        Filter: FnMut(SymbolID, bool) -> bool,
    >(
        &self,
        symbol: SymbolID,
        callback: Callback,
        filter: Filter,
    ) {
        let mut callback = callback;
        let mut filter = filter;
        let caller_symbol_id = symbol;

        let mut reachable = BTreeSet::new();
        let mut indirect_reachable = BTreeSet::new();

        reachable.insert(caller_symbol_id);
        callback(caller_symbol_id, false);

        let mut working_set = vec![caller_symbol_id];

        while let Some(caller_symbol_id) = working_set.pop() {
            let indirect = indirect_reachable.contains(&caller_symbol_id);

            // Get symbol
            let caller_symbol = self.symbols.get_by_id(caller_symbol_id);

            // Try to find associated function (if declaration, skip entry)
            let function = match self
                .bitcode
                .functions
                .iter()
                .find(|function| function.identifier == caller_symbol.identifier())
            {
                Some(function) => function,
                None => continue,
            };

            for basic_blocks in function.basic_blocks.iter() {
                for instruction in basic_blocks.instructions.iter() {
                    if let Instruction::Call(call) = &**instruction {
                        match &call.func {
                            Operand::Function(weak_reference) => {
                                let callee = weak_reference.upgrade().unwrap();
                                let callee_symbol =
                                    match self.symbols.get_by_identifier(&callee.identifier) {
                                        Some(callee_symbol) => callee_symbol,
                                        None => continue,
                                    };
                                let callee_symbol_id = callee_symbol.id();

                                if filter(callee_symbol_id, indirect) {
                                    continue;
                                }

                                let unprocessed = match indirect {
                                    true => {
                                        if !reachable.contains(&callee_symbol_id) {
                                            indirect_reachable.insert(callee_symbol_id)
                                        } else {
                                            false
                                        }
                                    }
                                    false => {
                                        if !indirect_reachable.contains(&callee_symbol_id) {
                                            reachable.insert(callee_symbol_id)
                                        } else {
                                            false
                                        }
                                    }
                                };

                                if unprocessed {
                                    callback(callee_symbol_id, indirect);
                                    working_set.push(callee_symbol_id);
                                }
                            }
                            Operand::LocalVariable(_) | Operand::GlobalVariable(_) => {
                                for callee in self.bitcode.functions.iter() {
                                    if callee.fn_ty != call.ty {
                                        continue;
                                    }

                                    let callee_symbol =
                                        match self.symbols.get_by_identifier(&callee.identifier) {
                                            Some(callee_symbol) => callee_symbol,
                                            None => continue,
                                        };
                                    let callee_symbol_id = callee_symbol.id();

                                    if filter(callee_symbol_id, true) {
                                        continue;
                                    }

                                    let unprocessed = match reachable.contains(&callee_symbol_id) {
                                        true => false,
                                        false => indirect_reachable.insert(callee_symbol_id),
                                    };

                                    if unprocessed {
                                        callback(callee_symbol_id, true);
                                        working_set.push(callee_symbol_id);
                                    }
                                }
                            }
                            Operand::Constant(_) => {
                                // Nothing to do here!
                            }
                            Operand::Metadata(_) => {
                                // Nothing to do here!
                            }
                        }
                    }
                }
            }
        }

        assert!(reachable.is_disjoint(&indirect_reachable));
    }

    #[cfg(feature = "spectrev1-mitigation")]
    /// Enable/disable SpectreV1 mitigations
    pub fn set_spectrev1_mitigation_enabled(&self, enabled: bool) -> bool {
        self.spectrev1_mitigation
            .swap(enabled, AtomicOrdering::Relaxed)
    }

    #[cfg(feature = "spectrev1-mitigation")]
    /// Check if SpectreV1 mitigations are enabled
    pub fn is_spectrev1_mitigation_enabled(&self) -> bool {
        self.spectrev1_mitigation.load(AtomicOrdering::Relaxed)
    }
}
