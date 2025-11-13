//! Bindings for JIT interface.

#![no_std]
#![warn(missing_docs)]

use llvm_ir_jit::jit::jit::JIT;

/// Enable/disable [`SpectreV1MitigationPass`](crate::passes::transformations::spectrev1_mitigation::SpectreV1MitigationPass).
#[unsafe(no_mangle)]
pub extern "C" fn __jit_enable_spectrev1_mitigation(enabled: bool) -> bool {
    // DUMMY
}

/// Enable/disable [`StaticCallPass (Analysis)`](crate::passes::analysis::static_call::StaticCallPass))
/// and [`StaticCallPass (Transformations)`](crate::passes::transformations::static_call::StaticCallPass)).
#[unsafe(no_mangle)]
pub extern "C" fn __jit_enable_static_call(enabled: bool) -> bool {
    // Dummy
}

/// Recompile the complete bitcode.
#[unsafe(no_mangle)]
pub extern "C" fn __jit_recompile() {
    // Dummy
}

/// Helper to get current epoch.
#[unsafe(no_mangle)]
pub extern "C" fn __jit_current_epoch() -> c_ulonglong {
    // Dummy
    0
}
