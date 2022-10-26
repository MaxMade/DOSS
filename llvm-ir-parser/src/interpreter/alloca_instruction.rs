use std::fmt::Display;

use crate::bitcode::alloca;
use crate::error;
use crate::interpreter::interpreter;

impl interpreter::Interpreter {
    /// Interpret `alloca` instruction
    ///
    /// * `_alloc`: Instruction
    pub fn interpret_alloca(&mut self, _alloc: &alloca::Alloca) -> Result<(), error::JitError> {
        /* Increment program counter */
        self.pc += 1;

        /* Nothing else left to do as stack frames are allocated in advance */

        Ok(())
    }
}
