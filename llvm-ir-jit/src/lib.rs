//! Just-in-Time Compiler.

#![no_std]
#![warn(missing_docs)]
#![cfg_attr(test, feature(allocator_api))]
#![cfg_attr(feature = "freestanding", feature(allocator_api))]
#![feature(vec_into_raw_parts)]

extern crate alloc;

pub mod arch;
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
