use alloc::vec::Vec;
use core::convert::TryFrom;
use core::fmt::Display;

use crate::error;

// Function Opcodes
//
// See:
// * [Terminator Instructions](https://llvm.org/docs/LangRef.html#terminator-instructions)
// * [Unary Operations](https://llvm.org/docs/LangRef.html#unary-operations)
// * [Binary Operations](https://llvm.org/docs/LangRef.html#binary-operations)
// * [Bitwise Binary Operations](https://llvm.org/docs/LangRef.html#bitwise-binary-operations)
// * [Vector Operations](https://llvm.org/docs/LangRef.html#vector-operations)
// * [Memory Access and Addressing Operations](https://llvm.org/docs/LangRef.html#memory-access-and-addressing-operations)
// * [Conversion Operations](https://llvm.org/docs/LangRef.html#conversion-operations)
// * [Other Operations](https://llvm.org/docs/LangRef.html#other-operations)
#[derive(Debug, PartialEq, Eq)]
pub enum FunctionCode {
    /// Declare a new function.
    DeclareBlocks = 1,
    /// Binary operation.
    InstBinop = 2,
    /// Cast operation.
    InstCast = 3,
    /// Select operation. Select one value based on a condition.
    InstSelect = 5,
    /// Extract element operation. Extract a single value from a vector at a specified index.
    InstExtractElt = 6,
    /// Insert element operation. Insert a single value into a vector at a specified index.
    InstInsertElt = 7,
    /// Shuffle vector operation. Construct a permutation of elements from two input
    /// vectors, returning a vector with the same element type as the input and length that is the
    /// same as the shuffle mask.
    InstShuffleVec = 8,
    /// Compare operation.
    InstCmp = 9,
    /// Return operation.
    InstRet = 10,
    /// Branch operation.
    InstBr = 11,
    /// Switch operation.
    InstSwitch = 12,
    /// Invoke operation. Transfer control flow to specified function (as *normal function call* or
    /// *exception invocation*).
    InstInvoke = 13,
    /// Pseudo unreachable operation (used by optimizer).
    InstUnreachable = 15,
    /// Phi operation.
    InstPhi = 16,
    /// Alloca operation.
    InstAlloca = 19,
    /// Load operation.
    InstLoad = 20,
    /// Variable argument operation. Access arguments passed through the variable argument area of
    /// a function call.
    InstVaarg = 23,
    /// Extract value operation. Extract the value of a member field from an aggregate value.
    InstExtractVal = 26,
    /// Insert value operation. Insert the value into a member field from of an aggregate value.
    InstInsertVal = 27,
    /// Compare operation.
    InstCmp2 = 28,
    // TODO: Add documentation for FunctionCode::InstVselect.
    InstVselect = 29,
    /// Indirect branch operation. Perform an direct branch to a label within the current
    /// function.
    InstIndirectBr = 31,
    /// Pseudo debugging-operation. Specify the associated source code location.
    DebugLocAgain = 33,
    // Function call operation.
    InstCall = 34,
    /// Pseudo debugging-operation. Specify the associated source code location.
    DebugLoc = 35,
    // Fence operation. Implement ordering constraints of *synchronizes-with* edges.
    InstFence = 36,
    // TODO: Add documentation for FunctionCode::InstResume.
    InstResume = 39,
    /// Atomic load operation.
    InstLoadAtomic = 41,
    /// Get-element-pointer value operation. Get the address of a subelement of an aggregate data
    /// structure.
    InstGep = 43,
    /// Store operation.
    InstStore = 44,
    /// Atomic store operation.
    InstStoreAtomic = 45,
    // Atomic compare-exchange operation.
    InstCmpxchg = 46,
    // TODO: Add documentation for FunctionCode::InstLandingPad.
    InstLandingPad = 47,
    // TODO: Add documentation for FunctionCode::InstCleanupRet.
    InstCleanupRet = 48,
    // TODO: Add documentation for FunctionCode::InstCatchRet.
    InstCatchRet = 49,
    // TODO: Add documentation for FunctionCode::InstCatchPad.
    InstCatchPad = 50,
    // TODO: Add documentation for FunctionCode::InstCleanupPad.
    InstCleanupPad = 51,
    // TODO: Add documentation for FunctionCode::InstCatchSwitch.
    InstCatchSwitch = 52,
    // TODO: Add documentation for FunctionCode::OperandBundle.
    OperandBundle = 55,
    /// Unary operation.
    InstUnop = 56,
    /// Call branch operations. Transfer control flow to specified function, with the possibility
    /// of control flow transfer to either the `fallthrough` label or one of the `indirect` labels.
    InstCallbr = 57,
    /// Freeze operation. Stop propagation of `undef` and `poison` values.
    InstFreeze = 58,
    /// Atomic read-write-modify operation.
    InstAtomicRMW = 59,
    /// Block address operation. Compute the address of the specified basic block.
    BlockaddrUsers = 60,
}

