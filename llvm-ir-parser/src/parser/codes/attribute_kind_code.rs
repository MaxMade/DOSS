//! Attributes Kinds

use core::convert::TryFrom;
use core::fmt::Display;

use crate::error;

/// Attributes Kinds
///
/// Encoding: `kind, key [, ...], [value [, ...]]`.
///
/// Each attribute is either a well-known LLVM attribute (possibly with an integer value associated with it), or an arbitrary string (possibly with an arbitrary string value associated with it).
/// The kind value is an integer code distinguishing between these possibilities:
/// * code 0: Well-known attribute
/// * code 1: Well-known attribute with an integer value
/// * code 3: String attribute
/// * code 4: String attribute with a string value
///
/// For well-known attributes (code 0 or 1), the key value is an integer code identifying the attribute. For attributes with an integer argument (code 1), the value value indicates the argument.
/// For string attributes (code 3 or 4), the key value is actually a variable number of values representing the bytes of a null-terminated string. For attributes with a string argument (code 4), the value value is similarly a variable number of values representing the bytes of a null-terminated string.
///
/// See [Parameter Attributes](https://llvm.org/docs/LangRef.html#parameter-attributes) and
/// [Function Attributes](https://llvm.org/docs/LangRef.html#function-attributes).
#[derive(Debug, PartialEq)]
pub enum AttributeKindCode {
    /// Align the parameter/function.
    Alignment = 1,
    /// Always inline the function.
    AlwaysInline = 2,
    /// Pass the argument by value.
    ByVal = 3,
    /// May inline the function.
    InlineHint = 4,
    /// Pass the argument in register.
    InReg = 5,
    /// Optimize the function for minimum size.
    MinSize = 6,
    /// Disable the generation of function pro-/epilogue.
    Naked = 7,
    /// Indicate to excise the pointer parameter using the trampoline intrinsics.
    Nest = 8,
    /// Ensure that the memory locations pointed by (or based on) the function argument/return
    /// value will no be externally modified (during the execution of the function).
    NoAlias = 9,
    /// Recognize the function as non builtin.
    NoBuiltin = 10,
    /// Indicate the callee does not capture the pointer.
    NoCapture = 11,
    /// Indicate that calls to the function cannot be duplicated.
    NoDuplicate = 12,
    /// Disallow implicit floating-point code.
    NoImplicitFloat = 13,
    /// Never inline the function.
    NoInline = 14,
    /// Suppress lazy symbol binding for the function.
    NonLazyBind = 15,
    /// Disable the generation of a red zone.
    NoRedZone = 16,
    /// Indicate the function will never return.
    NoReturn = 17,
    /// Indicate the function will never raise an exception.
    NoUnwind = 18,
    /// Optimize the function for minimum size.
    OptimizeForSize = 19,
    /// Indicate the function computes result without reading/modifying state through any non-argument
    /// values (and without any pointer dereferencing).
    ReadNone = 20,
    /// Indicate the function computes result without modifying state. Only argument pointers
    /// are dereferenced.
    ReadOnly = 21,
    /// Indicate the function will always return its argument.
    Returned = 22,
    /// Indicate the function returns twice (for example using `setjmp`).
    ReturnsTwice = 23,
    /// Indicate that the parameter should be signed extended.
    SExt = 24,
    /// Specify the required alignment for storing parameter to a stack slot.
    StackAlignment = 25,
    /// Indicate the function should emit a stack smashing protector.
    StackProtect = 26,
    /// Indicate the function should *always* emit a stack smashing protector.
    StackProtectReq = 27,
    /// Indicate the function should emit a stack smashing protector.
    StackProtectStrong = 28,
    /// Indicate the function return a hidden pointer to the structure.
    StructRet = 29,
    /// Indicate enabled address sanitizer checks
    SanitizeAddress = 30,
    /// Indicate enabled thread sanitizer checks
    SanitizeThread = 31,
    /// Indicate enabled memory sanitizer checks
    SanitizeMemory = 32,
    /// Require an unwind table.
    UwTable = 33,
    /// Indicate that the parameter should be zero extended.
    ZExt = 34,
    /// Recognize the function as non builtin.
    Builtin = 35,
    /// Indicate that the function is rarely called.
    Cold = 36,
    /// Skip most optimization passes for this function.
    OptimizeNone = 37,
    /// Allow the coller to take the address of outgoing stack arguments.
    InAlloca = 38,
    /// Indicate that the parameter/return value is not null.
    NonNull = 39,
    /// Indicate that the function should be added to the jump-instruction table at code-generation
    /// time.
    JumpTable = 40,
    /// Indicate the parameter/return value is dereferencable.
    Dereferenceable = 41,
    /// Indicate the parameter/return value is dereferencable or null.
    DereferenceableOrNull = 42,
    /// Indicate a convergent function.
    Convergent = 43,
    /// Indicate that safe stack protection (separate stack regions for protected return addresses/register
    /// spills/local variable and unsafe space) is enabled.
    SafeStack = 44,
    /// Indicate that the only memory accesses inside the function are loads/stores to
    /// (pointer-typed) arguments.
    ArgMemOnly = 45,
    /// Indicate the argument is the `self`/`context` parameter.
    SwiftSelf = 46,
    #[allow(missing_docs)] // TODO: Add documentation for AttributeKindCode::SwiftError
    SwiftError = 47,
    /// Indicate the function will not directly/indirectly called recursively.
    NoRecurse = 48,
    /// Indicate that the function may only access memory that is not accessible by the module being compiled before return from the function.
    InaccessibleMemOnly = 49,
    /// Indicate that the function may only access memory that is either not accessible by the module being compiled, or is pointed to by its pointer arguments
    InaccessibleMemOrArgMemOnly = 50,
    /// Indicate that the function will always return at least a given number of bytes (or null).
    AllocSize = 51,
    /// Indicates that the function may write to but does not read from memory visible outside the `writeonly` function.
    WriteOnly = 52,
    /// Indicate that the function does not have any effects besides calculating its result and does not have undefined behavior.
    Speculatable = 53,
    /// Requires strict floating-point semantics for called function.
    StrictFp = 54,
    /// Indicate enabled hardware address sanitizer checks
    SanitizeHWAddress = 55,
    /// Disabled control flow checks.
    NoCfCheck = 56,
    /// Indicate that the function is optimized for maximum fuzzing signal
    OptimizeForFuzzing = 57,
    /// Enabled shadow call stack.
    ShadowCallStack = 58,
    /// Enabled speculative load hardening.
    SpeculativeLoadHardening = 59,
    /// Indicate parameter requires to be immediate value.
    ImmArg = 60,
    /// Indicate that a call of this function will either exhibit undefined behavior or comes back and continues execution at a point in the existing call stack that includes the current invocation.
    WillReturn = 61,
    /// Indicate that the callee will not the pointer argument.
    NoFree = 62,
    /// Indicate that the function will not communicate (synchronize) with other threads.
    NoSync = 63,
    /// Indicate enabled memory tag sanitizer checks (for ARMv8 MTE).
    SanitizeMemtag = 64,
    /// Indicate that the pointer parameter should really be passed by value to the function, and that the pointer parameter’s pointee has already been initialized before the call instruction.
    Preallocated = 65,
    /// Prevent function call merging.
    NoMerge = 66,
    /// Indicate null pointer is a valid argument.
    NullPointerIsValid = 67,
    /// Indcate undefined behavior if `pision` or invalid value is passed/returned.
    NoUndef = 68,
    /// Pass argument by reference.
    ByRef = 69,
    /// Indicate the function is required to return, unwind or interact with the environment in an
    /// observable way.
    MustProgress = 70,
    #[allow(missing_docs)] // TODO: Add documentation for AttributeKindCode::NoCallback
    NoCallback = 71,
    /// Indicate that the function is an hot spot of the program execution.
    Hot = 72,
    /// Prevent instrumentation based profiling
    NoProfile = 73,
    /// Indicate minimum/maximum vscale value for the given function.
    VScaleRange = 74,
    /// Indicate that the parameter is the asynchronous context parameter and triggers the creation of a target-specific extended frame record to store this pointer
    SwiftAsync = 75,
    /// Disable sanitizer coverage instrumentation for the given function.
    NoSanitizeCoverage = 76,
    /// Specify pointer element type (compatible with opaque pointers).
    ElementType = 77,
    /// Disable sanitizer instrumentation.
    DisableSanitizerInstrumentation = 78,
    /// Disable bound sanitizer instrumentation.
    NoSanitizeBounds = 79,
    /// Indicate the alignment of the return value is equal to the alignment of the given
    /// parameter.
    AllocAlign = 80,
    /// Indicate the parameter will be manipulated by the allocator (e.g. `realloc`).
    AllocatedPointer = 81,
    /// Describe behaviour of an allocation function.
    AllocKind = 82,
    // TODO: Add documentation for AttributeKindCode::PresplitCoroutine
    #[allow(missing_docs)]
    PresplitCoroutine = 83,
    /// Indicate thate returns from the function should be replaced with jumps to
    /// externally-defined architecture-specific symbols (e.g. `__x86_return_thunk` for x86).
    FnRetThunkExtern = 84,
    /// Prevent instrumentation based profiling.
    SkipProfile = 85,
    /// Memory.
    Memory = 86,
}

