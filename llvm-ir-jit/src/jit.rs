//! Just-In-Time compiler.

use alloc::fmt;

use llvm_ir_parser::bitcode::bitcode;

use crate::analysis::pass;

/// Just-In-Time Compiler.
#[derive(Debug)]
pub struct JITCompiler {
    /// Parsed LLVM bitcode.
    bitcode: bitcode::Bitcode,

    /// Analysis Pass Manager
    analysis_pass_manager: pass::AnalysisPassManager,
}

/// Errors related to Just-In-Time compiling.
#[derive(Debug, PartialEq, Eq)]
pub enum JITCompilerError {}

impl fmt::Display for JITCompilerError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl JITCompiler {
    /// Create a new [`JITCompiler`] instance.
    pub fn new(bitcode: bitcode::Bitcode, _stack_size: usize) -> Result<Self, JITCompilerError> {
        /* Prepare analysis pass manager */
        let analysis_pass_manager = pass::AnalysisPassManager::new();

        let jit_compiler = Self {
            bitcode,
            analysis_pass_manager,
        };

        return Ok(jit_compiler);
    }
}
