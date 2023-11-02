//! Safe Parser APIs for interacting with LLVM 15 bitcode.

#![no_std]
#![warn(missing_docs)]
#![feature(lang_items)]
#![feature(error_in_core)]

extern crate alloc;

pub mod bitcode;
pub mod builder;
pub mod error;
pub mod internal_bitcode;
pub mod parser;
pub mod resolve;

mod tests;