impl Display for AttributeKindCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
            Self::Memory => write!(f, "Memory"),
        }
    }
}

impl TryFrom<usize> for AttributeKindCode {
    type Error = error::ParserError;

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
        } else if value == Self::Memory as usize {
            Ok(Self::Memory)
        } else {
            let error = error::ParserError::InvalidAttributeKindCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

impl AttributeKindCode {
    /// Check if attribute kind is applicable to functions.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::parser::codes::attribute_kind_code;
    ///
    /// let attribute = attribute_kind_code::AttributeKindCode::AlwaysInline;
    /// assert_eq!(attribute.is_function_attribute(), true);
    /// ```
    pub fn is_function_attribute(&self) -> bool {
        match self {
            AttributeKindCode::Alignment => true,
            AttributeKindCode::AlwaysInline => true,
            AttributeKindCode::ByVal => false,
            AttributeKindCode::InlineHint => true,
            AttributeKindCode::InReg => false,
            AttributeKindCode::MinSize => true,
            AttributeKindCode::Naked => true,
            AttributeKindCode::Nest => false,
            AttributeKindCode::NoAlias => false,
            AttributeKindCode::NoBuiltin => true,
            AttributeKindCode::NoCapture => false,
            AttributeKindCode::NoDuplicate => true,
            AttributeKindCode::NoImplicitFloat => true,
            AttributeKindCode::NoInline => true,
            AttributeKindCode::NonLazyBind => true,
            AttributeKindCode::NoRedZone => true,
            AttributeKindCode::NoReturn => true,
            AttributeKindCode::NoUnwind => true,
            AttributeKindCode::OptimizeForSize => true,
            AttributeKindCode::ReadNone => true,
            AttributeKindCode::ReadOnly => true,
            AttributeKindCode::Returned => false,
            AttributeKindCode::ReturnsTwice => true,
            AttributeKindCode::SExt => false,
            AttributeKindCode::StackAlignment => false,
            AttributeKindCode::StackProtect => true,
            AttributeKindCode::StackProtectReq => true,
            AttributeKindCode::StackProtectStrong => true,
            AttributeKindCode::StructRet => {
                todo!("TODO: Implement branch for AttributeKindCode::StructRet")
            }
            AttributeKindCode::SanitizeAddress => true,
            AttributeKindCode::SanitizeThread => true,
            AttributeKindCode::SanitizeMemory => true,
            AttributeKindCode::UwTable => true,
            AttributeKindCode::ZExt => false,
            AttributeKindCode::Builtin => true,
            AttributeKindCode::Cold => true,
            AttributeKindCode::OptimizeNone => true,
            AttributeKindCode::InAlloca => false,
            AttributeKindCode::NonNull => false,
            AttributeKindCode::JumpTable => true,
            AttributeKindCode::Dereferenceable => false,
            AttributeKindCode::DereferenceableOrNull => false,
            AttributeKindCode::Convergent => true,
            AttributeKindCode::SafeStack => true,
            AttributeKindCode::ArgMemOnly => true,
            AttributeKindCode::SwiftSelf => false,
            AttributeKindCode::SwiftError => false,
            AttributeKindCode::NoRecurse => true,
            AttributeKindCode::InaccessibleMemOnly => true,
            AttributeKindCode::InaccessibleMemOrArgMemOnly => true,
            AttributeKindCode::AllocSize => true,
            AttributeKindCode::WriteOnly => true,
            AttributeKindCode::Speculatable => true,
            AttributeKindCode::StrictFp => true,
            AttributeKindCode::SanitizeHWAddress => true,
            AttributeKindCode::NoCfCheck => true,
            AttributeKindCode::OptimizeForFuzzing => true,
            AttributeKindCode::ShadowCallStack => true,
            AttributeKindCode::SpeculativeLoadHardening => true,
            AttributeKindCode::ImmArg => false,
            AttributeKindCode::WillReturn => true,
            AttributeKindCode::NoFree => true,
            AttributeKindCode::NoSync => true,
            AttributeKindCode::SanitizeMemtag => true,
            AttributeKindCode::Preallocated => false,
            AttributeKindCode::NoMerge => true,
            AttributeKindCode::NullPointerIsValid => true,
            AttributeKindCode::NoUndef => true,
            AttributeKindCode::ByRef => false,
            AttributeKindCode::MustProgress => true,
            AttributeKindCode::NoCallback => {
                todo!("TODO: Implement branch for AttributeKindCode::NoCallback")
            }
            AttributeKindCode::Hot => true,
            AttributeKindCode::NoProfile => true,
            AttributeKindCode::VScaleRange => true,
            AttributeKindCode::SwiftAsync => false,
            AttributeKindCode::NoSanitizeCoverage => true,
            AttributeKindCode::ElementType => false,
            AttributeKindCode::DisableSanitizerInstrumentation => true,
            AttributeKindCode::NoSanitizeBounds => true,
            AttributeKindCode::AllocAlign => false,
            AttributeKindCode::AllocatedPointer => false,
            AttributeKindCode::AllocKind => true,
            AttributeKindCode::PresplitCoroutine => {
                todo!("TODO: Implement branch for AttributeKindCode::PresplitCoroutine")
            }
            AttributeKindCode::FnRetThunkExtern => true,
            AttributeKindCode::SkipProfile => true,
            AttributeKindCode::Memory => false,
        }
    }

    /// Check if attribute kind is applicable to parameters or return values.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::parser::codes::attribute_kind_code;
    ///
    /// let attribute = attribute_kind_code::AttributeKindCode::Alignment;
    /// assert_eq!(attribute.is_parameter_return_attribute(), true);
    /// ```
    pub fn is_parameter_return_attribute(&self) -> bool {
        match self {
            AttributeKindCode::Alignment => true,
            AttributeKindCode::AlwaysInline => false,
            AttributeKindCode::ByVal => true,
            AttributeKindCode::InlineHint => false,
            AttributeKindCode::InReg => true,
            AttributeKindCode::MinSize => false,
            AttributeKindCode::Naked => false,
            AttributeKindCode::Nest => true,
            AttributeKindCode::NoAlias => true,
            AttributeKindCode::NoBuiltin => false,
            AttributeKindCode::NoCapture => true,
            AttributeKindCode::NoDuplicate => false,
            AttributeKindCode::NoImplicitFloat => false,
            AttributeKindCode::NoInline => false,
            AttributeKindCode::NonLazyBind => false,
            AttributeKindCode::NoRedZone => false,
            AttributeKindCode::NoReturn => false,
            AttributeKindCode::NoUnwind => false,
            AttributeKindCode::OptimizeForSize => false,
            AttributeKindCode::ReadNone => false,
            AttributeKindCode::ReadOnly => false,
            AttributeKindCode::Returned => true,
            AttributeKindCode::ReturnsTwice => false,
            AttributeKindCode::SExt => true,
            AttributeKindCode::StackAlignment => true,
            AttributeKindCode::StackProtect => false,
            AttributeKindCode::StackProtectReq => false,
            AttributeKindCode::StackProtectStrong => false,
            AttributeKindCode::StructRet => {
                todo!("TODO: Implement branch for AttributeKindCode::StructRet")
            }
            AttributeKindCode::SanitizeAddress => false,
            AttributeKindCode::SanitizeThread => false,
            AttributeKindCode::SanitizeMemory => false,
            AttributeKindCode::UwTable => false,
            AttributeKindCode::ZExt => true,
            AttributeKindCode::Builtin => false,
            AttributeKindCode::Cold => false,
            AttributeKindCode::OptimizeNone => false,
            AttributeKindCode::InAlloca => true,
            AttributeKindCode::NonNull => true,
            AttributeKindCode::JumpTable => false,
            AttributeKindCode::Dereferenceable => true,
            AttributeKindCode::DereferenceableOrNull => true,
            AttributeKindCode::Convergent => false,
            AttributeKindCode::SafeStack => false,
            AttributeKindCode::ArgMemOnly => false,
            AttributeKindCode::SwiftSelf => true,
            AttributeKindCode::SwiftError => true,
            AttributeKindCode::NoRecurse => false,
            AttributeKindCode::InaccessibleMemOnly => false,
            AttributeKindCode::InaccessibleMemOrArgMemOnly => false,
            AttributeKindCode::AllocSize => false,
            AttributeKindCode::WriteOnly => false,
            AttributeKindCode::Speculatable => false,
            AttributeKindCode::StrictFp => false,
            AttributeKindCode::SanitizeHWAddress => false,
            AttributeKindCode::NoCfCheck => false,
            AttributeKindCode::OptimizeForFuzzing => false,
            AttributeKindCode::ShadowCallStack => false,
            AttributeKindCode::SpeculativeLoadHardening => false,
            AttributeKindCode::ImmArg => true,
            AttributeKindCode::WillReturn => false,
            AttributeKindCode::NoFree => true,
            AttributeKindCode::NoSync => false,
            AttributeKindCode::SanitizeMemtag => false,
            AttributeKindCode::Preallocated => true,
            AttributeKindCode::NoMerge => false,
            AttributeKindCode::NullPointerIsValid => false,
            AttributeKindCode::NoUndef => true,
            AttributeKindCode::ByRef => true,
            AttributeKindCode::MustProgress => false,
            AttributeKindCode::NoCallback => {
                todo!("TODO: Implement branch for AttributeKindCode::NoCallback")
            }
            AttributeKindCode::Hot => false,
            AttributeKindCode::NoProfile => false,
            AttributeKindCode::VScaleRange => false,
            AttributeKindCode::SwiftAsync => true,
            AttributeKindCode::NoSanitizeCoverage => false,
            AttributeKindCode::ElementType => true,
            AttributeKindCode::DisableSanitizerInstrumentation => false,
            AttributeKindCode::NoSanitizeBounds => false,
            AttributeKindCode::AllocAlign => true,
            AttributeKindCode::AllocatedPointer => true,
            AttributeKindCode::AllocKind => false,
            AttributeKindCode::PresplitCoroutine => {
                todo!("TODO: Implement branch for AttributeKindCode::PresplitCoroutine")
            }
            AttributeKindCode::FnRetThunkExtern => false,
            AttributeKindCode::SkipProfile => false,
            AttributeKindCode::Memory => true,
        }
    }
}
