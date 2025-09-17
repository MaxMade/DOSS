//! Abstraction of **G**lobal **F**unction **P**ointer Entry

use core::fmt::Display;
use core::marker::PhantomData;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::AtomicU8;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::boxed::Box;
use alloc::sync::Arc;

use crate::compiler::compiler::CompilerState;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::TID;

/// Token to signal capability for compiling requested [`Entry`].
#[derive(Debug)]
pub struct CompilingCapability(PhantomData<()>);

/// Current [`State`] of GFP [`Entry`] from the perspektive of the [`JIT`](struct@crate::jit::jit::JIT).
#[derive(Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    /// GFP entry is currently unused.
    Unused = 0x00,
    /// GFP entry is mark as pending for compilation.
    Pending = 0x01,
    /// compilation of GFP entry is completed.
    Finshied = 0x02,
    /// compilation of GFP entry is completed.
    CycleDetected = 0x04,
}

impl State {
    const UNUSED: u8 = Self::Unused as u8;
    const PENDING: u8 = Self::Pending as u8;
    const FINSHIED: u8 = Self::Finshied as u8;
    const CYCLE_DETECTED: u8 = Self::CycleDetected as u8;
}

impl Display for CompilingCapability {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Compiling capability")
    }
}

impl Display for State {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            State::Unused => write!(f, "Unused"),
            State::Pending => write!(f, "Pending"),
            State::Finshied => write!(f, "Finshied"),
            State::CycleDetected => write!(f, "Cycle Detected"),
        }
    }
}

/// Handle for polling a pending [`Entry`].
pub struct Handle(Arc<AtomicU8>);

impl Handle {
    /// Poll the [`Handle`].
    pub fn poll(&self) -> State {
        match self.0.load(AtomicOrdering::Relaxed) {
            State::UNUSED => State::Unused,
            State::PENDING => State::Pending,
            State::FINSHIED => State::Finshied,
            State::CYCLE_DETECTED => State::CycleDetected,
            value => panic!("Unexpected value for State: {:x}", value),
        }
    }
}

/// Abstraction of GFP entry.
pub struct Entry {
    state: Arc<AtomicU8>,
    tid: Option<TID>,
    destination: Box<AtomicU64>,
    trampoline: Option<ExecutableBuffer>,
    function: Option<ExecutableBuffer>,
    compiler_state: Option<CompilerState>,
    alternative: Option<ExecutableBuffer>,
}

impl Display for Entry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match (&self.trampoline, &self.function) {
            (None, None) => write!(f, "GFP@None -> None"),
            (None, Some(function)) => write!(f, "GFP@None -> {}", function),
            (Some(trampoline), None) => write!(f, "GFP@{} -> None", trampoline),
            (Some(trampoline), Some(function)) => write!(f, "GFP@{} -> {}", trampoline, function),
        }
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        if let Some(trampoline) = &self.trampoline {
            panic!(
                "An in-use active executable buffer {} (trampoline) must never be dropped!",
                trampoline
            );
        }

        if let Some(function) = &self.function {
            panic!(
                "An in-use active executable buffer {} (function) must never be dropped!",
                function
            );
        }

        if let Some(alternative) = &self.function {
            panic!(
                "An in-use active executable buffer {} (function) must never be dropped!",
                alternative
            );
        }
    }
}

impl Entry {
    /// Create new [`Entry`].
    pub fn new() -> Self {
        Self {
            state: Arc::new(AtomicU8::new(State::Unused as u8)),
            tid: None,
            destination: Box::new(AtomicU64::new(0)),
            trampoline: None,
            function: None,
            compiler_state: None,
            alternative: None,
        }
    }

    /// Try to compile [`Entry`].
    ///
    /// Hereby, the following return values are possible:
    /// 1) `Ok(`[`CompilingCapability`]`)`: The current thread can proceed with compiling the
    ///    respective function.
    /// 2) `Err((`[`State::Pending`]`, `[`Handle`]`))`: The corresponding function is currently compiled by another
    ///    thread and the [`Handle`] should be used to [`State`] updates.
    /// 3) `Err((`[`State::Finshied`]`, _))`: The corresponding function is already compiled by another
    ///    thread.
    /// 3) `Err((`[`State::CycleDetected`]`, _))`: A indirect invocation of the target function by the
    ///    current thread was identified.
    pub fn try_compiling<CBs: Callbacks>(
        &mut self,
    ) -> Result<CompilingCapability, (State, Handle)> {
        match self.state.load(AtomicOrdering::Relaxed) {
            State::UNUSED => {
                assert!(self.tid.is_none());
                self.tid = Some(CBs::get_tid());
                self.state.store(State::PENDING, AtomicOrdering::Relaxed);
                Ok(CompilingCapability(PhantomData))
            }
            State::PENDING => {
                let new = CBs::get_tid();
                match self.tid {
                    None => {
                        self.tid = Some(CBs::get_tid());
                        Ok(CompilingCapability(PhantomData))
                    }
                    Some(old) => {
                        if new == old {
                            Err((State::CycleDetected, Handle(self.state.clone())))
                        } else {
                            Err((State::Pending, Handle(self.state.clone())))
                        }
                    }
                }
            }
            State::FINSHIED => {
                assert!(self.tid.is_none());
                Err((State::Finshied, Handle(self.state.clone())))
            }
            state => panic!("Unexpected state for trying compiling: {}", state),
        }
    }

