//! Safe Parser APIs for interacting with LLVM 15 bitcode.

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]
#![feature(error_in_core)]

extern crate alloc;

pub mod bitcode;
pub mod builder;
pub mod error;
pub mod parser;
mod tests;
