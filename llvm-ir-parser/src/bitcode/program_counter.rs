//! Abstraction of a (logical) Program Counter.

/// Type abstraction of a Program Counter.
pub type PC = usize;

/// Type abstraction for byte-offset relative to Program Counter.
pub type PCOffset = isize;

/// Trait to interact with program counter.
pub trait ProgramCounter {
    /// Get program counter of instruction.
    fn get_pc(&self) -> PC;
}