impl Display for FunctionCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::DeclareBlocks => write!(f, "DeclareBlocks"),
            Self::InstBinop => write!(f, "InstBinop"),
            Self::InstCast => write!(f, "InstCast"),
            Self::InstSelect => write!(f, "InstSelect"),
            Self::InstExtractElt => write!(f, "InstExtractElt"),
            Self::InstInsertElt => write!(f, "InstInsertElt"),
            Self::InstShuffleVec => write!(f, "InstShuffleVec"),
            Self::InstCmp => write!(f, "InstCmp"),
            Self::InstRet => write!(f, "InstRet"),
            Self::InstBr => write!(f, "InstBr"),
            Self::InstSwitch => write!(f, "InstSwitch"),
            Self::InstInvoke => write!(f, "InstInvoke"),
            Self::InstUnreachable => write!(f, "InstUnreachable"),
            Self::InstPhi => write!(f, "InstPhi"),
            Self::InstAlloca => write!(f, "InstAlloca"),
            Self::InstLoad => write!(f, "InstLoad"),
            Self::InstVaarg => write!(f, "InstVaarg"),
            Self::InstExtractVal => write!(f, "InstExtractVal"),
            Self::InstInsertVal => write!(f, "InstInsertVal"),
            Self::InstCmp2 => write!(f, "InstCmp2"),
            Self::InstVselect => write!(f, "InstVselect"),
            Self::InstIndirectBr => write!(f, "InstIndirectBr"),
            Self::InstCall => write!(f, "InstCall"),
            Self::DebugLocAgain => write!(f, "DebugLoc"),
            Self::DebugLoc => write!(f, "DebugLoc"),
            Self::InstFence => write!(f, "InstFence"),
            Self::InstResume => write!(f, "InstResume"),
            Self::InstLoadAtomic => write!(f, "InstLoadAtomic"),
            Self::InstGep => write!(f, "InstGep"),
            Self::InstStore => write!(f, "InstStore"),
            Self::InstStoreAtomic => write!(f, "InstStoreAtomic"),
            Self::InstCmpxchg => write!(f, "InstCmpxchg"),
            Self::InstLandingPad => write!(f, "InstLandingPad"),
            Self::InstCleanupRet => write!(f, "InstCleanupRet"),
            Self::InstCatchRet => write!(f, "InstCatchRet"),
            Self::InstCatchPad => write!(f, "InstCatchPad"),
            Self::InstCleanupPad => write!(f, "InstCleanupPad"),
            Self::InstCatchSwitch => write!(f, "InstCatchSwitch"),
            Self::OperandBundle => write!(f, "OperandBundle"),
            Self::InstUnop => write!(f, "InstUnop"),
            Self::InstCallbr => write!(f, "InstCallbr"),
            Self::InstFreeze => write!(f, "InstFreeze"),
            Self::InstAtomicRMW => write!(f, "InstAtomicRMW"),
            Self::BlockaddrUsers => write!(f, "BlockaddrUsers"),
        }
    }
}

