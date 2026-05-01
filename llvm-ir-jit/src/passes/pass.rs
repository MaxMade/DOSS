//! Abstraction of a pass.

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
use std::io::Error as IOError;

use core::error::Error;
use core::fmt::Debug;
use core::fmt::Display;

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;

/// Abstraction of a pass.
///
/// The `Pass`es allow to collect and process information about intermediate code and enable its
/// transformation. Its insights will be later used for optimizations and code generation.
pub trait Pass {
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

    /// Invalidate stale [`CompilerState`].
    ///
    /// [Transformations](crate::passes::transformations) will inevitably change the internal state
    /// of the intermediate code. Thus, previous analysis results may be become invalid and must be
    /// repeated. The [`invalidate_state`](crate::passes::pass::Pass::invalidate_state)
    /// function will remove stale state that may be re-computed.
    fn invalidate_state(&self, state: &mut CompilerState);

    /// Cleanup volatile [`CompilerState`].
    ///
    /// Before re-running the compiler passes, every [`Pass`] must remove its own volatile state.
    fn cleanup_state(&self, state: &mut CompilerState);

    /// Check if `target` function may be subject to optimizations.
    ///
    /// [Transformations](crate::passes::transformations) may insert additional
    /// instrumentation/tracing code as a preparation phase for potential optimisations. The
    /// [optimisable](crate::passes::pass::Pass::optimisable) function will indicate those results
    /// became available.
    fn optimisable(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        state: &Option<CompilerState>,
    ) -> bool {
        let _ = target;
        let _ = compiler;
        let _ = state;

        false
    }

    /// Run transformation pass on [`SymbolID`].
    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError>;
}

impl PartialEq for dyn Pass {
    fn eq(&self, other: &Self) -> bool {
        self.pass_identifiers() == other.pass_identifiers()
    }
}

/// Unique identifier for each transformation pass.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum PassIdentifier {
    /// Analysis pass on LLVM bitcode to identify potential static calls on.
    StaticCallLLVM,
    /// Transformation pass to inline potential static calls at lowered code level.
    StaticCallLowered,
    /// Transformation pass to inline potential static calls at assembly level.
    StaticCallAsm,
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
    DFN,
    /// Analysis pass to construct Dominator Tree.
    DOM,
    /// Analysis pass to find definition and uses.
    DefUses,
    /// Analysis pass to identify loops
    Loops,
    /// Analysis pass to identify lifetime of variables
    Lifetime,
    /// Transformation pass to assign physical registers to virtual registers
    RegisterAllocation,
    /// Transformation pass to deconstruct SSA form (elimination of Phi functions)
    SSADeconstruction,
    /// Calling convention pass to respect calling convention
    CallingConvention,
    /// Transformation pass to cenerate x86_64 assembly code
    CodeGeneration,
    /// Transformation pass to mitigate SpectreV1
    SpectreV1Mitigation,
    /// Transformation pass to write GNU assembly to output file
    Assembly,
    /// Live Patching
    LivePatching,
}

impl Display for PassIdentifier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PassIdentifier::StaticCallLLVM => write!(f, "Static Call Analysis (LLVM)"),
            PassIdentifier::StaticCallLowered => write!(f, "Static Call Transformation (Lowered)"),
            PassIdentifier::StaticCallAsm => write!(f, "Static Call Transformation (Asm)"),
            PassIdentifier::Lowering => write!(f, "Lowering Transformation"),
            PassIdentifier::PreSimplification => write!(f, "Pre-Simplications"),
            PassIdentifier::PostSimplification => write!(f, "Post-Simplications"),
            PassIdentifier::CFG => write!(f, "Control-Flow Graph Analysis"),
            PassIdentifier::DCE => write!(f, "Dead Code Elimination"),
            PassIdentifier::DFN => write!(f, "Depth-First Numbering"),
            PassIdentifier::DOM => write!(f, "Dominator Analysis"),
            PassIdentifier::DefUses => write!(f, "Definition/Uses Analysis"),
            PassIdentifier::Loops => write!(f, "Loops Analysis"),
            PassIdentifier::Lifetime => write!(f, "Lifetime Analysis"),
            PassIdentifier::RegisterAllocation => write!(f, "Register Allocation"),
            PassIdentifier::SSADeconstruction => write!(f, "SSA Deconstruction"),
            PassIdentifier::CallingConvention => write!(f, "Calling Convention"),
            PassIdentifier::CodeGeneration => write!(f, "Code Generation"),
            PassIdentifier::SpectreV1Mitigation => write!(f, "SpectreV1 Mitigation"),
            PassIdentifier::Assembly => write!(f, "Assembly"),
            PassIdentifier::LivePatching => write!(f, "Live-Patching"),
        }
    }
}

/// Error associated with the [`Pass`] and [`PassManager`](crate::passes::manager::PassManager).
#[derive(Debug)]
pub enum PassError {
    #[cfg(feature = "std")]
    /// [IO](std::io)-related errors.
    IO(IOError),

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
            #[cfg(feature = "std")]
            PassError::IO(error) => write!(f, "IO Error: {}", error),
            PassError::DuplicatePass => write!(f, "Duplicate Pass"),
            PassError::MissingPass => write!(f, "Missing Pass"),
            PassError::CyclicDependency => write!(f, "Cyclic dependency"),
        }
    }
}
