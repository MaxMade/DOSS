//! Just-in-Time Compiler.

#![no_std]
#![warn(missing_docs)]
#![cfg_attr(test, feature(allocator_api))]

extern crate alloc;

pub mod arch;
pub mod assembler;
pub mod assembly;
pub mod debug;
pub mod instructions;
pub mod jit;
pub mod passes;
pub mod utils;

mod tests;
