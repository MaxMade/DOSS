//! Transformations of (lowered) intermediate representation.

pub mod calling_convention;
pub mod code_generation;
pub mod dce;
pub mod linear_scan;
pub mod lowering;
pub mod post_simplifications;
pub mod pre_simplifications;

#[cfg(feature = "std")]
pub mod assembly;
