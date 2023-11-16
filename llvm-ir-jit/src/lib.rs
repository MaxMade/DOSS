//! Just-in-Time Compiler.

#![no_std]
#![warn(missing_docs)]
#![feature(error_in_core)]

extern crate alloc;

pub mod analysis;
pub mod instructions;
pub mod jit;
pub mod transformations;

mod tests;
