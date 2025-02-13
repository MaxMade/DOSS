//! Abstraction of **G**lobal **F**unction **P**ointer Entry

use core::ffi::c_void;
use core::fmt::Display;
use core::marker::PhantomData;
use core::ptr::NonNull;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::sync::Arc;

use crate::jit::allocator::ExecutableBuffer;
use crate::jit::callbacks::Callbacks;

/// Current [`State`] of GFP [`Entry`] from the perspektive of the [`JIT`](crate::jit::jit::JIT).
#[derive(Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum State {
    /// GFP entry is mark as pending for compilation.
    Pending = 0x01,
    /// compilation of GFP entry is completed.
    Finshied = 0x02,
    /// compilation of GFP entry is completed.
    CycleDetected = 0x04,
}

impl State {
    const STATE_MASK: u64 = 0x00_00_00_00_FF_FF_FF_FF;
    const TID_MASK: u64 = 0xFF_FF_FF_FF_00_00_00_00;
    const TID_SHIFT: u64 = 32;
}

/// Token to signal capability for compiling requested [`Entry`].
#[derive(Debug)]
pub struct CompilingCapability(PhantomData<()>);

impl Display for CompilingCapability {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Compiling capability")
    }
}

impl Display for State {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            State::Pending => write!(f, "Pending"),
            State::Finshied => write!(f, "Finshied"),
            State::CycleDetected => write!(f, "Cycle Detected"),
        }
    }
}

/// Abstraction of GFP entry.
pub struct Entry {
    state: Arc<AtomicU64>,
    destination: Arc<AtomicU64>,
    trampoline: Option<ExecutableBuffer>,
    function: Option<ExecutableBuffer>,
}

/// Handle for Metadata related to [`Entry`].
pub struct Metadata {
    state: Arc<AtomicU64>,
    destination: Arc<AtomicU64>,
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
    }
}

impl Entry {
    /// Create new [`Entry`].
    pub fn new() -> Self {
        Self {
            state: Arc::new(AtomicU64::new(State::TID_MASK as u64)),
            destination: Arc::new(AtomicU64::new(0)),
            trampoline: None,
            function: None,
        }
    }

    /// Get [`Metadata`] associated with [`Entry`].
    pub fn metadata(&self) -> Metadata {
        Metadata {
            state: self.state.clone(),
            destination: self.destination.clone()
        }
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

    /// Reset internal [`State`].
    pub fn reset_state(&mut self) {
        self.state.store(State::TID_MASK, AtomicOrdering::Relaxed);
    }
}

impl Metadata {
    /// Try to compile [`Entry`].
    ///
    /// Hereby, the following return values are possible:
    /// 1) `Ok(`[`CompilingCapability`]`)`: The current thread can proceed with compiling the
    ///    respective function.
    /// 2) `Err(`[`State::Pending`]`)`: The corresponding function is currently compiled by another
    ///    thread.
    /// 3) `Err(`[`State::Finshied`]`)`: The corresponding function is already compiled by another
    ///    thread.
    /// 3) `Err(`[`State::CycleDetected`]`)`: A indirect invocation of the target function by the
    ///    current thread was identified.
    pub fn try_compiling<CBs: Callbacks>(&self) -> Result<CompilingCapability, State> {
        let tid = CBs::get_tid().raw() as u64;
        let shifted_tid = tid << State::TID_SHIFT;

        let state = self
            .state
            .fetch_update(AtomicOrdering::Release, AtomicOrdering::Acquire, |value| {
                if value & State::TID_MASK == State::TID_MASK {
                    if value & State::Finshied as u64 == 0 {
                        return Some(value & (shifted_tid | State::STATE_MASK));
                    }
                }

                return Some(value);
            })
            .unwrap();

        // Case 1: Entry is already compiled
        if state & State::Finshied as u64 != 0 {
            assert!(state & State::TID_MASK == State::TID_MASK);
            return Err(State::Finshied);

        // Case 2: Entry is ready to be compiled
        } else if state & State::TID_MASK == State::TID_MASK {
            return Ok(CompilingCapability(PhantomData));

        // Case 3: Entry is already compiled by current thread
        } else if State::TID_MASK == shifted_tid {
            return Err(State::CycleDetected);

        // Case 4: Entry is currently compiled by other thread
        } else {
            return Err(State::Pending);
        }
    }

    /// Mark [`Entry`] as [`pending`](State::Pending) but do not attempt to compile it (e.g., due to
    /// a constrained execution environment).
    pub fn request_compiling(&self) {
        self.state
            .fetch_or(State::Pending as u64, AtomicOrdering::Relaxed);
    }

    /// Mark compililation of [`Entry`] as finished.
    pub fn finished_compiling(&self, token: CompilingCapability, addr: NonNull<c_void>) {
        let _ = token;

        self.destination.store(addr.as_ptr() as u64, AtomicOrdering::Release);

        self.state.store(
            State::TID_MASK | State::Finshied as u64,
            AtomicOrdering::Release,
        );
    }
}
