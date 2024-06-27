//! `LEA` instructions

use core::fmt::Display;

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
}

impl Display for Lea {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set `index`.
    pub fn set_index(&mut self, index: Option<Operand>) {
        self.index = index;
    }

    ///Get `index`.
    pub fn get_index(&self) -> Option<Operand> {
        self.index.clone()
    }

    /// Set `scale`.
    pub fn set_scale(&mut self, scale: Option<Immediate>) {
        self.scale = scale;
    }

    ///Get `scale`.
    pub fn get_scale(&self) -> Option<Immediate> {
        self.scale.clone()
    }

    /// Set `displacement`.
    pub fn set_displacement(&mut self, displacement: Option<Immediate>) {
        self.displacement = displacement;
    }

    ///Get `displacement`.
    pub fn get_displacement(&self) -> Option<Immediate> {
        self.displacement.clone()
    }
}

impl LoweredInstruction for Lea {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}
