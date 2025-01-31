//! Just-in-Time Compiler.

#![no_std]
#![warn(missing_docs)]
#![cfg_attr(test, feature(allocator_api))]

extern crate alloc;

pub mod arch;
pub mod assembler;
pub mod assembly;
pub mod compiler;
pub mod debug;
pub mod lowered;
pub mod passes;
pub mod utils;

pub mod env;
mod tests;
