//! Safe Parser APIs for interacting with LLVM 15 bitcode.

#![no_std]
#![warn(missing_docs)]
#![allow(internal_features)]
#![feature(error_in_core)]
#![feature(lang_items)]

extern crate alloc;

pub mod bitcode;
pub mod builder;
pub mod error;
pub mod internal_bitcode;
pub mod parser;
pub mod resolve;

mod tests;
