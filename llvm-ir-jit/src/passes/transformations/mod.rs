//! Transformations of (lowered) intermediate representation.

pub mod asm_gen;
pub mod calling_convention;
pub mod dce;
pub mod intrinsics;
pub mod linear_scan;
pub mod lowering;
pub mod post_simplifications;
pub mod pre_simplifications;
