//! Callbacks for Just-in-Time compiler

/// Unique Thread ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TID(u32);

impl TID {
    /// Invalid  [`TID`].
    pub const INVALID: Self = Self(u32::MAX);

    /// Create a new [`TID`].
    ///
    /// # Panics
    /// If `u32::MAX` is passed, this function will [`panic`].
    pub fn new(raw: u32) -> Self {
        if raw == u32::MAX {
            panic!("Thread ID {} exeeded maximum value of {}", raw, u32::MAX);
        }

        Self(raw)
    }

    /// Get raw underlying ID.
    pub const fn raw(&self) -> u32 {
        self.0
    }

    /// Check if [`TID`] is valid.
    pub const fn is_valid(&self) -> bool {
        self.0 == u32::MAX
    }
}

/// Callbacks for Just-in-Time compiler
pub trait Callbacks {

    /// Get thread ID
    fn get_tid() -> TID;
}
