//! Just-In-Time and Ahead-Of-Time Compiler.

use core::error::Error;
use core::ffi::c_int;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::fmt;
use alloc::vec::Vec;

use crate::alloc::string::ToString;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembler::assembler::AssemblerError;
use crate::assembly::function::Function as AsmFunction;
use crate::assembly::global_variable::GlobalVariable as AsmGlobalVariable;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction as AsmInstruction;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Symbol as AsmSymbol;
use crate::assembly::operand::SymbolID;
use crate::compiler::symbol::Symbols;
use crate::debug::elf::ELF;
use crate::debug::state::State as DebugState;
use crate::lowered::basic_block::BasicBlockID;
use crate::lowered::function::Function as LirFunction;
use crate::lowered::function::FunctionIndex as LirFunctionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::GlobalVariable as LirGlobalVariable;
use crate::lowered::position::Position;
use crate::passes::analysis::cfg::CFG;
use crate::passes::analysis::def_use::DefinitionUses;
use crate::passes::analysis::dfn::DFN;
use crate::passes::analysis::dom::DomTree;
use crate::passes::analysis::lifetime::Lifetimes;
use crate::passes::analysis::loops::Loops;
use crate::passes::manager::PassManager;
use crate::passes::pass::PassError;
use crate::passes::pass::PassTarget;
use crate::utils::write::Write;

use llvm_ir_parser::bitcode::bitcode;

/// Just-In-Time and Ahead-Of-Time Compiler.
#[derive(Debug)]
pub struct Compiler<Alloc: Allocator, Asm: Assembler<Alloc>> {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: bitcode::Bitcode,

    /// List of all lowered global variables (excluding functions)
    pub(crate) lowered_global_variables: BTreeSet<LirGlobalVariable>,

    /// List of all lowred functions
    pub(crate) lowered_functions: BTreeSet<LirFunction>,

    /// Definition-Uses for each function
    pub(crate) def_uses: BTreeMap<LirFunctionIndex, DefinitionUses>,

    /// CFGs for each function
    pub(crate) cfgs: BTreeMap<LirFunctionIndex, CFG>,

    /// DFNs for each function
    pub(crate) dfn: BTreeMap<LirFunctionIndex, DFN>,

    /// DOMs for each function
    pub(crate) doms: BTreeMap<LirFunctionIndex, DomTree>,

    /// Identified loops for each function
    pub(crate) loops: BTreeMap<LirFunctionIndex, Loops>,

    /// Lifetime information for each function
    pub(crate) lifetimes: BTreeMap<LirFunctionIndex, Lifetimes>,

    /// Generated assembly functions.
    pub(crate) assembly_functions: BTreeSet<AsmFunction>,

    /// Generated assembly global variables.
    pub(crate) assembly_gloabl_variables: BTreeSet<AsmGlobalVariable>,

    /// Generated assembly variables and functions.
    pub(crate) assembly_symbols: BTreeSet<AsmSymbol>,

    /// State of the debugging information.
    pub(crate) debug_state: DebugState,

    /// Symbol map.
    pub(crate) symbols: Symbols,

    /// Assembler.
    pub(crate) assembler: Asm,
    allocator: PhantomData<Alloc>,
}

/// Errors related to Just-In-Time compiling.
#[derive(Debug, PartialEq, Eq)]
pub enum CompilerError {
    /// Error during related to pass execution.
    PassError(PassError),
    /// Error during related to pass execution.
    AssemblerError(AssemblerError),
}

impl fmt::Display for CompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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