    /// Mark [`Entry`] as [`pending`](State::Pending) but do not attempt to compile it (e.g., due to
    /// a constrained execution environment).
    pub fn request_compiling(&mut self) {
        match self.state.load(AtomicOrdering::Relaxed) {
            State::UNUSED => {
                assert!(self.tid.is_none());
                self.state.store(State::PENDING, AtomicOrdering::Relaxed);
            }
            State::PENDING => {
                // Nothing to do here!
            }
            state => panic!("Unexpected state for requesting compiling: {}", state),
        };
    }

    /// Mark compililation of [`Entry`] as finished.
    pub fn finished_compiling(
        &mut self,
        token: CompilingCapability,
        function: ExecutableBuffer,
    ) -> Option<ExecutableBuffer> {
        let _ = token;

        // Get address of function
        let addr = function.get_start();

        // Replace function
        let old = self.function.replace(function);

        // Redirect callers
        self.destination
            .store(addr.as_ptr() as u64, AtomicOrdering::Relaxed);

        // Update internal state
        self.state.store(State::FINSHIED, AtomicOrdering::Relaxed);
        self.tid = None;

        old
    }

    /// Get reference to destination field
    pub fn destination(&self) -> &AtomicU64 {
        &self.destination
    }

    /// Set trampoline associated with GFP entry.
    ///
    /// # Panics
    /// This function will panic, if an existing trampoline will be overwritten.
    pub fn set_trampoline(&mut self, trampoline: ExecutableBuffer) {
        if self.trampoline.is_some() {
            panic!("Trampoline of GFP entry must not be overwritten!");
        }

        self.trampoline = Some(trampoline);
    }

    /// Take underlying [`ExecutableBuffer`] from trampoline.
    pub fn take_trampoline(&mut self) -> Option<ExecutableBuffer> {
        self.trampoline.take()
    }

    /// Prepare potential alternative for existing function.
    ///
    /// # Panics
    /// This function will panic, if an existing alternative will be overwritten.
    pub fn alterantive(&mut self) {
        if self.alternative.is_some() {
            panic!("Existing alterantive must not be overwritten!");
        }

        self.alternative = self.function.take();
    }

    /// Take alternative underlying [`ExecutableBuffer`] from function.
    pub fn take_alternative(&mut self) -> Option<ExecutableBuffer> {
        self.alternative.take()
    }

    /// Set function associated with GFP entry.
    ///
    /// # Panics
    /// This function will panic, if an existing function will be overwritten.
    pub fn set_function(&mut self, function: ExecutableBuffer) {
        if self.function.is_some() {
            panic!("function of GFP entry must not be overwritten!");
        }

        self.function = Some(function);
    }

    /// Take underlying [`ExecutableBuffer`] from function.
    pub fn take_function(&mut self) -> Option<ExecutableBuffer> {
        self.function.take()
    }

    /// Get [`State`].
    pub fn state(&self) -> State {
        let value = self.state.load(AtomicOrdering::Relaxed);
        if value == State::UNUSED as u8 {
            return State::Unused;
        }
        if value == State::Pending as u8 {
            return State::Pending;
        }
        if value == State::Finshied as u8 {
            return State::Finshied;
        }
        if value == State::CycleDetected as u8 {
            return State::CycleDetected;
        }

        panic!("Unexpected state of Entry: {:#4x}", value);
    }

    /// Reset internal [`State`].
    pub fn reset_state(&mut self, offset: usize) {
        self.state.store(State::UNUSED, AtomicOrdering::Relaxed);
        self.tid = None;
        if let Some(trampoline) = &self.trampoline {
            self.destination.store(
                trampoline.get_start().as_ptr() as u64 + offset as u64,
                AtomicOrdering::Release,
            );
        }
    }

    /// Set [`CompilerState`] associated with GFP entry.
    ///
    /// # Panics
    /// This function will panic, if an existing [`CompilerState`] will be overwritten.
    pub fn set_compiler_state(&mut self, compiler_state: CompilerState) {
        if self.compiler_state.is_some() {
            panic!("Compiler State of GFP entry must not be overwritten!");
        }

        self.compiler_state = Some(compiler_state);
    }

    /// Take [`CompilerState`] from [`Entry`].
    pub fn take_compiler_state(&mut self) -> Option<CompilerState> {
        self.compiler_state.take()
    }
}
