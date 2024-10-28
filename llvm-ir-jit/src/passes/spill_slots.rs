//! Spill slot management.

use alloc::collections::btree_map::BTreeMap;

use crate::arch::arch;
use crate::instructions::function::Function;
use crate::instructions::function::FunctionIndex;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::PhysicalRegister;

/// Spill slot management.
#[derive(Debug)]
pub struct SpillSlots {
    slots: BTreeMap<(FunctionIndex, PhysicalRegister), LocalSymbol>,
}

impl SpillSlots {
    /// Create new [`SpillSlots`].
    pub const fn new() -> Self {
        Self {
            slots: BTreeMap::new(),
        }
    }

    /// Get or create new spill slot for [`PhysicalRegister`] in [`Function`].
    pub fn get_or_create(
        &mut self,
        function: &mut Function,
        register: PhysicalRegister,
    ) -> LocalSymbol {
        let function_idx = function.get_idx();
        let register = register.resize(arch::WORD_SIZE);

        if let Some(symbol) = self.slots.get(&(function_idx, register.clone())) {
            return symbol.clone();
        }

        let symbol = function.allocate_symbol(register.size() as _, register.size() as _);
        self.slots.insert((function_idx, register), symbol);
        self.slots.get(&(function_idx, register)).unwrap().clone()
    }

    /// Get existing spill slot for [`PhysicalRegister`] in [`Function`] (if any).
    pub fn get(
        &self,
        function: &Function,
        register: PhysicalRegister,
    ) -> Option<LocalSymbol> {
        let function_idx = function.get_idx();
        let register = register.resize(arch::WORD_SIZE);
        self.slots.get(&(function_idx, register.clone())).cloned()
    }
}
