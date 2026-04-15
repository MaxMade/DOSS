//! Spill slot management.

use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;

use crate::lowered::function::Function;
use crate::lowered::operand::LocalVariable;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::VirtualRegister;

/// Spill slot management.
#[derive(Debug)]
pub struct SpillSlots {
    identifier: u32,
    virt_regs: BTreeMap<VirtualRegister, LocalVariable>,
    phys_regs: BTreeMap<PhysicalRegister, LocalVariable>,
}

impl SpillSlots {
    /// Create new [`SpillSlots`].
    pub fn new(function: &Function) -> Self {
        Self {
            identifier: function.local_variables().len() as _,
            virt_regs: BTreeMap::new(),
            phys_regs: BTreeMap::new(),
        }
    }

    /// Get or create new spill slot for [`VirtualRegister`] in [`Function`].
    pub fn get_or_create_for_virt_reg(&mut self, register: &VirtualRegister) -> LocalVariable {
        match self.virt_regs.get(register) {
            Some(slot) => slot.clone(),
            None => {
                let slot =
                    LocalVariable::new(self.identifier, register.size() as _, register.size() as _);
                self.identifier += 1;
                self.virt_regs.insert(register.clone(), slot.clone());
                slot
            }
        }
    }

    /// Get or create new spill slot for [`PhysicalRegister`] in [`Function`].
    pub fn get_or_create_for_phys_reg(&mut self, register: &PhysicalRegister) -> LocalVariable {
        match self.phys_regs.get(register) {
            Some(slot) => slot.clone(),
            None => {
                let slot =
                    LocalVariable::new(self.identifier, register.size() as _, register.size() as _);
                self.identifier += 1;
                self.phys_regs.insert(register.clone(), slot.clone());
                slot
            }
        }
    }

    /// Remove all [`SpillSlots`] and try to add it to the [`Function`].
    pub fn apply(&mut self, function: &mut Function) {
        let mut slots = Vec::with_capacity(self.phys_regs.len() + self.virt_regs.len());

        let mut phys_regs = BTreeMap::new();
        core::mem::swap(&mut phys_regs, &mut self.phys_regs);
        for slot in phys_regs.into_values() {
            slots.push(slot);
        }

        let mut virt_regs = BTreeMap::new();
        core::mem::swap(&mut virt_regs, &mut self.virt_regs);
        for slot in virt_regs.into_values() {
            slots.push(slot);
        }

        slots.sort_by(|a, b| a.identifier.cmp(&b.identifier));

        for slot in slots {
            function.try_add_local_variable(slot);
        }
    }
}
