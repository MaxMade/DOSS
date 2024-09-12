//! Debug info flag codes.

use core::fmt::Display;

use crate::error;

/// Debug info flag codes.
///
/// See [`DebugInfoFlags.def`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/IR/DebugInfoFlags.def#L27)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flag {
    /// Zero Value.
    Zero = 0,
    /// Private visibility.
    Private = 1,
    /// Protected visibility.
    Protected = 2,
    /// Public visibility.
    Public = 3,
    /// Forward Declaration.
    FwdDecl = (1 << 2),
    #[allow(missing_docs)] /* TODO: Add missing documentation */ AppleBlock = (1 << 3),
    /// Reserved.
    ReservedBit4 = (1 << 4),
    /// Virtual function.
    Virtual = (1 << 5),
    /// Artificial.
    Artificial = (1 << 6),
    /// Explicit function.
    Explicit = (1 << 7),
    /// Prototype.
    Prototyped = (1 << 8),
    /// Objective C class.
    ObjcClassComplete = (1 << 9),
    /// Object Pointer.
    ObjectPointer = (1 << 10),
    /// Vector.
    Vector = (1 << 11),
    /// Static Member.
    StaticMember = (1 << 12),
    /// L-Value reference.
    LValueReference = (1 << 13),
    /// R-Value reference.
    RValueReference = (1 << 14),
    /// Exported symbols.
    ExportSymbols = (1 << 15),
    /// Single inheritance.
    SingleInheritance = (1 << 16),
    /// Multiple inheritance.
    MultipleInheritance = (2 << 16),
    /// Virtual inheritance.
    VirtualInheritance = (3 << 16),
    /// Introduced as virtual function.
    IntroducedVirtual = (1 << 18),
    /// Bitfield.
    BitField = (1 << 19),
    /// No-return function.
    NoReturn = (1 << 20),
    /// Call-by-value passing.
    TypePassByValue = (1 << 22),
    /// Call-by-reference passing.
    TypePassByReference = (1 << 23),
    /// Enum class.
    EnumClass = (1 << 24),
    /// Thunk calling convetion.
    Thunk = (1 << 25),
    #[allow(missing_docs)] /* TODO: Add missing documentation */ NonTrivial = (1 << 26),
    /// Big endian.
    BigEndian = (1 << 27),
    /// Little endian.
    LittleEndian = (1 << 28),
    #[allow(missing_docs)] /* TODO: Add missing documentation */ AllCallsDescribed = (1 << 29),
}

impl Display for Flag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Zero => write!(f, "DIFlagZero"),
            Self::Private => write!(f, "DIFlagPrivate"),
            Self::Protected => write!(f, "DIFlagProtected"),
            Self::Public => write!(f, "DIFlagPublic"),
            Self::FwdDecl => write!(f, "DIFlagFwdDecl"),
            Self::AppleBlock => write!(f, "DIFlagAppleBlock"),
            Self::ReservedBit4 => write!(f, "DIFlagReservedBit4"),
            Self::Virtual => write!(f, "DIFlagVirtual"),
            Self::Artificial => write!(f, "DIFlagArtificial"),
            Self::Explicit => write!(f, "DIFlagExplicit"),
            Self::Prototyped => write!(f, "DIFlagPrototyped"),
            Self::ObjcClassComplete => write!(f, "DIFlagObjcClassComplete"),
            Self::ObjectPointer => write!(f, "DIFlagObjectPointer"),
            Self::Vector => write!(f, "DIFlagVector"),
            Self::StaticMember => write!(f, "DIFlagStaticMember"),
            Self::LValueReference => write!(f, "DIFlagLValueReference"),
            Self::RValueReference => write!(f, "DIFlagRValueReference"),
            Self::ExportSymbols => write!(f, "DIFlagExportSymbols"),
            Self::SingleInheritance => write!(f, "DIFlagSingleInheritance"),
            Self::MultipleInheritance => write!(f, "DIFlagMultipleInheritance"),
            Self::VirtualInheritance => write!(f, "DIFlagVirtualInheritance"),
            Self::IntroducedVirtual => write!(f, "DIFlagIntroducedVirtual"),
            Self::BitField => write!(f, "DIFlagBitField"),
            Self::NoReturn => write!(f, "DIFlagNoReturn"),
            Self::TypePassByValue => write!(f, "DIFlagTypePassByValue"),
            Self::TypePassByReference => write!(f, "DIFlagTypePassByReference"),
            Self::EnumClass => write!(f, "DIFlagEnumClass"),
            Self::Thunk => write!(f, "DIFlagThunk"),
            Self::NonTrivial => write!(f, "DIFlagNonTrivial"),
            Self::BigEndian => write!(f, "DIFlagBigEndian"),
            Self::LittleEndian => write!(f, "DIFlagLittleEndian"),
            Self::AllCallsDescribed => write!(f, "DIFlagAllCallsDescribed"),
        }
    }
}

