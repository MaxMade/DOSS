//! Transformations of (lowered) intermediate representation.

pub mod calling_convention;
pub mod code_generation;
pub mod dce;
pub mod linear_scan;
pub mod live_patching;
pub mod lowering;
pub mod post_simplifications;
pub mod pre_simplifications;
pub mod spectrev1_mitigation;
pub mod static_call_asm;
pub mod static_call_lowered;
