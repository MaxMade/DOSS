//! Intel 64 architecture assembler.
//!
//! For details, see:
//! - Sektion `2.1 INSTRUCTION FORMAT FOR PROTECTED MODE, REAL-ADDRESS MODE, AND VIRTUAL-8086 MODE`
//! of `Intel® 64 and IA-32 Architectures Software Developer’s Manual Volume 2`

pub mod allocator;
pub mod assembler;
pub mod callbacks;
pub mod gfp;
pub mod jit;
pub mod operand;
pub mod prefix;
pub mod relocation;
pub mod state;
pub mod interpreter;

#[cfg(feature = "std")]
pub mod user_allocator;

#[cfg(feature = "std")]
pub mod user_callbacks;

#[cfg(feature = "freestanding")]
pub mod freestanding_callbacks;

#[cfg(feature = "freestanding")]
pub mod freestanding_allocator;
