//! Label pseudo-instruction/-operand

/// Label pseudo-instruction/-operand
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Label {
    /// Unique label identifier (within the scope of the function).
    pub id: usize,
}
