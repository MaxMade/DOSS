use std::convert::TryFrom;
use std::fmt::Display;

use crate::error;

#[derive(Debug, PartialEq)]
pub enum AttributeKindCode {
    Alignment = 1,
    AlwaysInline = 2,
    ByVal = 3,
    InlineHint = 4,
    InReg = 5,
    MinSize = 6,
    Naked = 7,
    Nest = 8,
    NoAlias = 9,
    NoBuiltin = 10,
    NoCapture = 11,
    NoDuplicate = 12,
    NoImplicitFloat = 13,
    NoInline = 14,
    NonLazyBind = 15,
    NoRedZone = 16,
    NoReturn = 17,
    NoUnwind = 18,
    OptimizeForSize = 19,
    ReadNone = 20,
    ReadOnly = 21,
    Returned = 22,
    ReturnsTwice = 23,
    SExt = 24,
    StackAlignment = 25,
    StackProtect = 26,
    StackProtectReq = 27,
    StackProtectStrong = 28,
    StructRet = 29,
    SanitizeAddress = 30,
    SanitizeThread = 31,
    SanitizeMemory = 32,
    UwTable = 33,
    ZExt = 34,
    Builtin = 35,
    Cold = 36,
    OptimizeNone = 37,
    InAlloca = 38,
    NonNull = 39,
    JumpTable = 40,
    Dereferenceable = 41,
    DereferenceableOrNull = 42,
    Convergent = 43,
    SafeStack = 44,
    ArgMemOnly = 45,
    SwiftSelf = 46,
    SwiftError = 47,
    NoRecurse = 48,
    InaccessibleMemOnly = 49,
    InaccessibleMemOrArgMemOnly = 50,
    AllocSize = 51,
    WriteOnly = 52,
    Speculatable = 53,
    StrictFp = 54,
    SanitizeHWAddress = 55,
    NoCfCheck = 56,
    OptimizeForFuzzing = 57,
    ShadowCallStack = 58,
    SpeculativeLoadHardening = 59,
    ImmArg = 60,
    WillReturn = 61,
    NoFree = 62,
    NoSync = 63,
    SanitizeMemtag = 64,
    Preallocated = 65,
    NoMerge = 66,
    NullPointerIsValid = 67,
    NoUndef = 68,
    ByRef = 69,
    MustProgress = 70,
    NoCallback = 71,
    Hot = 72,
    NoProfile = 73,
    VScaleRange = 74,
    SwiftAsync = 75,
    NoSanitizeCoverage = 76,
    ElementType = 77,
    DisableSanitizerInstrumentation = 78,
    NoSanitizeBounds = 79,
    AllocAlign = 80,
    AllocatedPointer = 81,
    AllocKind = 82,
    PresplitCoroutine = 83,
    FnRetThunkExtern = 84,
    SkipProfile = 85,
}

