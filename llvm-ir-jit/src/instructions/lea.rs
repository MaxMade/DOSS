//! `LEA` instructions

use core::fmt::Display;

use crate::debug::location::Location;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Immediate;
use crate::instructions::operand::Operand;

/// `LEA` instructions
#[derive(Debug, Clone)]
pub struct Lea {
    idx: InstructionIndex,

    /// Destination operand.
    dst: Operand,
    /// Source operand.
    src: Operand,
    /// (Optional) index within e.g. arrays.
    index: Option<Operand>,
    /// (Optional) scale for index e.g. arrays.
    scale: Option<Immediate>,
    /// (Optional) offset for e.g. structs.
    displacement: Option<Immediate>,

    debug_loc: Option<Location>,
}

impl Display for Lea {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(
            f,
            "lea {}, {} + {} * {} + {}",
            self.dst,
            self.src,
            self.index
                .as_ref()
                .unwrap_or(&Operand::Immediate(Immediate::Imm8(0))),
            self.scale.as_ref().unwrap_or(&Immediate::Imm8(1)),
            self.displacement.as_ref().unwrap_or(&Immediate::Imm8(0)),
        )
    }
}

impl Lea {
    /// Create a new lowered `Lea` instruction.
    pub const fn new(
        src: Operand,
        dst: Operand,
        index: Option<Operand>,
        scale: Option<Immediate>,
        displacement: Option<Immediate>,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            index,
            scale,
            displacement,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set `index` [`Operand`].
    pub fn set_index(&mut self, index: Option<Operand>) {
        self.index = index;
    }

    ///Get `index` [`Operand`].
    pub fn get_index(&self) -> Option<&Operand> {
        self.index.as_ref()
    }

    /// Set `scale`.
    pub fn set_scale(&mut self, scale: Option<Immediate>) {
        self.scale = scale;
    }

    ///Get `scale`.
    pub fn get_scale(&self) -> Option<&Immediate> {
        self.scale.as_ref()
    }

    /// Set `displacement`.
    pub fn set_displacement(&mut self, displacement: Option<Immediate>) {
        self.displacement = displacement;
    }

    ///Get `displacement`.
    pub fn get_displacement(&self) -> Option<&Immediate> {
        self.displacement.as_ref()
    }
}

impl LoweredInstruction for Lea {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        if let Some(index) = &self.index {
            f(index);
        }
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        if let Some(index) = &mut self.index {
            f(index);
        }
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}
