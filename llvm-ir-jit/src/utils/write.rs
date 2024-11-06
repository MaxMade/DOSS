//! Trait for writing UTF-8 encoded strings and raw binary data.

/// Trait for writing UTF-8 encoded strings as well as raw binary data.
pub trait Write: core::fmt::Write {
    /// Writes a buffer into this writer.
    fn write(&mut self, buf: &[u8]);
}