impl<'a, Alloc: Allocator, Asm: Assembler<Alloc>> Compiler<Alloc, Asm> {
    /// Create a new [`Compiler`] instance.
    pub fn new(bitcode: bitcode::Bitcode, allocator: Alloc) -> Result<Self, CompilerError> {
        let mut symbols = Symbols::new();
        for global_var in bitcode.global_variables.iter().cloned() {
            symbols.register_global_variable(global_var);
        }
        for function in bitcode.declared_functions.iter().cloned() {
            symbols.register_function(function);
        }

        let jit = Self {
            bitcode,
            lowered_global_variables: BTreeSet::new(),
            lowered_functions: BTreeSet::new(),
            def_uses: BTreeMap::new(),
            cfgs: BTreeMap::new(),
            dfn: BTreeMap::new(),
            doms: BTreeMap::new(),
            loops: BTreeMap::new(),
            lifetimes: BTreeMap::new(),
            assembly_functions: BTreeSet::new(),
            assembly_gloabl_variables: BTreeSet::new(),
            assembly_symbols: BTreeSet::new(),
            debug_state: DebugState::new(),
            symbols,
            assembler: Assembler::new(allocator),
            allocator: PhantomData,
        };

        Ok(jit)
    }

    /// Add a new [`LirGlobalVariable`].
    ///
    /// * `force`: Allow overwriting existing entries
    pub fn add_global_variable(&mut self, global_symbol: LirGlobalVariable, force: bool) {
        if !self.lowered_global_variables.insert(global_symbol) && !force {
            panic!();
        }
    }

    /// Add a new [`LirFunction`].
    ///
    /// * `force`: Allow overwriting existing entries
    pub fn add_function(&mut self, function: LirFunction, force: bool) {
        if !self.lowered_functions.insert(function) && !force {
            panic!();
        }
    }

    /// Dump lowered instructions using `Writer`.
    pub fn dump_lowered_code<Writer: Write>(&self, writer: &mut Writer) {
        for lowered_symbol in &self.lowered_global_variables {
            write!(writer, "{}", lowered_symbol).unwrap();
        }

        for lowered_function in &self.lowered_functions {
            write!(writer, "{}", lowered_function).unwrap();
        }
    }

    /// Dump control-flow graphs using `Writer` in [dot](https://www.graphviz.org/doc/info/lang.html) format.
    pub fn dump_cfgs<Writer: Write>(&self, writer: &mut Writer) {
        writeln!(writer, "digraph G {{").unwrap();
        for function in &self.lowered_functions {
            let cfg = self.cfgs.get(&function.get_idx()).unwrap();

            writeln!(writer, "  subgraph function_{} {{", function.identifier()).unwrap();
            writeln!(writer, "    style=filled;").unwrap();
            writeln!(writer, "    color=lightgrey;").unwrap();
            writeln!(writer, "    node [shape=record]").unwrap();

            writeln!(
                writer,
                "    {}_ENTRY [shape=Mdiamond, label=\"ENTRY\\n{}\"];",
                function.identifier(),
                function.identifier()
            )
            .unwrap();
            writeln!(
                writer,
                "    {}_EXIT [shape=Msquare, label=\"EXIT\"];",
                function.identifier()
            )
            .unwrap();
            for basic_block in function.regular_basic_blocks() {
                let mut instructions = Vec::new();
                instructions.push(alloc::format!(
                    "{:04} {}:",
                    basic_block.label().get_idx(),
                    basic_block.label()
                ));
                for phi in basic_block.phi() {
                    instructions.push(alloc::format!("{:04} {}:", phi.get_idx(), phi));
                }
                for instruction in basic_block.instructions() {
                    instructions.push(alloc::format!(
                        "{:04} {}",
                        instruction.get_idx(),
                        instruction
                    ));
                }

                writeln!(
                    writer,
                    "    {}_{} [label=\"{}\\l | {}\\l\"];",
                    function.identifier(),
                    basic_block.get_id(),
                    basic_block.get_id(),
                    instructions.join("\\l")
                )
                .unwrap();
            }
            writeln!(writer, "").unwrap();

            for (pred, succs) in cfg.successors.iter() {
                for succ in succs {
                    writeln!(
                        writer,
                        "    {}_{} -> {}_{};",
                        function.identifier(),
                        pred,
                        function.identifier(),
                        succ
                    )
                    .unwrap();
                }
            }
            writeln!(writer, "").unwrap();

            writeln!(writer, "    label = \"{}\";", function.identifier()).unwrap();
            writeln!(writer, "  }}").unwrap();
        }
        writeln!(writer, "}}").unwrap();
    }

    /// Dump depth-first search results using `Writer` in [dot](https://www.graphviz.org/doc/info/lang.html) format.
    pub fn dump_dfn<Writer: Write>(&self, writer: &mut Writer) {
        writeln!(writer, "digraph G {{").unwrap();
        for function in &self.lowered_functions {
            let cfg = self.cfgs.get(&function.get_idx()).unwrap();
            let dfn = self.dfn.get(&function.get_idx()).unwrap();

            writeln!(writer, "  subgraph function_{} {{", function.identifier()).unwrap();
            writeln!(writer, "    style=filled;").unwrap();
            writeln!(writer, "    color=lightgrey;").unwrap();
            writeln!(writer, "    node [shape=record]").unwrap();

            writeln!(
                writer,
                "    {}_ENTRY [shape=Mdiamond, label=\"ENTRY (DFN: {})\\n{}\"];",
                function.identifier(),
                dfn.get_in_order_num(BasicBlockID::ENTRY),
                function.identifier()
            )
            .unwrap();
            writeln!(
                writer,
                "    {}_EXIT [shape=Msquare, label=\"EXIT (DFN: {})\"];",
                function.identifier(),
                dfn.get_in_order_num(BasicBlockID::EXIT)
            )
            .unwrap();
            for basic_block in function.regular_basic_blocks() {
                let mut instructions = Vec::new();
                instructions.push(alloc::format!(
                    "{:04} {}:",
                    basic_block.label().get_idx(),
                    basic_block.label()
                ));
                for phi in basic_block.phi() {
                    instructions.push(alloc::format!("{:04} {}:", phi.get_idx(), phi));
                }
                for instruction in basic_block.instructions() {
                    instructions.push(alloc::format!(
                        "{:04} {}",
                        instruction.get_idx(),
                        instruction
                    ));
                }

                writeln!(
                    writer,
                    "    {}_{} [label=\"{} (DFN: {})\\l | {}\\l\"];",
                    function.identifier(),
                    basic_block.get_id(),
                    basic_block.get_id(),
                    dfn.get_in_order_num(basic_block.get_id()),
                    instructions.join("\\l")
                )
                .unwrap();
            }
            writeln!(writer, "").unwrap();

            for (pred, succs) in cfg.successors.iter() {
                for succ in succs {
                    writeln!(
                        writer,
                        "    {}_{} -> {}_{};",
                        function.identifier(),
                        pred,
                        function.identifier(),
                        succ
                    )
                    .unwrap();
                }
            }
            writeln!(writer, "").unwrap();

            writeln!(writer, "    label = \"{}\";", function.identifier()).unwrap();
            writeln!(writer, "  }}").unwrap();
        }
        writeln!(writer, "}}").unwrap();
    }

    /// Dump dominator tree using `Writer` in [dot](https://www.graphviz.org/doc/info/lang.html) format.
    pub fn dump_dom<Writer: Write>(&self, writer: &mut Writer) {
        writeln!(writer, "digraph G {{").unwrap();
        for function in &self.lowered_functions {
            let dom = self.doms.get(&function.get_idx()).unwrap();

            writeln!(writer, "  subgraph function_{} {{", function.identifier()).unwrap();
            writeln!(writer, "    style=filled;").unwrap();
            writeln!(writer, "    color=lightgrey;").unwrap();
            writeln!(writer, "    node [shape=record]").unwrap();

            writeln!(
                writer,
                "    {}_ENTRY [shape=Mdiamond, label=\"ENTRY\\n{}\"];",
                function.identifier(),
                function.identifier()
            )
            .unwrap();
            writeln!(
                writer,
                "    {}_EXIT [shape=Msquare, label=\"EXIT\"];",
                function.identifier()
            )
            .unwrap();
            for basic_block in function.regular_basic_blocks() {
                let mut instructions = Vec::new();
                instructions.push(alloc::format!(
                    "{:04} {}:",
                    basic_block.label().get_idx(),
                    basic_block.label()
                ));
                for phi in basic_block.phi() {
                    instructions.push(alloc::format!("{:04} {}:", phi.get_idx(), phi));
                }
                for instruction in basic_block.instructions() {
                    instructions.push(alloc::format!(
                        "{:04} {}",
                        instruction.get_idx(),
                        instruction
                    ));
                }

                writeln!(
                    writer,
                    "    {}_{} [label=\"{}\\l | {}\\l\"];",
                    function.identifier(),
                    basic_block.get_id(),
                    basic_block.get_id(),
                    instructions.join("\\l")
                )
                .unwrap();
            }
            writeln!(writer, "").unwrap();

            for (bb, idom) in dom.idoms.iter() {
                writeln!(
                    writer,
                    "    {}_{} -> {}_{};",
                    function.identifier(),
                    idom,
                    function.identifier(),
                    bb
                )
                .unwrap();
            }
            writeln!(writer, "").unwrap();

            writeln!(writer, "    label = \"{}\";", function.identifier()).unwrap();
            writeln!(writer, "  }}").unwrap();
        }
        writeln!(writer, "}}").unwrap();
    }

    /// Dump lifetime using `Writer` in [dot](https://www.graphviz.org/doc/info/lang.html) format.
    pub fn dump_lifetimes<Writer: Write>(&self, writer: &mut Writer) {
        writeln!(writer, "digraph html {{").unwrap();
        for function in &self.lowered_functions {
            writeln!(writer, "  {} [shape=none, margin=0, label=<<TABLE BORDER=\"0\" CELLBORDER=\"1\" CELLSPACING=\"0\" CELLPADDING=\"4\">", function.identifier()).unwrap();

            let lifetimes = self.lifetimes.get(&function.get_idx()).unwrap();

            // Dump label and phi functions
            for basic_block in function.regular_basic_blocks() {
                // Dump label
                writeln!(writer, "    <TR>").unwrap();
                writeln!(
                    writer,
                    "      <TD align=\"left\">{:04} {}</TD>",
                    basic_block.label().get_idx(),
                    basic_block.label()
                )
                .unwrap();

                // Dump live variables
                let mut live_operands = Vec::new();
                for lifetime in lifetimes.iter() {
                    if lifetime
                        .ranges()
                        .iter()
                        .any(|range| range.contains(&basic_block.first_position()))
                    {
                        live_operands.push(lifetime.get_virtual_register());
                    }
                }
                writeln!(
                    writer,
                    "      <TD>[{}]</TD>",
                    live_operands
                        .iter()
                        .map(|var| var.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
                .unwrap();

                // Dump phi functions
                writeln!(
                    writer,
                    "      <TD>[{}]</TD>",
                    basic_block
                        .phi()
                        .map(|phi| phi.to_string())
                        .collect::<Vec<_>>()
                        .join("\\l")
                )
                .unwrap();
                writeln!(writer, "    </TR>").unwrap();

                // Dump instructions
                for instruction in basic_block.instructions() {
                    writeln!(writer, "    <TR>").unwrap();
                    writeln!(
                        writer,
                        "      <TD align=\"left\">{:04} {}</TD>",
                        instruction.get_idx(),
                        instruction
                    )
                    .unwrap();

                    // Dump live variables
                    let position = Position::new(
                        function.get_idx(),
                        basic_block.get_id(),
                        instruction.get_idx(),
                    );
                    let mut live_operands = Vec::new();
                    for lifetime in lifetimes.iter() {
                        if lifetime
                            .ranges()
                            .iter()
                            .any(|range| range.contains(&position))
                        {
                            live_operands.push(lifetime.get_virtual_register());
                        }
                    }
                    writeln!(
                        writer,
                        "      <TD>[{}]</TD>",
                        live_operands
                            .iter()
                            .map(|var| var.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                    .unwrap();
                    writeln!(writer, "    </TR>").unwrap();
                }
            }
            writeln!(writer, "  </TABLE>>];").unwrap();
        }
        writeln!(writer, "}}").unwrap();
    }

    fn dump_operand<Writer: Write>(&self, writer: &mut Writer, operand: &Operand) {
        match operand {
            crate::assembly::operand::Operand::Immediate(immediate) => match immediate {
                crate::assembly::operand::Immediate::Immediate8(immediate) => {
                    writeln!(writer, ".byte {}", immediate).unwrap()
                }
                crate::assembly::operand::Immediate::Immediate16(immediate) => {
                    writeln!(writer, ".value {}", immediate).unwrap()
                }
                crate::assembly::operand::Immediate::Immediate32(immediate) => {
                    writeln!(writer, ".long {}", immediate).unwrap()
                }
                crate::assembly::operand::Immediate::Immediate64(immediate) => {
                    writeln!(writer, ".quad {}", immediate).unwrap()
                }
            },
            crate::assembly::operand::Operand::Memory(memory) => {
                match (&memory.symbol, &memory.displacement) {
                    (Some(symbol), Some(displacement)) => {
                        let displacement: i64 = (*displacement).try_into().unwrap();
                        writeln!(writer, ".quad {}{:+}", symbol.identifier(), displacement).unwrap()
                    }
                    (Some(symbol), None) => writeln!(writer, ".quad {}", symbol).unwrap(),
                    _ => todo!(),
                };
            }
            crate::assembly::operand::Operand::Symbol(symbol_id) => {
                let symbol = self.assembly_symbols.get(symbol_id).unwrap();
                writeln!(writer, ".quad {}", symbol.identifier()).unwrap();
            }
            crate::assembly::operand::Operand::String(string) => {
                write!(writer, ".byte ").unwrap();
                let len = string.len();
                assert!(len != 0);
                let mut characters = string.chars().peekable();
                while let Some(character) = characters.next() {
                    write!(writer, "0x{:02x}", character as u8).unwrap();
                    if characters.peek().is_some() {
                        write!(writer, ", ").unwrap();
                    }
                }
                writeln!(writer, "").unwrap();
            }
            crate::assembly::operand::Operand::Null(size) => {
                if *size > 0 {
                    writeln!(writer, ".zero {}", size).unwrap()
                }
            }
            crate::assembly::operand::Operand::Blob(operands) => {
                for operand in operands {
                    self.dump_operand(writer, operand)
                }
            }
            _ => panic!("Expected immediate, memory, or symbol as initializer of global variable"),
        }
    }

    /// Dump assembler (in AT&T syntax).
    pub fn dump_asm<Writer: Write>(&self, writer: &mut Writer) {
        // Dump debug locations
        for (file_name, file_no) in self.debug_state.files() {
            writeln!(writer, ".file {} \"{}\"", file_no, file_name).unwrap();
        }

        // Dump globally visible symbols
        for global_var in self.assembly_symbols.iter() {
            if global_var.global() {
                writeln!(writer, ".global {}", global_var.identifier()).unwrap();
            }
        }
        writeln!(writer, "").unwrap();

        // Dump read-only global symbols
        writeln!(writer, ".section .rodata").unwrap();
        for global_var in self.assembly_gloabl_variables.iter() {
            // Check if non-external symbol
            if global_var.is_external() {
                continue;
            }
            // Check if constant symbol
            if !global_var.is_constant() {
                continue;
            }

            let symbol = self.assembly_symbols.get(&global_var.id()).unwrap();

            writeln!(writer, ".align {}", symbol.alignment()).unwrap();
            writeln!(writer, "{}:", global_var.identifier()).unwrap();
            self.dump_operand(writer, global_var.initializer());
        }
        writeln!(writer, "").unwrap();

        // Dump zero-initialized global symbols
        writeln!(writer, ".section .bss").unwrap();
        for global_var in self.assembly_gloabl_variables.iter() {
            // Check if non-external symbol
            if global_var.is_external() {
                continue;
            }
            // Check if non-constant symbol
            if global_var.is_constant() {
                continue;
            }
            // Check if zero initialized symbol symbol
            if !matches!(global_var.initializer(), Operand::Null(_)) {
                continue;
            }

            let symbol = self.assembly_symbols.get(&global_var.id()).unwrap();

            writeln!(writer, ".align {}", symbol.alignment()).unwrap();
            writeln!(writer, "{}:", global_var.identifier()).unwrap();
            self.dump_operand(writer, global_var.initializer());
        }
        writeln!(writer, "").unwrap();

        // Dump remaining global symbols
        writeln!(writer, ".section .data").unwrap();
        for global_var in self.assembly_gloabl_variables.iter() {
            // Check if non-external symbol
            if global_var.is_external() {
                continue;
            }
            // Check if non-constant symbol
            if global_var.is_constant() {
                continue;
            }
            // Check if non-zero-initialized symbol symbol
            if matches!(global_var.initializer(), Operand::Null(_)) {
                continue;
            }

            let symbol = self.assembly_symbols.get(&global_var.id()).unwrap();

            writeln!(writer, ".align {}", symbol.alignment()).unwrap();
            writeln!(writer, "{}:", global_var.identifier()).unwrap();
            self.dump_operand(writer, global_var.initializer());
        }
        writeln!(writer, "").unwrap();

        // Dump functions
        writeln!(writer, ".section .text").unwrap();
        for func in self.assembly_functions.iter() {
            if let Some(debug_loc) = func.get_debug_loc() {
                writeln!(writer, "{}", debug_loc).unwrap();
            }
            writeln!(writer, "{}:", func.identifier()).unwrap();

            for basic_block in func.basic_blocks() {
                for instruction in basic_block.instructions() {
                    match instruction {
                        AsmInstruction::Label(_) => {
                            writeln!(writer, "  {}:", instruction).unwrap();
                        }
                        instruction => {
                            if let Some(debug_loc) = instruction.get_debug_loc() {
                                writeln!(writer, "    {}", debug_loc).unwrap();
                            }
                            writeln!(writer, "    {}", instruction).unwrap();
                        }
                    }
                }
            }

            writeln!(writer, "").unwrap();
        }
    }
    fn filter_external(identifier: &str) -> bool {
        if identifier == "llvm.dbg.declare" {
            return true;
        }

        if identifier == "llvm.dbg.label" {
            return true;
        }

        if identifier == "llvm.va_start" {
            return true;
        }

        if identifier == "llvm.va_end" {
            return true;
        }

        if identifier.starts_with("llvm.lifetime") {
            return true;
        }

        if !identifier.starts_with("llvm.") {
            return true;
        }

        return false;
    }

    /// Perform dry run and save result as [`ELF`] files.
    pub fn compile<'b>(
        &mut self,
        pass_manager: &mut PassManager<'b, Alloc, Asm>,
    ) -> Result<BTreeMap<&str, ELF>, CompilerError>
    where
        Alloc: 'b,
        Asm: 'b,
    {
        let mut elfs = BTreeMap::new();
        let mut targets = Vec::new();
        for function in self.bitcode.declared_functions.iter() {
            if function.prototype && Self::filter_external(function.identifier.as_str()) {
                continue;
            }

            targets.push(PassTarget::Bitcode(function.identifier.clone()));
        }

        for target in targets {
            if let Err(error) = pass_manager.run_passes(target, self) {
                log::error!("Unable to execute pass_manager: {}", error);
                return Err(CompilerError::PassError(error));
            };
        }

        // Prepare global function pointer table
        let jit_ptr: NonNull<Self> = NonNull::new(self as _).unwrap();
        let pass_manager_ptr: NonNull<PassManager<'b, Alloc, Asm>> =
            NonNull::new(pass_manager as _).unwrap();
        let compile_ptr: NonNull<fn(*mut Compiler<Alloc, Asm>, u64)> =
            NonNull::new(compile::<Alloc, Asm> as _).unwrap();
        let mut functions = Vec::new();
        for symbol in self.assembly_symbols.iter() {
            if !symbol.is_function() {
                continue;
            }

            if symbol.external() && Self::filter_external(symbol.identifier()) {
                continue;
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

        for function in self.assembly_functions.iter().filter(|function| {
            !function.is_external() || !Self::filter_external(function.identifier())
        }) {
            if let Err(error) = self.assembler.assemble_function(function) {
                log::error!("Unable to assemble function: {}", error);
                return Err(CompilerError::AssemblerError(error));
            };

            let elf = self.assembler.as_elf(self, function.id()).unwrap();
            elfs.insert(function.identifier(), elf);
        }

        Ok(elfs)
    }

    /// Perform dry run without executing any code - only execute passes.
    pub fn dry_run<'b>(
        &mut self,
        pass_manager: &mut PassManager<'b, Alloc, Asm>,
    ) -> Result<(), CompilerError>
    where
        Alloc: 'b,
        Asm: 'b,
    {
        let mut targets = Vec::new();
        for function in self.bitcode.declared_functions.iter() {
            if function.prototype && Self::filter_external(function.identifier.as_str()) {
                continue;
            }

            targets.push(PassTarget::Bitcode(function.identifier.clone()));
        }

        for target in targets {
            if let Err(error) = pass_manager.run_passes(target, self) {
                log::error!("Unable to execute pass_manager: {}", error);
                return Err(CompilerError::PassError(error));
            }
        }

        Ok(())
    }

    /// Run the `main` function with the specified `args`.
    #[cfg(feature = "std")]
    pub fn run<'b, Iter: Iterator<Item = &'a str> + Clone>(
        &mut self,
        pass_manager: &mut PassManager<'b, Alloc, Asm>,
        args: Iter,
    ) -> Result<c_int, CompilerError>
    where
        Alloc: 'b,
        Asm: 'b,
    {
        // Run passes for "main" function.
        let target = PassTarget::Bitcode("main".to_string());
        if let Err(error) = pass_manager.run_passes(target, self) {
            log::error!("Unable to run passes on function \"main\": {}", error);
            return Err(CompilerError::PassError(error));
        };

        // Prepare global function pointer table
        let jit_ptr: NonNull<Self> = NonNull::new(self as _).unwrap();
        let pass_manager_ptr: NonNull<PassManager<'b, Alloc, Asm>> =
            NonNull::new(pass_manager as _).unwrap();
        let compile_ptr: NonNull<fn(*mut Compiler<Alloc, Asm>, u64)> =
            NonNull::new(compile::<Alloc, Asm> as _).unwrap();
        let mut functions = Vec::new();
        for symbol in self.assembly_symbols.iter() {
            if !symbol.is_function() {
                continue;
            }

            if symbol.external() && Self::filter_external(symbol.identifier()) {
                continue;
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
        for symbol in self.assembly_symbols.iter() {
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
        let function = self
            .assembly_functions
            .iter()
            .find(|function| function.identifier() == "main")
            .unwrap();

        let main_ptr: NonNull<c_void> = self.assembler.get_function(function.id());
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
    jit: *mut Compiler<Alloc, Asm>,
    pass_manager: *mut PassManager<'a, Alloc, Asm>,
    function_id: u64,
) {
    let id = SymbolID::new_from_raw(function_id);
    let jit = jit.as_mut().unwrap();
    let pass_manager = pass_manager.as_mut().unwrap();

    let identifier = jit
        .assembly_symbols
        .get(&id)
        .unwrap()
        .identifier()
        .to_string();
    let target = PassTarget::Bitcode(identifier.clone());
    if let Err(error) = pass_manager.run_passes(target, jit) {
        panic!(
            "Unable to run passes on function \"{}\", {}",
            identifier, error
        );
    }

    let function = jit.assembly_functions.get(&id).unwrap();
    log::info!("Compiling function \"{}\"", function.identifier());

    if let Err(error) = jit.assembler.assemble_function(function) {
        panic!(
            "Unable to compile function \"{}\": {}",
            function.identifier(),
            error
        );
    }
}
