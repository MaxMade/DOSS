//! (Volatile) State of assembler targeting individual functions.

use core::ffi::c_void;
use core::ptr::NonNull;
use core::slice::Iter;

use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;

use crate::assembler::relocation::Relocation;
use crate::assembler::relocation::RelocationType;
use crate::assembly::operand::Label;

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

    /// Add raw byte sequence.
    pub fn add(&mut self, instruction: &[u8]) {
        self.buffer.extend_from_slice(instruction);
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

    /// Resolve all [`Relocation`]s of type [`RelocationType::Label`] using the (start) position of
    /// the corrosponding allocated
    /// [`WritableBuffer`](crate::assembler::allocator::WritableBuffer).
    pub fn resolve_local_relocations(&mut self, position: NonNull<c_void>) {
        for relocation in self.relocations.iter_mut() {
            let label = match relocation.get_ty() {
                RelocationType::Label(label) => label,
                RelocationType::Address(_) => {
                    /* Nothing to do here! */
                    continue;
                }
            };

            let offset = self.labels.get(&label).unwrap();
            let addr = unsafe { position.byte_add(*offset) };

            relocation.set_address(addr);
        }
    }
}

/// Convert entry to raw (little-endian) byte sequence.
pub trait ByteSequence {
    /// Convert entry to raw (little-endian) byte sequence.
    fn to_bytes(&self) -> &[u8];
}
