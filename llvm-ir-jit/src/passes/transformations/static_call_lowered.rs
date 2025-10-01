//! Transformation pass to optimize (potential) static calls of lowered code.

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

#[cfg(feature = "std")]
use core::ffi::c_void;

#[cfg(feature = "std")]
use crate::lowered::call::StaticCallSource;

#[cfg(feature = "std")]
use crate::passes::transformations::static_call_asm::StaticCallError;

struct StaticCall;

impl StaticCall {
    const fn new() -> Self {
        Self {}
    }

    #[cfg(feature = "std")]
    pub fn try_interpret(&self, info: &StaticCallSource) -> Result<*const c_void, StaticCallError> {
        use crate::jit::jit::JIT;

        let slice = match JIT.read(info.symbol()) {
            Some(slice) => slice,
            None => return Err(StaticCallError::Unavailable),
        };

        let value: u64 = match slice.try_into() {
            Ok(value) => u64::from_ne_bytes(value),
            Err(_) => return Err(StaticCallError::NoResult),
        };

        if value == StaticCallError::NoResult as _ {
            return Err(StaticCallError::NoResult);
        }

        if value == StaticCallError::ConflictingResults as _ {
            return Err(StaticCallError::ConflictingResults);
        }

        Ok(value as _)
    }

    #[cfg(feature = "std")]
    pub fn try_apply(&mut self, function: &mut Function) {
        for basic_block in function.basic_blocks_mut() {
            for instruction in basic_block.instructions_mut() {
                use crate::{jit::jit::JIT, lowered::operand::Operand};

                let call = match instruction {
                    Instruction::Call(call) => call,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };

                let info = match call.get_static_call_info() {
                    Some(info) => info,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };

                let result = match self.try_interpret(info) {
                    Ok(result) => result,
                    Err(err) => {
                        log::trace!(
                            "Unable to apply static-call optimisation: {} ({})",
                            err,
                            call
                        );
                        continue;
                    }
                };

                let ptr = (result as usize + info.callback_offset()) as *const *const c_void;

                // Sanity check: ptr must belong to valid symbol
                let symbol = match JIT.symbol_by_addr(ptr as _) {
                    Some(symbol) => symbol,
                    None => continue,
                };
                log::trace!("Found surrounding symbol for inlining: {}", symbol);

                let ptr = unsafe { ptr.read_unaligned() };

                let symbol = match JIT.symbol_by_addr(ptr as _) {
                    Some(symbol) => symbol,
                    None => continue,
                };
                log::trace!("Inlining symbol: {} ({})", symbol, call);

                call.set_target(Operand::Symbol(symbol));
            }
        }
    }
}

/// Pass to construct control flow graph of every function known to bitcode module.
#[derive(Debug)]
pub struct StaticCallPass {}

impl StaticCallPass {
    /// Create a new StaticCall pass.
    pub const fn new() -> Self {
        Self {}
    }
}

impl Pass for StaticCallPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::StaticCallLowered];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::StaticCallLLVM, PassIdentifier::Lowering];
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::DefUses]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Check if option is active
        if !compiler_state.is_static_call_enabled() {
            return Ok(target);
        }

        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::StaticCallLowered,
            symbol.identifier()
        );

        #[cfg(feature = "std")]
        {
            let mut function = compiler_state.take_lowered_function();

            let mut state = StaticCall::new();
            state.try_apply(&mut function);

            compiler_state.set_lowered_function(function);
        }

        return Ok(target);
    }
}
