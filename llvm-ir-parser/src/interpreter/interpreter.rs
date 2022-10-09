use crate::bitcode::bitcode;
use crate::error;

/// LLVM IR Interpreter
pub struct Interpreter {
    /// Parsed LLVM bitcode
    bitcode: bitcode::Bitcode,
}

impl Interpreter {
    /// Create a new LLVM IR interpreter.
    ///
    /// * `bitcode`: Parsed LLVM bitcode
    pub fn new(bitcode: bitcode::Bitcode) -> Self {
        Self { bitcode }
    }

    /// Interpret LLVM IR code.
    ///
    /// * `entry_fn`: Name of entry function
    /// * `args`: Command line arguments
    pub fn interpret(
        &mut self,
        entry_fn: String,
        args: Vec<String>,
    ) -> Result<u8, error::JitError> {
        todo!(
            "TODO: Implement Interpreter::interpret(\"{}\", {})",
            entry_fn,
            args.join(" ")
        );
    }
}
