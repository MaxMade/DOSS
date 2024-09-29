//! Just-in-Time Compiler.

#![no_std]
#![warn(missing_docs)]
#![cfg_attr(test, feature(allocator_api))]

extern crate alloc;

pub mod arch;
pub mod assembly;
pub mod instructions;
pub mod jit;
pub mod passes;

pub mod assembler;
pub mod debug;
mod tests;
pub mod utils;
