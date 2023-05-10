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
mod std_environment; /* Include standard enviroment for CLI/file handling/... */

#[cfg(feature = "std")]
fn main() -> Result<std::process::ExitCode, error::JitError> {
    return std_environment::main();
}
