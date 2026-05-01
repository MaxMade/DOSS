//! Transformations of (lowered) intermediate representation.

pub mod code_generation;
pub mod dce;
pub mod linear_scan;
pub mod live_patching;
pub mod lowering;
pub mod post_simplifications;
pub mod pre_simplifications;
pub mod spectrev1_mitigation;