impl TryFrom<usize> for FunctionCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::DeclareBlocks as usize {
            Ok(Self::DeclareBlocks)
        } else if value == Self::InstBinop as usize {
            Ok(Self::InstBinop)
        } else if value == Self::InstCast as usize {
            Ok(Self::InstCast)
        } else if value == Self::InstSelect as usize {
            Ok(Self::InstSelect)
        } else if value == Self::InstExtractElt as usize {
            Ok(Self::InstExtractElt)
        } else if value == Self::InstInsertElt as usize {
            Ok(Self::InstInsertElt)
        } else if value == Self::InstShuffleVec as usize {
            Ok(Self::InstShuffleVec)
        } else if value == Self::InstCmp as usize {
            Ok(Self::InstCmp)
        } else if value == Self::InstRet as usize {
            Ok(Self::InstRet)
        } else if value == Self::InstBr as usize {
            Ok(Self::InstBr)
        } else if value == Self::InstSwitch as usize {
            Ok(Self::InstSwitch)
        } else if value == Self::InstInvoke as usize {
            Ok(Self::InstInvoke)
        } else if value == Self::InstUnreachable as usize {
            Ok(Self::InstUnreachable)
        } else if value == Self::InstPhi as usize {
            Ok(Self::InstPhi)
        } else if value == Self::InstAlloca as usize {
            Ok(Self::InstAlloca)
        } else if value == Self::InstLoad as usize {
            Ok(Self::InstLoad)
        } else if value == Self::InstVaarg as usize {
            Ok(Self::InstVaarg)
        } else if value == Self::InstExtractVal as usize {
            Ok(Self::InstExtractVal)
        } else if value == Self::InstInsertVal as usize {
            Ok(Self::InstInsertVal)
        } else if value == Self::InstCmp2 as usize {
            Ok(Self::InstCmp2)
        } else if value == Self::InstVselect as usize {
            Ok(Self::InstVselect)
        } else if value == Self::InstIndirectBr as usize {
            Ok(Self::InstIndirectBr)
        } else if value == Self::InstCall as usize {
            Ok(Self::InstCall)
        } else if value == Self::DebugLocAgain as usize {
            Ok(Self::DebugLocAgain)
        } else if value == Self::DebugLoc as usize {
            Ok(Self::DebugLoc)
        } else if value == Self::InstFence as usize {
            Ok(Self::InstFence)
        } else if value == Self::InstResume as usize {
            Ok(Self::InstResume)
        } else if value == Self::InstLoadAtomic as usize {
            Ok(Self::InstLoadAtomic)
        } else if value == Self::InstGep as usize {
            Ok(Self::InstGep)
        } else if value == Self::InstStore as usize {
            Ok(Self::InstStore)
        } else if value == Self::InstStoreAtomic as usize {
            Ok(Self::InstStoreAtomic)
        } else if value == Self::InstCmpxchg as usize {
            Ok(Self::InstCmpxchg)
        } else if value == Self::InstLandingPad as usize {
            Ok(Self::InstLandingPad)
        } else if value == Self::InstCleanupRet as usize {
            Ok(Self::InstCleanupRet)
        } else if value == Self::InstCatchRet as usize {
            Ok(Self::InstCatchRet)
        } else if value == Self::InstCatchPad as usize {
            Ok(Self::InstCatchPad)
        } else if value == Self::InstCleanupPad as usize {
            Ok(Self::InstCleanupPad)
        } else if value == Self::InstCatchSwitch as usize {
            Ok(Self::InstCatchSwitch)
        } else if value == Self::OperandBundle as usize {
            Ok(Self::OperandBundle)
        } else if value == Self::InstUnop as usize {
            Ok(Self::InstUnop)
        } else if value == Self::InstCallbr as usize {
            Ok(Self::InstCallbr)
        } else if value == Self::InstFreeze as usize {
            Ok(Self::InstFreeze)
        } else if value == Self::InstAtomicRMW as usize {
            Ok(Self::InstAtomicRMW)
        } else if value == Self::BlockaddrUsers as usize {
            Ok(Self::BlockaddrUsers)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum CastOpcode {
    Trunc = 0,
    ZExt = 1,
    SExt = 2,
    FpToUi = 3,
    FpToSi = 4,
    UiToFp = 5,
    SiToFp = 6,
    FpTrunc = 7,
    FpExt = 8,
    PtrToInt = 9,
    IntToPtr = 10,
    BitCast = 11,
    AddrspaceCast = 12,
}

impl Display for CastOpcode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Trunc => write!(f, "trunc"),
            Self::ZExt => write!(f, "zext"),
            Self::SExt => write!(f, "sext"),
            Self::FpToUi => write!(f, "fptoui"),
            Self::FpToSi => write!(f, "fptosi"),
            Self::UiToFp => write!(f, "uitofp"),
            Self::SiToFp => write!(f, "sitofp"),
            Self::FpTrunc => write!(f, "fptrunc"),
            Self::FpExt => write!(f, "fpext"),
            Self::PtrToInt => write!(f, "ptrtoint"),
            Self::IntToPtr => write!(f, "inttoptr"),
            Self::BitCast => write!(f, "bitcast"),
            Self::AddrspaceCast => write!(f, "addrspacecast"),
        }
    }
}

