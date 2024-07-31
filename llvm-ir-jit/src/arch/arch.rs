//! Architecture-specific information.

/// Requested stack alignment for x86_64 according to System-V ABI.
pub const STACK_ALIGNMENT: usize = 16;

/// Natural CPU word size of the x86_64 architecture.
pub const WORD_SIZE: usize = 8;
