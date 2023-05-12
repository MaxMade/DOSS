/// Type abstraction of an Program Counter.
pub type PC = usize;

pub trait ProgramCounter {
    /// Get program counter of instruction.
    fn get_pc(&self) -> PC;
}