impl TryFrom<usize> for CastOpcode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Trunc as usize {
            Ok(Self::Trunc)
        } else if value == Self::ZExt as usize {
            Ok(Self::ZExt)
        } else if value == Self::SExt as usize {
            Ok(Self::SExt)
        } else if value == Self::FpToUi as usize {
            Ok(Self::FpToUi)
        } else if value == Self::FpToSi as usize {
            Ok(Self::FpToSi)
        } else if value == Self::UiToFp as usize {
            Ok(Self::UiToFp)
        } else if value == Self::SiToFp as usize {
            Ok(Self::SiToFp)
        } else if value == Self::FpTrunc as usize {
            Ok(Self::FpTrunc)
        } else if value == Self::FpExt as usize {
            Ok(Self::FpExt)
        } else if value == Self::PtrToInt as usize {
            Ok(Self::PtrToInt)
        } else if value == Self::IntToPtr as usize {
            Ok(Self::IntToPtr)
        } else if value == Self::BitCast as usize {
            Ok(Self::BitCast)
        } else if value == Self::AddrspaceCast as usize {
            Ok(Self::AddrspaceCast)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum UnaryOpcode {
    FNeg = 0,
}

impl Display for UnaryOpcode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::FNeg => write!(f, "FNeg"),
        }
    }
}

impl TryFrom<usize> for UnaryOpcode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::FNeg as usize {
            Ok(Self::FNeg)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryOpcode {
    Add = 0,
    Sub = 1,
    Mul = 2,
    Udiv = 3,
    Sdiv = 4,
    Urem = 5,
    Srem = 6,
    Shl = 7,
    Lshr = 8,
    Ashr = 9,
    And = 10,
    Or = 11,
    Xor = 12,
}

impl Display for BinaryOpcode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Add => write!(f, "add"),
            Self::Sub => write!(f, "sub"),
            Self::Mul => write!(f, "mul"),
            Self::Udiv => write!(f, "udiv"),
            Self::Sdiv => write!(f, "sdiv"),
            Self::Urem => write!(f, "urem"),
            Self::Srem => write!(f, "srem"),
            Self::Shl => write!(f, "shl"),
            Self::Lshr => write!(f, "lshr"),
            Self::Ashr => write!(f, "ashr"),
            Self::And => write!(f, "and"),
            Self::Or => write!(f, "or"),
            Self::Xor => write!(f, "xor"),
        }
    }
}

