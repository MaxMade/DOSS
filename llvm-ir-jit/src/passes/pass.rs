//! Abstraction of a pass.

use core::error::Error;
use core::fmt::Debug;
use core::fmt::Display;

use alloc::string::String;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembly::operand::SymbolID;
use crate::jit::JITCompiler;
use crate::lowered::function::FunctionIndex;

/// Target of [`Pass`]es.
#[derive(Debug, Clone)]
pub enum PassTarget {
    /// Input Bitcode.
    Bitcode(String),
    /// Lowered Bitcode.
    Lowered(FunctionIndex),
    /// Assembled Bitcode.
    Assembly(SymbolID),
}

impl Display for PassTarget {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PassTarget::Bitcode(identifier) => write!(f, "{}@Bitcode", identifier),
            PassTarget::Lowered(function_index) => write!(f, "{}@LoweredCode", function_index),
            PassTarget::Assembly(symbol_id) => write!(f, "{}@AssemblyCode", symbol_id),
        }
    }
}

/// Abstraction of a pass.
///
/// The `Pass`es allow to collect and process information about intermediate code and enable its
/// transformation. Its insights will be later used for optimizations and code generation.
pub trait Pass<Alloc: Allocator, Asm: Assembler<Alloc>>: Debug {
    /// Get associated [`PassIdentifier`s](crate::passes::pass::PassIdentifier).
    fn pass_identifiers(&self) -> &[PassIdentifier];

    /// Get a list of required dependencies.
    ///
    /// `Pass`es are rarely stand-alone, but build on each other.
    /// [`required_passes`](crate::passes::pass::Pass::required_passes) allows to state required passes
    /// which must have finished before. Each of those dependencies
    /// is represent as one item.
    fn required_passes(&self) -> &[PassIdentifier];

    /// Get a list of invalidated passes.
    ///
    /// [Transformations](crate::passes::transformations) will inevitably change the internal state
    /// of the intermediate code. Thus, previous analysis results may be become invalid and must be
    /// repeated. The [`invalidated_passes`](crate::passes::pass::Pass::invalidated_passes)
    /// function will report these passes (and indirectly its depenedencies) that needed to be
    /// re-run.
    fn invalidated_passes(&self) -> &[PassIdentifier];

    /// Run transformation pass on [`PassTarget`].
    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError>;
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> PartialEq for dyn Pass<Alloc, Asm> {
    fn eq(&self, other: &Self) -> bool {
        self.pass_identifiers() == other.pass_identifiers()
    }
}

/// Unique identifier for each transformation pass.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum PassIdentifier {
    /// Transformation pass to lower LLVM IR to internal intermediate representation.
    Lowering,
    /// Transformation pass for early simplications targeting lowered intermediate representation.
    PreSimplification,
    /// Transformation pass for late simplications targeting assembled code.
    PostSimplification,
    /// Analysis pass to construct Control-Flow Graph.
    CFG,
    /// Analysis to eliminate dead code.
    DCE,
    /// Analysis pass to perform Depth-First-Search.
    DFS,
    /// Analysis pass to construct Dominator Tree.
    DOM,
    /// Analysis pass to find definition and uses.
    DefUses,
    /// Analysis pass to identify loops
    Loops,
    /// Analysis pass to identify lifetime of variables
    Lifetime,
    /// Transformation pass to resolve LLVM intrinsics.
    Intrinsics,
    /// Transformation pass to assign physical registers to virtual registers
    RegisterAllocation,
    /// Transformation pass to deconstruct SSA form (elimination of Phi functions)
    SSADeconstruction,
    /// Calling convention pass to respect calling convention
    CallingConvention,
    /// Transformation pass to generate assembly output
    CodeGeneration,
}

impl Display for PassIdentifier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PassIdentifier::Lowering => write!(f, "Lowering Transformation"),
            PassIdentifier::PreSimplification => write!(f, "Pre-Simplications"),
            PassIdentifier::PostSimplification => write!(f, "Post-Simplications"),
            PassIdentifier::CFG => write!(f, "Control-Flow Graph Analysis"),
            PassIdentifier::DCE => write!(f, "Dead Code Elimination"),
            PassIdentifier::DFS => write!(f, "Depth-First-Search"),
            PassIdentifier::DOM => write!(f, "Dominator Analysis"),
            PassIdentifier::DefUses => write!(f, "Definition/Uses Analysis"),
            PassIdentifier::Loops => write!(f, "Loops Analysis"),
            PassIdentifier::Lifetime => write!(f, "Lifetime Analysis"),
            PassIdentifier::Intrinsics => write!(f, "Intrinsics Transformation"),
            PassIdentifier::RegisterAllocation => write!(f, "Register Allocation"),
            PassIdentifier::SSADeconstruction => write!(f, "SSA Deconstruction"),
            PassIdentifier::CallingConvention => write!(f, "Calling Convention"),
            PassIdentifier::CodeGeneration => write!(f, "Code Generation"),
        }
    }
}

/// Error associated with the [`Pass`] and [`PassManager`](crate::passes::manager::PassManager).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PassError {
    /// Multiple passes registered with same [`PassIdentifier`].
    DuplicatePass,

    /// Missing pass dependency.
    MissingPass,

    /// Cyclic dependency between registered passes.
    CyclicDependency,
}

impl Error for PassError {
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

impl Display for PassError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PassError::DuplicatePass => write!(f, "Duplicate Pass"),
            PassError::MissingPass => write!(f, "Missing Pass"),
            PassError::CyclicDependency => write!(f, "Cyclic dependency"),
        }
    }
}
