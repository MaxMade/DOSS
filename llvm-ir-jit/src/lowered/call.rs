//! `CALL` instruction

use core::fmt::Display;
use core::slice::Iter;

use alloc::vec::Vec;

use crate::compiler::symbol::TemporarySymbol;
use crate::debug::location::Location;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::VirtualRegister;

/// `CALL` instructions
#[derive(Debug, Clone)]
pub struct Call {
    idx: InstructionIndex,

    /// Target function.
    target: Operand,

    /// Operand.
    parameters: Vec<Operand>,

    // (Optional) destination operand
    dst: Option<Operand>,

    // List of used caller saved registers
    used_caller_saved_regs: Vec<PhysicalRegister>,

    debug_loc: Option<Location>,

    static_call: Option<StaticCallSource>,
}

/// Source Operand (parameter) for static call
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StaticCallSource {
    parameter: VirtualRegister,
    base_offset: usize,
    callback_offset: usize,
    symbol: TemporarySymbol,
}

impl Display for StaticCallSource {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}+{}({})",
            self.base_offset, self.callback_offset, self.parameter
        )
    }
}

impl StaticCallSource {
    /// Create a new [`StaticCallSource`].
    pub fn new(
        parameter: VirtualRegister,
        base_offset: usize,
        callback_offset: usize,
        symbol: TemporarySymbol,
    ) -> Self {
        Self {
            parameter,
            base_offset,
            callback_offset,
            symbol,
        }
    }

    /// Get [`TemporarySymbol`].
    pub fn symbol(&self) -> &TemporarySymbol {
        &self.symbol
    }

    /// Get source parameter.
    pub fn paramter(&self) -> &VirtualRegister {
        &self.parameter
    }

    /// Get byte offset of callback structure relative to beginning.
    ///
    /// # Example
    /// ```c
    /// struct ops {
    ///     void (*foo)(void);
    ///     void (*bar)(void);
    /// };
    ///
    /// struct state {
    ///     int x;
    ///     int y;
    ///     struct ops ops;
    /// };
    ///
    /// struct state *state = ...;
    ///
    /// // Base Offset: offsetof(typeof(*state), ops)
    /// ```
    pub fn base_offset(&self) -> usize {
        self.base_offset
    }

    /// Get byte offset of callback relative to struct beginning.
    ///
    /// # Example
    /// ```c
    /// struct ops {
    ///     void (*foo)(void);
    ///     void (*bar)(void);
    /// };
    ///
    /// struct state {
    ///     int x;
    ///     int y;
    ///     struct ops ops;
    /// };
    ///
    /// struct state *state = ...;
    ///
    /// // Callback Offset: offsetof(struct ops, bar)
    /// ```
    pub fn callback_offset(&self) -> usize {
        self.callback_offset
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "call {}", self.target)?;
        write!(f, " (using [")?;
        for (i, parameter) in self.parameters.iter().enumerate() {
            if i != self.parameters.len() - 1 {
                write!(f, "{}, ", parameter)?;
            } else {
                write!(f, "{}", parameter)?;
            }
        }
        write!(f, "])")?;
        Ok(())
    }
}

impl Call {
    /// Create a new lowered `Call` instruction.
    pub fn new<Iter: Iterator<Item = Operand>>(
        parameters: Iter,
        target: Operand,
        dst: Option<Operand>,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            target,
            parameters: Vec::from_iter(parameters),
            dst,
            used_caller_saved_regs: Vec::new(),
            debug_loc: None,
            static_call: None,
        }
    }

    /// Get call target [`Operand`].
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Set call target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get parameter [`Operand`]s.
    pub fn get_parameters(&self) -> Iter<'_, Operand> {
        self.parameters.iter()
    }

    /// Set parameter [`Operand`]s.
    pub fn set_parameters<Iter: Iterator<Item = Operand>>(&mut self, parameters: Iter) {
        self.parameters.clear();
        self.parameters.extend(parameters);
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> Option<&Operand> {
        self.dst.as_ref()
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Option<Operand>) {
        self.dst = dst;
    }

    /// Get [`StaticCallSource`].
    pub fn get_static_call_info(&self) -> Option<&StaticCallSource> {
        self.static_call.as_ref()
    }

    /// Set [`StaticCallSource`].
    pub fn set_static_call_info(&mut self, src: Option<StaticCallSource>) {
        self.static_call = src;
    }

    /// Get an [`Iterator`] over all active caller-saved [`PhysicalRegister`]s.
    pub fn used_caller_saved_regs(&self) -> Iter<'_, PhysicalRegister> {
        self.used_caller_saved_regs.iter()
    }

    /// Get an [`Iterator`] over all active caller-saved [`PhysicalRegister`]s.
    pub fn set_used_caller_saved_regs<Iter: Iterator<Item = PhysicalRegister>>(
        &mut self,
        phys_regs: Iter,
    ) {
        self.used_caller_saved_regs.clear();
        self.used_caller_saved_regs.extend(phys_regs);
    }
}

impl LoweredInstruction for Call {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.target);

        for paramter in self.parameters.iter() {
            f(paramter);
        }
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        if let Some(dst) = &self.dst {
            let mut f = f;
            f(dst);
        }
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.target);

        for paramter in self.parameters.iter_mut() {
            f(paramter);
        }
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        if let Some(dst) = &mut self.dst {
            let mut f = f;
            f(dst);
        }
    }
}