impl TryFrom<usize> for BinaryOpcode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Add as usize {
            Ok(Self::Add)
        } else if value == Self::Sub as usize {
            Ok(Self::Sub)
        } else if value == Self::Mul as usize {
            Ok(Self::Mul)
        } else if value == Self::Udiv as usize {
            Ok(Self::Udiv)
        } else if value == Self::Sdiv as usize {
            Ok(Self::Sdiv)
        } else if value == Self::Urem as usize {
            Ok(Self::Urem)
        } else if value == Self::Srem as usize {
            Ok(Self::Srem)
        } else if value == Self::Shl as usize {
            Ok(Self::Shl)
        } else if value == Self::Lshr as usize {
            Ok(Self::Lshr)
        } else if value == Self::Ashr as usize {
            Ok(Self::Ashr)
        } else if value == Self::And as usize {
            Ok(Self::And)
        } else if value == Self::Or as usize {
            Ok(Self::Or)
        } else if value == Self::Xor as usize {
            Ok(Self::Xor)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RMWOperation {
    Xchg = 0,
    Add = 1,
    Sub = 2,
    And = 3,
    Nand = 4,
    Or = 5,
    Xor = 6,
    Max = 7,
    Min = 8,
    Umax = 9,
    Umin = 10,
    Fadd = 11,
    Fsub = 12,
    Fmax = 13,
    Fmin = 14,
}

impl Display for RMWOperation {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Xchg => write!(f, "xchg"),
            Self::Add => write!(f, "add"),
            Self::Sub => write!(f, "sub"),
            Self::And => write!(f, "and"),
            Self::Nand => write!(f, "nand"),
            Self::Or => write!(f, "or"),
            Self::Xor => write!(f, "xor"),
            Self::Max => write!(f, "max"),
            Self::Min => write!(f, "min"),
            Self::Umax => write!(f, "umax"),
            Self::Umin => write!(f, "umin"),
            Self::Fadd => write!(f, "fadd"),
            Self::Fsub => write!(f, "fsub"),
            Self::Fmax => write!(f, "fmax"),
            Self::Fmin => write!(f, "fmin"),
        }
    }
}

impl TryFrom<usize> for RMWOperation {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Xchg as usize {
            Ok(Self::Xchg)
        } else if value == Self::Add as usize {
            Ok(Self::Add)
        } else if value == Self::Sub as usize {
            Ok(Self::Sub)
        } else if value == Self::And as usize {
            Ok(Self::And)
        } else if value == Self::Nand as usize {
            Ok(Self::Nand)
        } else if value == Self::Or as usize {
            Ok(Self::Or)
        } else if value == Self::Xor as usize {
            Ok(Self::Xor)
        } else if value == Self::Max as usize {
            Ok(Self::Max)
        } else if value == Self::Min as usize {
            Ok(Self::Min)
        } else if value == Self::Umax as usize {
            Ok(Self::Umax)
        } else if value == Self::Umin as usize {
            Ok(Self::Umin)
        } else if value == Self::Fadd as usize {
            Ok(Self::Fadd)
        } else if value == Self::Fsub as usize {
            Ok(Self::Fsub)
        } else if value == Self::Fmax as usize {
            Ok(Self::Fmax)
        } else if value == Self::Fmin as usize {
            Ok(Self::Fmin)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BinOpOverflowFlag {
    NoUnsignedWrap = 0,
    NoSignedWrap = 1,
}

impl Display for BinOpOverflowFlag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoUnsignedWrap => write!(f, "NoUnsignedWrap"),
            Self::NoSignedWrap => write!(f, "NoSignedWrap"),
        }
    }
}

