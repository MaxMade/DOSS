//! Abstraction of **G**lobal **F**unction **P**ointer Entry

use core::fmt::Display;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::AtomicU8;

use alloc::boxed::Box;

use crate::jit::allocator::ExecutableBuffer;
use crate::utils::rocell::ReadOnlyCell;

/// Abstraction of GFP entry.
pub struct Entry {
    pending: Box<ReadOnlyCell<AtomicU8>>,
    destination: Box<ReadOnlyCell<AtomicU64>>,
    trampoline: Option<ExecutableBuffer>,
    function: Option<ExecutableBuffer>,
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
            pending: Box::new(ReadOnlyCell::new(AtomicU8::new(0))),
            destination: Box::new(ReadOnlyCell::new(AtomicU64::new(0))),
            trampoline: None,
            function: None,
        }
    }

    /// Get reference to pending flag
    pub fn pending(&self) -> &AtomicU8 {
        &self.pending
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
}
