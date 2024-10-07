//! Relocations for assembled code.

use core::ffi::c_void;
use core::fmt::Display;
use core::ptr::NonNull;

use crate::assembly::operand::Label;

use crate::assembler::allocator::WritableBuffer;
use crate::assembler::assembler::AssemblerError;

/// Relocation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelocationType {
    /// Relocation relative to current instruction pointer (`rip` register) for addresses
    /// (functions, variables, etc.).
    Address(NonNull<c_void>),
    /// Relocation relative to current instruction pointer (`rip` register) for function-local
    /// labels.
    Label(Label),
}

impl Display for RelocationType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RelocationType::Address(relocation) => write!(f, "{:p}", relocation),
            RelocationType::Label(relocation) => write!(f, "{}", relocation),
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
}

impl Relocation {
    /// Create a new [`Relocation`].
    ///
    /// Relocate a symbol of type `ty` at `instruction_offset + offset` (relative to the start of the
    /// [`WritableBuffer`]) for `width` byte(s).
    ///
    /// # Details
    /// The x86_64 architecture introduced `RIP`-relative addressing. Hereby, the effective address
    /// is calculated by adding the `offset` to the (start) address of the **next** instruction.
    /// Therefore, the current `instruction_len` is required.
    ///
    /// # Panic
    /// If the `offset` combinded with the `width` is greater than `instruction_len`,
    /// [`new`](Relocation::new) will [`panic`]!
    pub fn new(
        instruction_offset: usize,
        instruction_len: usize,
        offset: usize,
        ty: RelocationType,
        width: RelocationWidth,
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

    /// Get [`RelocationType`] of [`Relocation`].
    pub fn get_ty(&self) -> &RelocationType {
        &self.ty
    }
    /// Get [`RelocationWidth`] of [`Relocation`].
    pub fn get_width(&self) -> &RelocationWidth {
        &self.width
    }

    /// Update `addr`ess of [`RelocationType`].
    pub fn set_address(&mut self, addr: NonNull<c_void>) {
        self.ty = RelocationType::Address(addr);
    }

    /// Resolve relocation based on current instruction pointer (`ip`).
    ///
    /// # Panics
    /// If a [`Relocation`] of type [`Label`](RelocationType::Label) is passed,
    /// [`resolve`](Relocation::resolve) will [`panic`].
    pub fn resolve(&self, buffer: &mut WritableBuffer) -> Result<(), AssemblerError> {
        // Get target absolute address from relocation
        let addr = match self.ty {
            RelocationType::Address(addr) => addr,
            RelocationType::Label(label) => panic!("Unable to resolve Label {}", label),
        };

        // Calculate relocation value in respect to next instruction pointer.
        let next_ip = unsafe {
            buffer
                .get_start()
                .byte_add(self.instruction_offset + self.instruction_len)
        };
        let relative_offset = unsafe { addr.offset_from(next_ip) };
        let value: &[u8] = match self.width {
            RelocationWidth::Byte => &i8::try_from(relative_offset)
                .map(|value| value.to_le_bytes())
                .map_err(|_| AssemblerError::InvalidRelocation)?,
            RelocationWidth::HalfWord => &i16::try_from(relative_offset)
                .map(|value| value.to_le_bytes())
                .map_err(|_| AssemblerError::InvalidRelocation)?,
            RelocationWidth::Word => &i32::try_from(relative_offset)
                .map(|value| value.to_le_bytes())
                .map_err(|_| AssemblerError::InvalidRelocation)?,
            RelocationWidth::Quad => &i64::try_from(relative_offset)
                .map(|value| value.to_le_bytes())
                .map_err(|_| AssemblerError::InvalidRelocation)?,
        };

        // Apply relocation
        let saved_offset = buffer.get_cursor_position();
        buffer.set_cursor_position(self.instruction_offset + self.offset);
        buffer.write_bytes(value);
        buffer.set_cursor_position(saved_offset);

        Ok(())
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