impl TryFrom<usize> for BinOpOverflowFlag {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::NoUnsignedWrap as usize {
            Ok(Self::NoUnsignedWrap)
        } else if value == Self::NoSignedWrap as usize {
            Ok(Self::NoSignedWrap)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum FastMathMap {
    UnsafeAlgebra = (1 << 0),
    NoNans = (1 << 1),
    NoInfs = (1 << 2),
    NoSignedZeros = (1 << 3),
    AllowReciprocal = (1 << 4),
    AllowContract = (1 << 5),
    ApproxFunc = (1 << 6),
    AllowReassoc = (1 << 7),
}

impl Display for FastMathMap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnsafeAlgebra => write!(f, "UnsafeAlgebra"),
            Self::NoNans => write!(f, "NoNans"),
            Self::NoInfs => write!(f, "NoInfs"),
            Self::NoSignedZeros => write!(f, "NoSignedZeros"),
            Self::AllowReciprocal => write!(f, "AllowReciprocal"),
            Self::AllowContract => write!(f, "AllowContract"),
            Self::ApproxFunc => write!(f, "ApproxFunc"),
            Self::AllowReassoc => write!(f, "AllowReassoc"),
        }
    }
}

impl TryFrom<usize> for FastMathMap {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::UnsafeAlgebra as usize {
            Ok(Self::UnsafeAlgebra)
        } else if value == Self::NoNans as usize {
            Ok(Self::NoNans)
        } else if value == Self::NoInfs as usize {
            Ok(Self::NoInfs)
        } else if value == Self::NoSignedZeros as usize {
            Ok(Self::NoSignedZeros)
        } else if value == Self::AllowReciprocal as usize {
            Ok(Self::AllowReciprocal)
        } else if value == Self::AllowContract as usize {
            Ok(Self::AllowContract)
        } else if value == Self::ApproxFunc as usize {
            Ok(Self::ApproxFunc)
        } else if value == Self::AllowReassoc as usize {
            Ok(Self::AllowReassoc)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BinOpExactFlag {
    Exact = 0,
}

impl Display for BinOpExactFlag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Exact")
    }
}

impl TryFrom<usize> for BinOpExactFlag {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Exact as usize {
            Ok(Self::Exact)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AtomicOrderingCode {
    NotAtomic = 0,
    Unordered = 1,
    Monotonic = 2,
    Acquire = 3,
    Release = 4,
    AcqRel = 5,
    SeqCst = 6,
}

impl Display for AtomicOrderingCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAtomic => write!(f, "not_atomic"),
            Self::Unordered => write!(f, "unordered"),
            Self::Monotonic => write!(f, "monotonic"),
            Self::Acquire => write!(f, "acquire"),
            Self::Release => write!(f, "release"),
            Self::AcqRel => write!(f, "acq_rel"),
            Self::SeqCst => write!(f, "seq_cst"),
        }
    }
}

impl TryFrom<usize> for AtomicOrderingCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::NotAtomic as usize {
            Ok(Self::NotAtomic)
        } else if value == Self::Unordered as usize {
            Ok(Self::Unordered)
        } else if value == Self::Monotonic as usize {
            Ok(Self::Monotonic)
        } else if value == Self::Acquire as usize {
            Ok(Self::Acquire)
        } else if value == Self::Release as usize {
            Ok(Self::Release)
        } else if value == Self::AcqRel as usize {
            Ok(Self::AcqRel)
        } else if value == Self::SeqCst as usize {
            Ok(Self::SeqCst)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

/// SyncScope
#[derive(Debug, PartialEq, Eq)]
pub enum SyncScope {
    SingleThread = 0,
    System = 1,
}

impl Display for SyncScope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::SingleThread => write!(f, "single_thread"),
            Self::System => write!(f, "system"),
        }
    }
}

impl TryFrom<usize> for SyncScope {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::SingleThread as usize {
            Ok(Self::SingleThread)
        } else if value == Self::System as usize {
            Ok(Self::System)
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

// Call Makers.
#[derive(Debug, PartialEq, Eq)]
pub enum CallMarkersFlag {
    Tail = 0,
    CConv = 1,
    MustTail = 14,
    ExplicitType = 15,
    Notail = 16,
    Fmf = 17,
}

impl Display for CallMarkersFlag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Tail => write!(f, "Tail"),
            Self::CConv => write!(f, "CConv"),
            Self::MustTail => write!(f, "MustTail"),
            Self::ExplicitType => write!(f, "ExplicitType"),
            Self::Notail => write!(f, "Notail"),
            Self::Fmf => write!(f, "Fmf"),
        }
    }
}

