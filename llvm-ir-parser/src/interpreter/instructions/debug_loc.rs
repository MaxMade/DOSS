use crate::bitcode::instructions::debug_loc;
use crate::error;
use crate::interpreter::interpreter;

impl interpreter::Interpreter {
    /// Interpret `debugLoc` instruction.
    ///
    /// * `_debug_loc`: Instruction.
    pub fn interpret_debug_loc(
        &mut self,
        _debug_loc: &debug_loc::DebugLoc,
    ) -> Result<(), error::JitError> {
        /* Increment program counter */
        self.pc += 1;

        /* Nothing to do here */

        Ok(())
    }
}
