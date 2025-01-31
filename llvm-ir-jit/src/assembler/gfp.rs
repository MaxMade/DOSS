//! Abstraction of **G**lobal **F**unction **P**ointer Entry

use core::fmt::Display;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::AtomicU8;

use crate::assembler::allocator::ExecutableBuffer;

/// Abstraction of GFP entry.
#[derive(Debug)]
pub struct Entry {
    pending: AtomicU8,
    destination: AtomicU64,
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

impl Entry {
    /// Create new [`Entry`].
    pub fn new() -> Self {
        Self {
            pending: AtomicU8::new(0),
            destination: AtomicU64::new(0),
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
