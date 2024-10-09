//! Operand encoding

/// Mode of memory addressing.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Mod {
    /// Mode for register indirect addressing: `[reg]`
    Indirect = 0b00,
    /// Mode for register indirect addressing with 1-bytes displacement: `[reg] + imm8`
    IndirectDisplacement8 = 0b01,
    /// Mode for register indirect addressing with 4-bytes displacement: `[reg] + imm32`
    IndirectDisplacement32 = 0b10,
    /// Mode for register direct addressing: `reg`
    Direct = 0b11,
}

/// Register definition.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Reg {
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: `AL`, `AX`, `EAX`, `RAX`
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: `R8L`, `R8W`, `R8D`, `R8`
    RaxR8 = 0b000,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: CL, CX, ECX, RCX
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R9L, R9W, R9D, R9
    RcxR9 = 0b001,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: DL, DX, EDX, RDX
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R10L, R10W, R10D, R10
    RdxR10 = 0b010,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: BL, BX, EBX, RBX
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R11L, R11W, R11D, R11
    RbxR11 = 0b011,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: AH, SPL1, SP, ESP, RSP
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R12L, R12W, R12D, R12
    RspR12 = 0b100,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: CH, BPL1, BP, EBP, RBP
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R13L, R13W, R13D, R13
    RbpR13 = 0b101,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: DH, SIL1, SI, ESI, RSI
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R14L, R14W, R14D, R14
    RsiR14 = 0b110,

    /// With [`REX`](crate::assembler::prefix::REX)`.X = 0`: BH, DIL1, DI, EDI, RDI
    /// With [`REX`](crate::assembler::prefix::REX)`.X = 1`: R15L, R15W, R15D, R15
    RdiR15 = 0b111,
}

/// Combined ModR/M byte.
/// ```text
///  7 6 5 4 3 2 1 0
/// +-+-+-+-+-+-+-+-+
/// | | | | | | | | |
/// +-+-+-+-+-+-+-+-+
/// |   |     |     |
/// |-+-|--+--|--+--|
///   |    |     +----> RM
///   |    +----------> REG (or extension of opcode)
///   +---------------> MOD
/// ```
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct ModRM(u8);

impl ModRM {
    /// Create a new [`ModRM`] byte from raw components.
    pub const fn new(mode: u8, reg: u8, rm: u8) -> Self {
        assert!(mode < (1 << 2));
        assert!(reg < (1 << 3));
        assert!(rm < (1 << 3));

        Self(mode << 6 | reg << 3 | rm)
    }
}

impl From<ModRM> for u8 {
    fn from(value: ModRM) -> Self {
        value.0
    }
}

/// *S*cale-*I*ndex-*B*ase byte.
/// ```text
///  7 6 5 4 3 2 1 0
/// +-+-+-+-+-+-+-+-+
/// | | | | | | | | |
/// +-+-+-+-+-+-+-+-+
/// |   |     |     |
/// |-+-|--+--|--+--|
///   |    |     +----> Base
///   |    +----------> Index
///   +---------------> Scale
/// ```
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct SIB(u8);

impl SIB {
    /// Create a new [`SIB`] byte from raw components.
    pub const fn new(scale: u8, index: u8, base: u8) -> Self {
        assert!(scale < (1 << 2));
        assert!(index < (1 << 3));
        assert!(base < (1 << 3));

        Self(scale << 6 | index << 3 | base)
    }
}

impl From<SIB> for u8 {
    fn from(value: SIB) -> Self {
        value.0
    }
}