impl CallMarkersFlag {
    pub(crate) fn try_from(value: usize) -> Result<Vec<Self>, error::ParserError> {
        let mut ret = Vec::new();

        if (value & (1 << Self::Tail as usize)) != 0 {
            ret.push(Self::Tail);
        }

        if (value & (1 << Self::CConv as usize)) != 0 {
            ret.push(Self::CConv);
        }

        if (value & (1 << Self::MustTail as usize)) != 0 {
            ret.push(Self::MustTail);
        }

        if (value & (1 << Self::ExplicitType as usize)) != 0 {
            ret.push(Self::ExplicitType);
        }

        if (value & (1 << Self::Notail as usize)) != 0 {
            ret.push(Self::Notail);
        }

        if (value & (1 << Self::Fmf as usize)) != 0 {
            ret.push(Self::Fmf);
        }

        if ret.is_empty() {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }

        return Ok(ret);
    }
}

/// Compare Instruction Predicates.
///
/// See [`Preicate`](https://github.com/llvm/llvm-project/blob/2e999b7dd1934a44d38c3a753460f1e5a217e9a5/llvm/include/llvm/IR/InstrTypes.h#L719).
#[derive(Debug, PartialEq, Eq)]
pub enum CmpPredicateCodes {
    /// Always false (always folded).
    FCmpFalse = 0,
    /// True if ordered and equal.
    FCmpOeq = 1,
    /// True if ordered and greater than.
    FCmpOgt = 2,
    /// True if ordered and greater than or equal.
    FCmpOge = 3,
    /// True if ordered and less than.
    FCmpOlt = 4,
    /// True if ordered and less than or equal.
    FCmpOle = 5,
    /// True if ordered and operands are unequal.
    FCmpOne = 6,
    /// True if ordered (no nans).
    FCmpOrd = 7,
    /// True if unordered: isnan(x) | isnan(y).
    FCmpUno = 8,
    /// True if unordered or equal.
    FCmpUeq = 9,
    /// True if unordered or greater than.
    FCmpUgt = 10,
    /// True if unordered, greater than, or equal.
    FCmpUge = 11,
    /// True if unordered or less than.
    FCmpUlt = 12,
    /// True if unordered, less than, or equal.
    FCmpUle = 13,
    /// True if unordered or not equal.
    FCmpUne = 14,
    /// Always true (always folded).
    FCmpTrue = 15,
    /// Equal.
    ICmpEq = 32,
    /// Not equal.
    ICmpNe = 33,
    /// Unsigned greater than.
    ICmpUgt = 34,
    /// Unsigned greater or equal.
    ICmpUge = 35,
    /// Unsigned less than.
    ICmpUlt = 36,
    /// Unsigned less or equal.
    ICmpUle = 37,
    /// Signed greater than.
    ICmpSgt = 38,
    /// Signed greater or equal.
    ICmpSge = 39,
    /// Signed less than.
    ICmpSlt = 40,
    /// Signed less or equal.
    ICmpSle = 41,
}

