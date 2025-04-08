//! Interpreter for resource-constrained environments.

use core::ffi::c_void;

use crate::compiler::symbol::Symbol;
use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JITRegisterState;
use crate::jit::jit::JIT;

/// Interpret the function associated with `symbol`.
pub fn interpret<CBs: Callbacks, Alloc: Allocator>(
    symbol: &Symbol,
    jit: &JIT<CBs, Alloc>,
    reg_state: &mut JITRegisterState,
    param_save_space: *mut c_void,
) {
    let _ = symbol;
    let _ = jit;
    let _ = reg_state;
    let _ = param_save_space;

    todo!();
}
