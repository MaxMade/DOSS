//! x86_64 `MOV`/`MOVSX` instructions

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `MOV` instruction
#[derive(Debug, Clone)]
pub struct Mov {
    src: Operands,
    dst: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Mov {
    /// Create a new `MOV` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self {
            src,
            dst,
            prefix: None,
            debug_loc: None,
        }
    }
    /// Create a new `MOV` instruction with [`Prefix`].
    pub const fn new_with_prefix(src: Operands, dst: Operands, prefix: Prefix) -> Self {
        Self {
            src,
            dst,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        match self.src {
            Operands::Register(_) => {
                write!(f, "mov {}, {}", self.src, self.dst)
            }
            _ => {
                write!(
                    f,
                    "mov{} {}, {}",
                    Operands::binary_instruction_suffix(&self.src, &self.dst),
                    self.src,
                    self.dst
                )
            }
        }
    }
}

impl AssemblyInstruction for Mov {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        Some(&self.dst)
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.src)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `MOVSX` instruction
#[derive(Debug, Clone)]
pub struct MovSX {
    src: Operands,
    dst: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl MovSX {
    /// Create a new `MOVSX` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self {
            src,
            dst,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOVSX` instruction with [`Prefix`].
    pub const fn new_with_prefix(src: Operands, dst: Operands, prefix: Prefix) -> Self {
        Self {
            src,
            dst,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for MovSX {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "movsx{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

impl AssemblyInstruction for MovSX {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        Some(&self.dst)
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.src)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `MOVZX` instruction
#[derive(Debug, Clone)]
pub struct MovZX {
    src: Operands,
    dst: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl MovZX {
    /// Create a new `MOVZX` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self {
            src,
            dst,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOVZX` instruction with [`Prefix`].
    pub const fn new_with_prefix(src: Operands, dst: Operands, prefix: Prefix) -> Self {
        Self {
            src,
            dst,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for MovZX {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "movzx{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

impl AssemblyInstruction for MovZX {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        Some(&self.dst)
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.src)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `MOVSB` instruction
#[derive(Debug, Clone)]
pub struct MovSB {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl MovSB {
    /// Create a new `MOVS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOVS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for MovSB {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "movsb",)
    }
}

impl AssemblyInstruction for MovSB {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `MOVSW` instruction
#[derive(Debug, Clone)]
pub struct MovSW {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl MovSW {
    /// Create a new `MOVS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOVS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for MovSW {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "movsw",)
    }
}

impl AssemblyInstruction for MovSW {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `MOVSD` instruction
#[derive(Debug, Clone)]
pub struct MovSD {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl MovSD {
    /// Create a new `MOVS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOVS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for MovSD {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "movsd",)
    }
}

impl AssemblyInstruction for MovSD {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `MOVSQ` instruction
#[derive(Debug, Clone)]
pub struct MovSQ {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl MovSQ {
    /// Create a new `MOVS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOVS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for MovSQ {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "movsq",)
    }
}

impl AssemblyInstruction for MovSQ {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `STOSB` instruction
#[derive(Debug, Clone)]
pub struct StoSB {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl StoSB {
    /// Create a new `STOS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `STOS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for StoSB {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "stosb",)
    }
}

impl AssemblyInstruction for StoSB {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `STOSW` instruction
#[derive(Debug, Clone)]
pub struct StoSW {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl StoSW {
    /// Create a new `STOS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `STOS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for StoSW {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "stosw",)
    }
}

impl AssemblyInstruction for StoSW {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `STOSD` instruction
#[derive(Debug, Clone)]
pub struct StoSD {
    prefix: Option<Prefix>,
    debug_loc: Option<Location>,
}

impl StoSD {
    /// Create a new `STOS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `STOS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for StoSD {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "stosd",)
    }
}

impl AssemblyInstruction for StoSD {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `STOSQ` instruction
#[derive(Debug, Clone)]
pub struct StoSQ {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl StoSQ {
    /// Create a new `STOS` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `STOS` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for StoSQ {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "stosq",)
    }
}

impl AssemblyInstruction for StoSQ {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
