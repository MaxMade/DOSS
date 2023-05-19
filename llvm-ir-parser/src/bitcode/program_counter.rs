/// Type abstraction of an Program Counter.
pub type PC = usize;

pub trait ProgramCounter {
    /// Get program counter of instruction.
    fn get_pc(&self) -> PC;

    /// Set program counter of instruction.
    fn set_pc(&mut self, pc: PC);
}