impl Display for CmpPredicateCodes {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CmpPredicateCodes::FCmpFalse => write!(f, "false"),
            CmpPredicateCodes::FCmpOeq => write!(f, "oeq"),
            CmpPredicateCodes::FCmpOgt => write!(f, "ogt"),
            CmpPredicateCodes::FCmpOge => write!(f, "oge"),
            CmpPredicateCodes::FCmpOlt => write!(f, "olt"),
            CmpPredicateCodes::FCmpOle => write!(f, "ole"),
            CmpPredicateCodes::FCmpOne => write!(f, "one"),
            CmpPredicateCodes::FCmpOrd => write!(f, "ord"),
            CmpPredicateCodes::FCmpUno => write!(f, "uno"),
            CmpPredicateCodes::FCmpUeq => write!(f, "ueq"),
            CmpPredicateCodes::FCmpUgt => write!(f, "ugt"),
            CmpPredicateCodes::FCmpUge => write!(f, "uge"),
            CmpPredicateCodes::FCmpUlt => write!(f, "ult"),
            CmpPredicateCodes::FCmpUle => write!(f, "ule"),
            CmpPredicateCodes::FCmpUne => write!(f, "une"),
            CmpPredicateCodes::FCmpTrue => write!(f, "true"),
            CmpPredicateCodes::ICmpEq => write!(f, "eq"),
            CmpPredicateCodes::ICmpNe => write!(f, "ne"),
            CmpPredicateCodes::ICmpUgt => write!(f, "ugt"),
            CmpPredicateCodes::ICmpUge => write!(f, "uge"),
            CmpPredicateCodes::ICmpUlt => write!(f, "ult"),
            CmpPredicateCodes::ICmpUle => write!(f, "ule"),
            CmpPredicateCodes::ICmpSgt => write!(f, "sgt"),
            CmpPredicateCodes::ICmpSge => write!(f, "sge"),
            CmpPredicateCodes::ICmpSlt => write!(f, "slt"),
            CmpPredicateCodes::ICmpSle => write!(f, "sle"),
        }
    }
}

impl TryFrom<usize> for CmpPredicateCodes {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::FCmpFalse as usize {
            return Ok(Self::FCmpFalse);
        } else if value == Self::FCmpOeq as usize {
            return Ok(Self::FCmpOeq);
        } else if value == Self::FCmpOgt as usize {
            return Ok(Self::FCmpOgt);
        } else if value == Self::FCmpOge as usize {
            return Ok(Self::FCmpOge);
        } else if value == Self::FCmpOlt as usize {
            return Ok(Self::FCmpOlt);
        } else if value == Self::FCmpOle as usize {
            return Ok(Self::FCmpOle);
        } else if value == Self::FCmpOne as usize {
            return Ok(Self::FCmpOne);
        } else if value == Self::FCmpOrd as usize {
            return Ok(Self::FCmpOrd);
        } else if value == Self::FCmpUno as usize {
            return Ok(Self::FCmpUno);
        } else if value == Self::FCmpUeq as usize {
            return Ok(Self::FCmpUeq);
        } else if value == Self::FCmpUgt as usize {
            return Ok(Self::FCmpUgt);
        } else if value == Self::FCmpUge as usize {
            return Ok(Self::FCmpUge);
        } else if value == Self::FCmpUlt as usize {
            return Ok(Self::FCmpUlt);
        } else if value == Self::FCmpUle as usize {
            return Ok(Self::FCmpUle);
        } else if value == Self::FCmpUne as usize {
            return Ok(Self::FCmpUne);
        } else if value == Self::FCmpTrue as usize {
            return Ok(Self::FCmpTrue);
        } else if value == Self::ICmpEq as usize {
            return Ok(Self::ICmpEq);
        } else if value == Self::ICmpNe as usize {
            return Ok(Self::ICmpNe);
        } else if value == Self::ICmpUgt as usize {
            return Ok(Self::ICmpUgt);
        } else if value == Self::ICmpUge as usize {
            return Ok(Self::ICmpUge);
        } else if value == Self::ICmpUlt as usize {
            return Ok(Self::ICmpUlt);
        } else if value == Self::ICmpUle as usize {
            return Ok(Self::ICmpUle);
        } else if value == Self::ICmpSgt as usize {
            return Ok(Self::ICmpSgt);
        } else if value == Self::ICmpSge as usize {
            return Ok(Self::ICmpSge);
        } else if value == Self::ICmpSlt as usize {
            return Ok(Self::ICmpSlt);
        } else if value == Self::ICmpSle as usize {
            return Ok(Self::ICmpSle);
        } else {
            let error = error::ParserError::InvalidOpcode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
