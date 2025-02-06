//! (Volatile) State of assembler targeting individual functions.

use core::slice::Iter;

use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;

use crate::assembly::operand::Label;
use crate::jit::relocation::Relocation;

/// Function-specific assembler state.
#[derive(Debug)]
pub struct State {
    buffer: Vec<u8>,
    labels: BTreeMap<Label, usize>,
    relocations: Vec<Relocation>,
}

impl State {
    /// Create a new [`State`].
    pub fn new() -> Self {
        Self {
            buffer: Vec::new(),
            labels: BTreeMap::new(),
            relocations: Vec::new(),
        }
    }

    /// Get raw (shared) access to underlying buffer.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer[..]
    }

    /// Get raw (mutable) access to underlying buffer.
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        &mut self.buffer[..]
    }

    /// Add raw byte sequence.
    pub fn buffer_add(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// Get current length of underlying buffer.
    pub fn buffer_len(&self) -> usize {
        self.buffer.len()
    }

    /// Add [`Label`] at current position
    pub fn add_label(&mut self, label: Label) {
        let prev = self.labels.insert(label, self.buffer.len());
        assert!(prev.is_none());
    }

    /// Add new [`Relocation`] entry.
    pub fn add_relocation(&mut self, relocation: Relocation) {
        self.relocations.push(relocation);
    }

    /// Get current (internal) buffer content
    pub fn get_buffer(&self) -> &[u8] {
        &self.buffer[..]
    }

    /// Get an [`Iterator`] over all [`Relocation`]s.
    pub fn relocations(&self) -> Iter<Relocation> {
        self.relocations.iter()
    }

    /// Get byte offset for given [`Label`]s.
    pub fn label(&self, label: &Label) -> Option<usize> {
        self.labels.get(label).copied()
    }

    /// Try to resolve the [`Relocation`]s
    ///
    /// Call `cb` for each relocation entry. Hereby, the relocations entries are processed
    /// independently from the overall [`State`] (- meaning those are move out beforehand). Thus,
    /// [`try_resolve`](State::try_resolve) is able to modify its internal buffer state. `cb` should return `true` if
    /// the [`Relocation`] was successfully resolved and should be removed from [`State`].
    /// Otherwise [`false`] should be returned and the [`Relocation`] remains unresolved in
    /// [`State`].
    pub fn try_resolve<F: FnMut(&mut Self, &Relocation) -> bool>(&mut self, cb: F) {
        let mut cb = cb;

        // Move relocations out of Self
        let mut relocations = Vec::new();
        core::mem::swap(&mut relocations, &mut self.relocations);

        relocations.retain(|relocation| !cb(self, relocation));

        // Re-add relocations to Self
        if self.relocations.len() != 0 {
            panic!("The internal relocations state must not be modified during the invokation of the callback function!");
        }
        core::mem::swap(&mut relocations, &mut self.relocations);
        assert!(relocations.len() == 0);
    }
}

/// Convert entry to raw (little-endian) byte sequence.
pub trait ByteSequence {
    /// Convert entry to raw (little-endian) byte sequence.
    fn to_bytes(&self) -> &[u8];
}
