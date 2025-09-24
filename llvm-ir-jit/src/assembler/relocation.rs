//! Relocations for assembled code.

use core::fmt::Display;

use crate::assembly::operand::Label;

use crate::compiler::symbol::SymbolID;

/// Relocation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelocationType {
    /// Relocation relative to current instruction pointer (`rip` register) for symbols (functions,
    /// variables, etc.).
    Symbol(SymbolID),
    /// Relocation with absolute addresses for external symbols (functions, variables, etc.).
    External(SymbolID),
    /// Relocation relative to current instruction pointer (`rip` register) for function-local
    /// labels.
    Label(Label),
}

impl Display for RelocationType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RelocationType::Symbol(symbol) => write!(f, "{}", symbol),
            RelocationType::External(symbol) => write!(f, "{}", symbol),
            RelocationType::Label(label) => write!(f, "{}", label),
        }
    }
}

/// Relocation width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelocationWidth {
    /// Relocation for 1-Byte value.
    Byte,
    /// Relocation for 2-Bytes value.
    HalfWord,
    /// Relocation for 4-Bytes value.
    Word,
    /// Relocation for 8-Bytes value.
    Quad,
}

impl From<RelocationWidth> for usize {
    fn from(value: RelocationWidth) -> Self {
        match value {
            RelocationWidth::Byte => 1,
            RelocationWidth::HalfWord => 2,
            RelocationWidth::Word => 4,
            RelocationWidth::Quad => 8,
        }
    }
}

impl Display for RelocationWidth {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RelocationWidth::Byte => write!(f, "Byte"),
            RelocationWidth::HalfWord => write!(f, "HalfWord"),
            RelocationWidth::Word => write!(f, "Word"),
            RelocationWidth::Quad => write!(f, "Quad"),
        }
    }
}

/// Relocation
#[derive(Debug, Clone)]
pub struct Relocation {
    instruction_offset: usize,
    instruction_len: usize,
    offset: usize,

    ty: RelocationType,
    width: RelocationWidth,
    addend: isize,
}

impl Relocation {
    /// Create a new [`Relocation`] targeting `.text`.
    ///
    /// Relocate a symbol of type `ty` at `instruction_offset + offset` (relative to the start of the
    /// underlying buffer for `width` byte(s).
    ///
    /// # Details
    /// The x86_64 architecture introduced `RIP`-relative addressing. Hereby, the effective address
    /// is calculated by adding the `offset` to the (start) address of the **next** instruction.
    /// Therefore, the current `instruction_len` is required.
    ///
    /// # Panic
    /// If the `offset` combinded with the `width` is greater than `instruction_len`,
    /// [`text`](Relocation::text) will [`panic`]!
    pub fn text(
        instruction_offset: usize,
        instruction_len: usize,
        offset: usize,
        ty: RelocationType,
        width: RelocationWidth,
        addend: isize,
    ) -> Self {
        if offset + usize::from(width) > instruction_len {
            panic!("Overflowing relocation");
        }

        Self {
            instruction_offset,
            instruction_len,
            offset,
            ty,
            width,
            addend,
        }
    }

    /// Create a new [`Relocation`] targeting `.data`/`.rodata`/`.bss`/....
    ///
    /// Relocate a symbol of type `ty` at `offset` (relative to the start of the
    /// underlying buffer) for `width` byte(s).
    pub fn data(offset: usize, ty: RelocationType, width: RelocationWidth, addend: isize) -> Self {
        Self {
            instruction_offset: 0,
            instruction_len: 0,
            offset,
            ty,
            width,
            addend,
        }
    }

    /// Get instruction offset of [`Relocation`].
    pub fn get_instruction_offset(&self) -> usize {
        self.instruction_offset
    }

    /// Get target instruction length of [`Relocation`].
    pub fn get_instruction_len(&self) -> usize {
        self.instruction_len
    }

    /// Get offset of [`Relocation`].
    pub fn get_offset(&self) -> usize {
        self.offset
    }

    /// Get addend of [`Relocation`].
    pub fn get_addend(&self) -> isize {
        self.addend
    }

    /// Get [`RelocationType`] of [`Relocation`].
    pub fn get_ty(&self) -> &RelocationType {
        &self.ty
    }
    /// Get [`RelocationWidth`] of [`Relocation`].
    pub fn get_width(&self) -> &RelocationWidth {
        &self.width
    }

    /// Update [`SymbolID`] of [`RelocationType`].
    pub fn set_symbol(&mut self, id: SymbolID) {
        self.ty = RelocationType::Symbol(id);
    }
}

impl Display for Relocation {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Relocation[{}:{}]({})",
            self.instruction_offset + self.offset,
            self.instruction_offset + self.offset + usize::from(self.width),
            self.ty
        )
    }
}
