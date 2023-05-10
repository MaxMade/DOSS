#![cfg_attr(not(feature = "std"), no_std)]
#![feature(atomic_from_mut)]
#![feature(error_in_core)]

extern crate alloc;

mod bitcode;
mod error;
mod interpreter;
mod parser;

#[cfg(feature = "std")]
mod tests; /* Include test suite for standard enviroment */

#[cfg(feature = "std")]
mod std_environment; /* Dependencies for builds in standard enviroment */

#[cfg(not(feature = "std"))]
mod no_std_environment; /* Dependencies for builds in non-standard enviroment */

#[cfg(feature = "std")]
fn main() -> Result<std::process::ExitCode, error::JitError> {
    return std_environment::initialize();
}

// #[cfg(not(feature = "std"))]
// #[no_mangle]
// pub extern "C" fn _start() {}

#[cfg(not(feature = "std"))]
fn main() {}
