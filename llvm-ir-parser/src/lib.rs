//! Safe Parser APIs for interacting with LLVM 15 bitcode.

#![no_std]
#![warn(missing_docs)]
#![allow(internal_features)]
#![feature(lang_items)]

extern crate alloc;

pub mod bitcode;
pub mod error;
pub mod parser;
pub mod resolve;

mod internal_bitcode;
mod tests;
