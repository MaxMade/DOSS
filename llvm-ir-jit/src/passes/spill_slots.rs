//! Spill slot management.

use alloc::collections::btree_map::BTreeMap;

use crate::arch::arch;
use crate::compiler::symbol::SymbolID;
use crate::lowered::function::Function;
use crate::lowered::operand::LocalVariable;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::VirtualRegister;

/// Spill slot management.
#[derive(Debug)]
pub struct SpillSlots {
    slots: BTreeMap<(SymbolID, Operand), LocalVariable>,
}

impl SpillSlots {
    /// Create new [`SpillSlots`].
    pub const fn new() -> Self {
        Self {
            slots: BTreeMap::new(),
        }
    }

    /// Get or create new spill slot for [`PhysicalRegister`] in [`Function`].
    pub fn get_or_create_phys(
        &mut self,
        function: &mut Function,
        register: &PhysicalRegister,
    ) -> LocalVariable {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        let register = register.resize(arch::WORD_SIZE);
        let operand = Operand::PhysicalRegister(register);

        if let Some(local_var) = self.slots.get(&(symbol_id, operand.clone())) {
            return local_var.clone();
        }

        let local_var = function.allocate_symbol(arch::WORD_SIZE as _, arch::WORD_SIZE as _);
        self.slots.insert((symbol_id, operand), local_var.clone());
        local_var
    }

    /// Get existing spill slot for [`PhysicalRegister`] in [`Function`] (if any).
    pub fn get_phys(
        &self,
        function: &Function,
        register: &PhysicalRegister,
    ) -> Option<LocalVariable> {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        let register = register.resize(arch::WORD_SIZE);
        let operand = Operand::PhysicalRegister(register);
        self.slots.get(&(symbol_id, operand)).cloned()
    }

    /// Get or create new spill slot for [`VirtualRegister`] in [`Function`].
    pub fn get_or_create_virt(
        &mut self,
        function: &mut Function,
        register: &VirtualRegister,
    ) -> LocalVariable {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        assert!(register.size() <= arch::WORD_SIZE);
        let register = register.resize(arch::WORD_SIZE);
        let operand = Operand::VirtualRegister(register);

        if let Some(local_var) = self.slots.get(&(symbol_id, operand.clone())) {
            return local_var.clone();
        }

        let local_var = function.allocate_symbol(arch::WORD_SIZE as _, arch::WORD_SIZE as _);
        self.slots.insert((symbol_id, operand), local_var.clone());
        local_var
    }

    /// Get existing spill slot for [`VirtualRegister`] in [`Function`] (if any).
    pub fn get_virt(
        &self,
        function: &Function,
        register: &VirtualRegister,
    ) -> Option<LocalVariable> {
        let symbol = function.get_symbol();
        let symbol_id = symbol.id();
        let operand = Operand::VirtualRegister(register.clone());
        self.slots.get(&(symbol_id, operand)).cloned()
    }

    /// Clear [`SpillSlots`], removing all entries.
    pub fn clear(&mut self) {
        self.slots.clear();
    }
}
