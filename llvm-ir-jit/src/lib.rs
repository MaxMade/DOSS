//! Just-in-Time Compiler.

#![no_std]
// #![warn(missing_docs)]
#![feature(allocator_api)]
#![feature(vec_into_raw_parts)]
#![feature(btreemap_alloc)]
#![feature(step_trait)]
#![feature(c_size_t)]

extern crate alloc;

pub mod arch;
pub mod assembler;
pub mod assembly;
pub mod compiler;
pub mod debug;
pub mod env;
pub mod jit;
pub mod lowered;
pub mod passes;
pub mod utils;

#[cfg(feature = "freestanding")]
pub mod freestanding;

mod tests;
