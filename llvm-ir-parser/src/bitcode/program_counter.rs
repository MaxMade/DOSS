/// Type abstraction of a Program Counter.
pub type PC = usize;

/// Type abstraction for byte-offset relative to Program Counter.
pub type PCOffset = isize;

pub trait ProgramCounter {
    /// Get program counter of instruction.
    fn get_pc(&self) -> PC;

    /// Set program counter of instruction.
    fn set_pc(&mut self, pc: PC);
}