impl TryFrom<usize> for Flag {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Zero as usize {
            return Ok(Self::Zero);
        } else if value == Self::Private as usize {
            return Ok(Self::Private);
        } else if value == Self::Protected as usize {
            return Ok(Self::Protected);
        } else if value == Self::Public as usize {
            return Ok(Self::Public);
        } else if value == Self::FwdDecl as usize {
            return Ok(Self::FwdDecl);
        } else if value == Self::AppleBlock as usize {
            return Ok(Self::AppleBlock);
        } else if value == Self::ReservedBit4 as usize {
            return Ok(Self::ReservedBit4);
        } else if value == Self::Virtual as usize {
            return Ok(Self::Virtual);
        } else if value == Self::Artificial as usize {
            return Ok(Self::Artificial);
        } else if value == Self::Explicit as usize {
            return Ok(Self::Explicit);
        } else if value == Self::Prototyped as usize {
            return Ok(Self::Prototyped);
        } else if value == Self::ObjcClassComplete as usize {
            return Ok(Self::ObjcClassComplete);
        } else if value == Self::ObjectPointer as usize {
            return Ok(Self::ObjectPointer);
        } else if value == Self::Vector as usize {
            return Ok(Self::Vector);
        } else if value == Self::StaticMember as usize {
            return Ok(Self::StaticMember);
        } else if value == Self::LValueReference as usize {
            return Ok(Self::LValueReference);
        } else if value == Self::RValueReference as usize {
            return Ok(Self::RValueReference);
        } else if value == Self::ExportSymbols as usize {
            return Ok(Self::ExportSymbols);
        } else if value == Self::SingleInheritance as usize {
            return Ok(Self::SingleInheritance);
        } else if value == Self::MultipleInheritance as usize {
            return Ok(Self::MultipleInheritance);
        } else if value == Self::VirtualInheritance as usize {
            return Ok(Self::VirtualInheritance);
        } else if value == Self::IntroducedVirtual as usize {
            return Ok(Self::IntroducedVirtual);
        } else if value == Self::BitField as usize {
            return Ok(Self::BitField);
        } else if value == Self::NoReturn as usize {
            return Ok(Self::NoReturn);
        } else if value == Self::TypePassByValue as usize {
            return Ok(Self::TypePassByValue);
        } else if value == Self::TypePassByReference as usize {
            return Ok(Self::TypePassByReference);
        } else if value == Self::EnumClass as usize {
            return Ok(Self::EnumClass);
        } else if value == Self::Thunk as usize {
            return Ok(Self::Thunk);
        } else if value == Self::NonTrivial as usize {
            return Ok(Self::NonTrivial);
        } else if value == Self::BigEndian as usize {
            return Ok(Self::BigEndian);
        } else if value == Self::LittleEndian as usize {
            return Ok(Self::LittleEndian);
        } else if value == Self::AllCallsDescribed as usize {
            return Ok(Self::AllCallsDescribed);
        } else {
            let error = error::ParserError::InvaliDebugInfoFlag { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