impl Display for AttributeKindCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Alignment => write!(f, "alignment"),
            Self::AlwaysInline => write!(f, "always_inline"),
            Self::ByVal => write!(f, "by_val"),
            Self::InlineHint => write!(f, "inline_hint"),
            Self::InReg => write!(f, "in_reg"),
            Self::MinSize => write!(f, "min_size"),
            Self::Naked => write!(f, "naked"),
            Self::Nest => write!(f, "nest"),
            Self::NoAlias => write!(f, "no_alias"),
            Self::NoBuiltin => write!(f, "no_builtin"),
            Self::NoCapture => write!(f, "no_capture"),
            Self::NoDuplicate => write!(f, "no_duplicate"),
            Self::NoImplicitFloat => write!(f, "no_implicit_float"),
            Self::NoInline => write!(f, "no_inline"),
            Self::NonLazyBind => write!(f, "non_lazy_bind"),
            Self::NoRedZone => write!(f, "no_red_zone"),
            Self::NoReturn => write!(f, "no_return"),
            Self::NoUnwind => write!(f, "no_unwind"),
            Self::OptimizeForSize => write!(f, "optimize_for_size"),
            Self::ReadNone => write!(f, "read_none"),
            Self::ReadOnly => write!(f, "read_only"),
            Self::Returned => write!(f, "returned"),
            Self::ReturnsTwice => write!(f, "returns_twice"),
            Self::SExt => write!(f, "s_ext"),
            Self::StackAlignment => write!(f, "stack_alignment"),
            Self::StackProtect => write!(f, "stack_protect"),
            Self::StackProtectReq => write!(f, "stack_protect_req"),
            Self::StackProtectStrong => write!(f, "stack_protect_strong"),
            Self::StructRet => write!(f, "struct_ret"),
            Self::SanitizeAddress => write!(f, "sanitize_address"),
            Self::SanitizeThread => write!(f, "sanitize_thread"),
            Self::SanitizeMemory => write!(f, "sanitize_memory"),
            Self::UwTable => write!(f, "uw_table"),
            Self::ZExt => write!(f, "z_ext"),
            Self::Builtin => write!(f, "builtin"),
            Self::Cold => write!(f, "cold"),
            Self::OptimizeNone => write!(f, "optimize_none"),
            Self::InAlloca => write!(f, "in_alloca"),
            Self::NonNull => write!(f, "non_null"),
            Self::JumpTable => write!(f, "jump_table"),
            Self::Dereferenceable => write!(f, "dereferenceable"),
            Self::DereferenceableOrNull => write!(f, "dereferenceable_or_null"),
            Self::Convergent => write!(f, "convergent"),
            Self::SafeStack => write!(f, "safestack"),
            Self::ArgMemOnly => write!(f, "argmemonly"),
            Self::SwiftSelf => write!(f, "swift_self"),
            Self::SwiftError => write!(f, "swift_error"),
            Self::NoRecurse => write!(f, "no_recurse"),
            Self::InaccessibleMemOnly => write!(f, "inaccessiblemem_only"),
            Self::InaccessibleMemOrArgMemOnly => write!(f, "inaccessiblemem_or_argmemonly"),
            Self::AllocSize => write!(f, "alloc_size"),
            Self::WriteOnly => write!(f, "writeonly"),
            Self::Speculatable => write!(f, "speculatable"),
            Self::StrictFp => write!(f, "strict_fp"),
            Self::SanitizeHWAddress => write!(f, "sanitize_hwaddress"),
            Self::NoCfCheck => write!(f, "nocf_check"),
            Self::OptimizeForFuzzing => write!(f, "opt_for_fuzzing"),
            Self::ShadowCallStack => write!(f, "shadowcallstack"),
            Self::SpeculativeLoadHardening => write!(f, "speculative_load_hardening"),
            Self::ImmArg => write!(f, "immarg"),
            Self::WillReturn => write!(f, "willreturn"),
            Self::NoFree => write!(f, "nofree"),
            Self::NoSync => write!(f, "nosync"),
            Self::SanitizeMemtag => write!(f, "sanitize_memtag"),
            Self::Preallocated => write!(f, "preallocated"),
            Self::NoMerge => write!(f, "no_merge"),
            Self::NullPointerIsValid => write!(f, "null_pointer_is_valid"),
            Self::NoUndef => write!(f, "noundef"),
            Self::ByRef => write!(f, "byref"),
            Self::MustProgress => write!(f, "mustprogress"),
            Self::NoCallback => write!(f, "no_callback"),
            Self::Hot => write!(f, "hot"),
            Self::NoProfile => write!(f, "no_profile"),
            Self::VScaleRange => write!(f, "vscale_range"),
            Self::SwiftAsync => write!(f, "swift_async"),
            Self::NoSanitizeCoverage => write!(f, "no_sanitize_coverage"),
            Self::ElementType => write!(f, "elementtype"),
            Self::DisableSanitizerInstrumentation => write!(f, "disable_sanitizer_instrumentation"),
            Self::NoSanitizeBounds => write!(f, "no_sanitize_bounds"),
            Self::AllocAlign => write!(f, "alloc_align"),
            Self::AllocatedPointer => write!(f, "allocated_pointer"),
            Self::AllocKind => write!(f, "alloc_kind"),
            Self::PresplitCoroutine => write!(f, "presplit_coroutine"),
            Self::FnRetThunkExtern => write!(f, "fnretthunk_extern"),
            Self::SkipProfile => write!(f, "skip_profile"),
        }
    }
}

