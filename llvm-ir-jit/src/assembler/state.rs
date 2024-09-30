//! (Volatile) State of assembler targeting individual functions.

use core::alloc::Layout;

use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::allocator::ExecutableBuffer;
use crate::assembler::assembler::Assembler;
use crate::assembler::assembler::AssemblerError;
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

    /// Add raw instruction sequence.
    pub fn add_instruction(&mut self, instruction: &[u8]) {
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

    /// Get current offset in internal instruction buffer.
    pub fn get_offset(&self) -> usize {
        self.buffer.len()
    }
}

impl<A: Allocator> Assembler<A> {
    /// Write [`State`] to
    pub fn finalize(&mut self, mut state: State) -> Result<ExecutableBuffer, AssemblerError> {
        // Step 1: Allocate writable buffer
        let layout = Layout::from_size_align(state.buffer.len(), arch::FUNCTION_ALIGNMENT).unwrap();
        let mut buffer = match self.allocator.allocate_executable_buffer(layout) {
            Ok(buffer) => buffer,
            Err(error) => {
                log::error!("Unable to allocate writable buffer: {}", error);
                return Err(error);
            }
        };

        // Step 2: Copy internal buffer to buffer
        buffer.write_bytes(&state.buffer[..]);

        // Step 3: Replace all relocation using labels to ones with absolute addresses.
        for relocation in state.relocations.iter_mut() {
            let label = match relocation.get_ty() {
                RelocationType::Label(label) => label,
                RelocationType::Address(_) => {
                    /* Nothing to do here! */
                    continue;
                }
            };

            let offset = state.labels.get(&label).unwrap();
            let addr = unsafe { buffer.get_start().byte_add(*offset) };

            relocation.set_address(addr);
        }

        // Step 4: Apply relocations
        for relocation in state.relocations {
            if let Err(error) = relocation.resolve(&mut buffer) {
                log::error!("Unable to resolve relocation {}: {}", relocation, error);
                return Err(error);
            }
        }

        Ok(self.allocator.promote_executable(buffer))
    }
}
