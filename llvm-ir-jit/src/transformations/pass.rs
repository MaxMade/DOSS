//! Transformation pass for (lowered) intermediate prepresentation.

use core::error::Error;
use core::fmt::Debug;
use core::fmt::Display;

use crate::analysis::pass::AnalysisPassIdentifier;
use crate::instructions::function::Function;
use crate::jit::JITCompiler;

/// Abstraction of an Transformation Pass.
///
/// The `TransformationPass`es allow to collect and process information about the LLVM bitcode module. Its
/// insights will be later used for optimizations and code generation.
pub trait TransformationPass: Debug {
    /// Get associated [`TransformationPassIdentifier`].
    fn transformation_pass_identifier(&self) -> TransformationPassIdentifier;

    /// Get iterator for required dependencies.
    ///
    /// `AnalysisPass`es are rarely stand-alone, but build on each other. `requires_analysis_pass`
    /// allows to state required passes which must have finished before. Each of those dependencies
    /// is represent as one item.
    fn required_analysis_passes(&self) -> &[AnalysisPassIdentifier];

    /// Get iterator for required dependencies.
    ///
    /// `TransformationPass`es are rarely stand-alone, but build on each other. `requires_transformation_pass`
    /// allows to state required passes which must have finished before. Each of those dependencies
    /// is represent as one item.
    fn required_transformation_passes(&self) -> &[TransformationPassIdentifier];

    /// Run transformation pass on function.
    fn run_transformation(
        &mut self,
        jit: &mut JITCompiler,
        func: &Function,
    ) -> Result<(), TransformationPassError>;
}

impl PartialEq for dyn TransformationPass {
    fn eq(&self, other: &Self) -> bool {
        self.transformation_pass_identifier() == other.transformation_pass_identifier()
    }
}

/// Unique identifier for each transformation pass.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum TransformationPassIdentifier {}

/// Error associated with the [`AnalysisPass`] and [`AnalysisPassManager`].
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum TransformationPassError {}

impl Error for TransformationPassError {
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

impl Display for TransformationPassError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        todo!();
    }
}