impl TryFrom<usize> for AttributeKindCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Alignment as usize {
            Ok(Self::Alignment)
        } else if value == Self::AlwaysInline as usize {
            Ok(Self::AlwaysInline)
        } else if value == Self::ByVal as usize {
            Ok(Self::ByVal)
        } else if value == Self::InlineHint as usize {
            Ok(Self::InlineHint)
        } else if value == Self::InReg as usize {
            Ok(Self::InReg)
        } else if value == Self::MinSize as usize {
            Ok(Self::MinSize)
        } else if value == Self::Naked as usize {
            Ok(Self::Naked)
        } else if value == Self::Nest as usize {
            Ok(Self::Nest)
        } else if value == Self::NoAlias as usize {
            Ok(Self::NoAlias)
        } else if value == Self::NoBuiltin as usize {
            Ok(Self::NoBuiltin)
        } else if value == Self::NoCapture as usize {
            Ok(Self::NoCapture)
        } else if value == Self::NoDuplicate as usize {
            Ok(Self::NoDuplicate)
        } else if value == Self::NoImplicitFloat as usize {
            Ok(Self::NoImplicitFloat)
        } else if value == Self::NoInline as usize {
            Ok(Self::NoInline)
        } else if value == Self::NonLazyBind as usize {
            Ok(Self::NonLazyBind)
        } else if value == Self::NoRedZone as usize {
            Ok(Self::NoRedZone)
        } else if value == Self::NoReturn as usize {
            Ok(Self::NoReturn)
        } else if value == Self::NoUnwind as usize {
            Ok(Self::NoUnwind)
        } else if value == Self::OptimizeForSize as usize {
            Ok(Self::OptimizeForSize)
        } else if value == Self::ReadNone as usize {
            Ok(Self::ReadNone)
        } else if value == Self::ReadOnly as usize {
            Ok(Self::ReadOnly)
        } else if value == Self::Returned as usize {
            Ok(Self::Returned)
        } else if value == Self::ReturnsTwice as usize {
            Ok(Self::ReturnsTwice)
        } else if value == Self::SExt as usize {
            Ok(Self::SExt)
        } else if value == Self::StackAlignment as usize {
            Ok(Self::StackAlignment)
        } else if value == Self::StackProtect as usize {
            Ok(Self::StackProtect)
        } else if value == Self::StackProtectReq as usize {
            Ok(Self::StackProtectReq)
        } else if value == Self::StackProtectStrong as usize {
            Ok(Self::StackProtectStrong)
        } else if value == Self::StructRet as usize {
            Ok(Self::StructRet)
        } else if value == Self::SanitizeAddress as usize {
            Ok(Self::SanitizeAddress)
        } else if value == Self::SanitizeThread as usize {
            Ok(Self::SanitizeThread)
        } else if value == Self::SanitizeMemory as usize {
            Ok(Self::SanitizeMemory)
        } else if value == Self::UwTable as usize {
            Ok(Self::UwTable)
        } else if value == Self::ZExt as usize {
            Ok(Self::ZExt)
        } else if value == Self::Builtin as usize {
            Ok(Self::Builtin)
        } else if value == Self::Cold as usize {
            Ok(Self::Cold)
        } else if value == Self::OptimizeNone as usize {
            Ok(Self::OptimizeNone)
        } else if value == Self::InAlloca as usize {
            Ok(Self::InAlloca)
        } else if value == Self::NonNull as usize {
            Ok(Self::NonNull)
        } else if value == Self::JumpTable as usize {
            Ok(Self::JumpTable)
        } else if value == Self::Dereferenceable as usize {
            Ok(Self::Dereferenceable)
        } else if value == Self::DereferenceableOrNull as usize {
            Ok(Self::DereferenceableOrNull)
        } else if value == Self::Convergent as usize {
            Ok(Self::Convergent)
        } else if value == Self::SafeStack as usize {
            Ok(Self::SafeStack)
        } else if value == Self::ArgMemOnly as usize {
            Ok(Self::ArgMemOnly)
        } else if value == Self::SwiftSelf as usize {
            Ok(Self::SwiftSelf)
        } else if value == Self::SwiftError as usize {
            Ok(Self::SwiftError)
        } else if value == Self::NoRecurse as usize {
            Ok(Self::NoRecurse)
        } else if value == Self::InaccessibleMemOnly as usize {
            Ok(Self::InaccessibleMemOnly)
        } else if value == Self::InaccessibleMemOrArgMemOnly as usize {
            Ok(Self::InaccessibleMemOrArgMemOnly)
        } else if value == Self::AllocSize as usize {
            Ok(Self::AllocSize)
        } else if value == Self::WriteOnly as usize {
            Ok(Self::WriteOnly)
        } else if value == Self::Speculatable as usize {
            Ok(Self::Speculatable)
        } else if value == Self::StrictFp as usize {
            Ok(Self::StrictFp)
        } else if value == Self::SanitizeHWAddress as usize {
            Ok(Self::SanitizeHWAddress)
        } else if value == Self::NoCfCheck as usize {
            Ok(Self::NoCfCheck)
        } else if value == Self::OptimizeForFuzzing as usize {
            Ok(Self::OptimizeForFuzzing)
        } else if value == Self::ShadowCallStack as usize {
            Ok(Self::ShadowCallStack)
        } else if value == Self::SpeculativeLoadHardening as usize {
            Ok(Self::SpeculativeLoadHardening)
        } else if value == Self::ImmArg as usize {
            Ok(Self::ImmArg)
        } else if value == Self::WillReturn as usize {
            Ok(Self::WillReturn)
        } else if value == Self::NoFree as usize {
            Ok(Self::NoFree)
        } else if value == Self::NoSync as usize {
            Ok(Self::NoSync)
        } else if value == Self::SanitizeMemtag as usize {
            Ok(Self::SanitizeMemtag)
        } else if value == Self::Preallocated as usize {
            Ok(Self::Preallocated)
        } else if value == Self::NoMerge as usize {
            Ok(Self::NoMerge)
        } else if value == Self::NullPointerIsValid as usize {
            Ok(Self::NullPointerIsValid)
        } else if value == Self::NoUndef as usize {
            Ok(Self::NoUndef)
        } else if value == Self::ByRef as usize {
            Ok(Self::ByRef)
        } else if value == Self::MustProgress as usize {
            Ok(Self::MustProgress)
        } else if value == Self::NoCallback as usize {
            Ok(Self::NoCallback)
        } else if value == Self::Hot as usize {
            Ok(Self::Hot)
        } else if value == Self::NoProfile as usize {
            Ok(Self::NoProfile)
        } else if value == Self::VScaleRange as usize {
            Ok(Self::VScaleRange)
        } else if value == Self::SwiftAsync as usize {
            Ok(Self::SwiftAsync)
        } else if value == Self::NoSanitizeCoverage as usize {
            Ok(Self::NoSanitizeCoverage)
        } else if value == Self::ElementType as usize {
            Ok(Self::ElementType)
        } else if value == Self::DisableSanitizerInstrumentation as usize {
            Ok(Self::DisableSanitizerInstrumentation)
        } else if value == Self::NoSanitizeBounds as usize {
            Ok(Self::NoSanitizeBounds)
        } else if value == Self::AllocAlign as usize {
            Ok(Self::AllocAlign)
        } else if value == Self::AllocatedPointer as usize {
            Ok(Self::AllocatedPointer)
        } else if value == Self::AllocKind as usize {
            Ok(Self::AllocKind)
        } else if value == Self::PresplitCoroutine as usize {
            Ok(Self::PresplitCoroutine)
        } else if value == Self::FnRetThunkExtern as usize {
            Ok(Self::FnRetThunkExtern)
        } else if value == Self::SkipProfile as usize {
            Ok(Self::SkipProfile)
        } else {
            let error = error::JitError::InvalidAttributeKindCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
