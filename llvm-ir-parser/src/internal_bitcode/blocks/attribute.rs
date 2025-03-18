//! (Internal) LLVM Function-/Parameter-/Return-Value-Attributes.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::convert::TryFrom;
use core::fmt::Display;
use core::iter::Peekable;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// Target of attribute group.
#[allow(dead_code)]
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum AttributeGroupTarget {
    /// Return value attribute.
    ReturnValue,
    /// Function attribute.
    Function,
    /// Attribute of nth parameter.
    Parameter(usize),
    /// Attribute of nth type.
    Type(usize),
}

impl Display for AttributeGroupTarget {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AttributeGroupTarget::ReturnValue => write!(f, "Return Value"),
            AttributeGroupTarget::Function => write!(f, "Function"),
            AttributeGroupTarget::Parameter(idx) => write!(f, "{}. Parameter", idx),
            AttributeGroupTarget::Type(idx) => write!(f, "{}. Type", idx),
        }
    }
}

impl From<usize> for AttributeGroupTarget {
    fn from(value: usize) -> Self {
        if value == 0 {
            Self::ReturnValue
        } else if value == 0xFFFFFFFF {
            Self::Function
        } else {
            Self::Parameter(value - 1)
        }
    }
}

/// Attributes
///
/// See [Parameter Attributes](https://llvm.org/docs/LangRef.html#parameter-attributes) and
/// [Function Attributes](https://llvm.org/docs/LangRef.html#function-attributes).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Attribute {
    /// Align the parameter/function.
    Alignment {
        /// Required alignment.
        alignment: usize,
    },
    /// Always inline the function.
    AlwaysInline,
    /// Pass the argument by value.
    ByVal,
    /// May inline the function.
    InlineHint,
    /// Pass the argument in register.
    InReg,
    /// Optimize the function for minimum size.
    MinSize,
    /// Disable the generation of function pro-/epilogue.
    Naked,
    /// Indicate to excise the pointer parameter using the trampoline intrinsics.
    Nest,
    /// Ensure that the memory locations pointed by (or based on) the function argument/return
    /// value will no be externally modified (during the execution of the function).
    NoAlias,
    /// Recognize the function as non builtin.
    NoBuiltin,
    /// Indicate the callee does not capture the pointer.
    NoCapture,
    /// Indicate that calls to the function cannot be duplicated.
    NoDuplicate,
    /// Disallow implicit floating-point code.
    NoImplicitFloat,
    /// Never inline the function.
    NoInline,
    /// Suppress lazy symbol binding for the function.
    NonLazyBind,
    /// Disable the generation of a red zone.
    NoRedZone,
    /// Indicate the function will never return.
    NoReturn,
    /// Indicate the function will never raise an exception.
    NoUnwind,
    /// Optimize the function for minimum size.
    OptimizeForSize,
    /// Indicate the function computes result without reading/modifying state through any non-argument
    /// values (and without any pointer dereferencing).
    ReadNone,
    /// Indicate the function computes result without modifying state. Only argument pointers
    /// are dereferenced.
    ReadOnly,
    /// Indicate the function will always return its argument.
    Returned,
    /// Indicate the function returns twice (for example using `setjmp`).
    ReturnsTwice,
    /// Indicate that the parameter should be signed extended.
    SExt,
    /// Specify the required alignment for storing parameter to a stack slot.
    StackAlignment {
        /// Required alignment.
        alignment: usize,
    },
    /// Indicate the function should emit a stack smashing protector.
    StackProtect,
    /// Indicate the function should *always* emit a stack smashing protector.
    StackProtectReq,
    /// Indicate the function should emit a stack smashing protector.
    StackProtectStrong,
    /// Indicate the function return a hidden pointer to the structure.
    StructRet,
    /// Indicate enabled address sanitizer checks
    SanitizeAddress,
    /// Indicate enabled thread sanitizer checks
    SanitizeThread,
    /// Indicate enabled memory sanitizer checks
    SanitizeMemory,
    /// Require an unwind table.
    UwTable {
        /// Flag to require normal (*synchronus*) unwind table or asynchronous (instruction precise) unwind
        /// tables.
        sync: bool,
    },
    /// Indicate that the parameter should be zero extended.
    ZExt,
    /// Recognize the function as non builtin.
    Builtin,
    /// Indicate that the function is rarely called.
    Cold,
    /// Skip most optimization passes for this function.
    OptimizeNone,
    /// Allow the coller to take the address of outgoing stack arguments.
    InAlloca,
    /// Indicate that the parameter/return value is not null.
    NonNull,
    /// Indicate that the function should be added to the jump-instruction table at code-generation
    /// time.
    JumpTable,
    /// Indicate the parameter/return value is dereferencable (for at least `len` bytes).
    Dereferenceable {
        /// Number of dereferencable bytes.
        len: usize,
    },
    /// Indicate the parameter/return value is dereferencable or null (for at least `len` bytes).
    DereferenceableOrNull {
        /// Number of dereferencable bytes (in case of non-null pointer.
        len: usize,
    },
    /// Indicate a convergent function.
    Convergent,
    /// Indicate that safe stack protection (separate stack regions for protected return addresses/register
    /// spills/local variable and unsafe space) is enabled.
    SafeStack,
    /// Indicate that the only memory accesses inside the function are loads/stores to
    /// (pointer-typed) arguments.
    ArgMemOnly,
    /// Indicate the argument is the `self`/`context` parameter.
    SwiftSelf,
    /// Optimized for Swift error handling.
    SwiftError,
    /// Indicate the function will not directly/indirectly called recursively.
    NoRecurse,
    /// Indicate that the function may only access memory that is not accessible by the module being compiled before return from the function.
    InaccessibleMemOnly,
    /// Indicate that the function may only access memory that is either not accessible by the module being compiled, or is pointed to by its pointer arguments
    InaccessibleMemOrArgMemOnly,
    /// Indicate that the function will always return at least a given number of bytes (or null).
    AllocSize {
        /// Size of an individual element.
        size: usize,
        /// Number of elements.
        num: usize,
    },
    /// Indicates that the function may write to but does not read from memory visible outside the `writeonly` function.
    WriteOnly,
    /// Indicate that the function does not have any effects besides calculating its result and does not have undefined behavior.
    Speculatable,
    /// Requires strict floating-point semantics for called function.
    StrictFp,
    /// Indicate enabled hardware address sanitizer checks
    SanitizeHWAddress,
    /// Disabled control flow checks.
    NoCfCheck,
    /// Indicate that the function is optimized for maximum fuzzing signal
    OptimizeForFuzzing,
    /// Enabled shadow call stack.
    ShadowCallStack,
    /// Enabled speculative load hardening.
    SpeculativeLoadHardening,
    /// Indicate parameter requires to be immediate value.
    ImmArg,
    /// Indicate that a call of this function will either exhibit undefined behavior or comes back and continues execution at a point in the existing call stack that includes the current invocation.
    WillReturn,
    /// Indicate that the callee will not the pointer argument.
    NoFree,
    /// Indicate that the function will not communicate (synchronize) with other threads.
    NoSync,
    /// Indicate enabled memory tag sanitizer checks (for ARMv8 MTE).
    SanitizeMemtag,
    /// Indicate that the pointer parameter should really be passed by value to the function, and that the pointer parameter’s pointee has already been initialized before the call instruction.
    Preallocated,
    /// Prevent function call merging.
    NoMerge,
    /// Indicate null pointer is a valid argument.
    NullPointerIsValid,
    /// Indicate undefined behavior if `poison` or invalid value is passed/returned.
    NoUndef,
    /// Pass argument by reference.
    ByRef,
    /// Indicate the function is required to return, unwind or interact with the environment in an
    /// observable way.
    MustProgress,
    #[allow(missing_docs)] // TODO: Add documentation for AttributeKindCode::NoCallback
    NoCallback,
    /// Indicate that the function is an hot spot of the program execution.
    Hot,
    /// Prevent instrumentation based profiling
    NoProfile,
    /// Indicate minimum/maximum vscale value for the given function.
    VScaleRange {
        #[allow(missing_docs)] // TODO: Add documentation
        min: usize,
        #[allow(missing_docs)] // TODO: Add documentation
        max: usize,
    },
    /// Indicate that the parameter is the asynchronous context parameter and triggers the creation of a target-specific extended frame record to store this pointer
    SwiftAsync,
    /// Disable sanitizer coverage instrumentation for the given function.
    NoSanitizeCoverage,
    /// Specify pointer element type (compatible with opaque pointers).
    ElementType,
    /// Disable sanitizer instrumentation.
    DisableSanitizerInstrumentation,
    /// Disable bound sanitizer instrumentation.
    NoSanitizeBounds,
    /// Indicate the alignment of the return value is equal to the alignment of the given
    /// parameter.
    AllocatedPointer,
    /// Indicate the parameter will be manipulated by the allocator (e.g. `realloc`).
    AllocKind {
        /// Kind of allocation. For example: "alloc,uninitialized" or "free".
        kind: String,
    },
    // TODO: Add documentation for AttributeKindCode::PresplitCoroutine
    #[allow(missing_docs)]
    PresplitCoroutine,
    /// Indicate thate returns from the function should be replaced with jumps to
    /// externally-defined architecture-specific symbols (e.g. `__x86_return_thunk` for x86).
    FnRetThunkExtern,
    /// Prevent instrumentation based profiling.
    SkipProfile,
    /// Generic string attribute. For example: "thunk".
    StringAttribute {
        /// Name of string attribute. For example: "thunk".
        name: String,
    },
    /// Generic string attribute with additional value. For example: `"frame-pointer"="all"`.
    StringValueAttribute {
        /// Name of string attribute. For example: "frame-pointer".
        name: String,
        /// Value of string attribute. For example: "all".
        value: String,
    },
    /// Memory.
    Memory {
        /// Memory property.
        value: String,
    },
}

impl Display for Attribute {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Attribute::Alignment { alignment } => write!(f, "align {}", alignment),
            Attribute::AlwaysInline => write!(f, "alwaysinline"),
            Attribute::ByVal => write!(f, "byval"),
            Attribute::InlineHint => write!(f, "inlinehint"),
            Attribute::InReg => write!(f, "inreg"),
            Attribute::MinSize => write!(f, "minsize"),
            Attribute::Naked => write!(f, "naked"),
            Attribute::Nest => write!(f, "nest"),
            Attribute::NoAlias => write!(f, "noalias"),
            Attribute::NoBuiltin => write!(f, "nobuiltin"),
            Attribute::NoCapture => write!(f, "nocapture"),
            Attribute::NoDuplicate => write!(f, "noduplicate"),
            Attribute::NoImplicitFloat => write!(f, "noimplicitfloat"),
            Attribute::NoInline => write!(f, "noinline"),
            Attribute::NonLazyBind => write!(f, "nonlazybind"),
            Attribute::NoRedZone => write!(f, "noredzone"),
            Attribute::NoReturn => write!(f, "noreturn"),
            Attribute::NoUnwind => write!(f, "nounwind"),
            Attribute::OptimizeForSize => write!(f, "optimizeforsize"),
            Attribute::ReadNone => write!(f, "readnone"),
            Attribute::ReadOnly => write!(f, "readonly"),
            Attribute::Returned => write!(f, "returned"),
            Attribute::ReturnsTwice => write!(f, "returnstwice"),
            Attribute::SExt => write!(f, "signext"),
            Attribute::StackAlignment { alignment } => write!(f, "stackalignment({})", alignment),
            Attribute::StackProtect => write!(f, "ssp"),
            Attribute::StackProtectReq => write!(f, "sspreq"),
            Attribute::StackProtectStrong => write!(f, "sspstrong"),
            Attribute::StructRet => write!(f, "structret"),
            Attribute::SanitizeAddress => write!(f, "sanitizeaddress"),
            Attribute::SanitizeThread => write!(f, "sanitizethread"),
            Attribute::SanitizeMemory => write!(f, "sanitizememory"),
            Attribute::UwTable { sync: _ } => write!(f, "uwtable"),
            Attribute::ZExt => write!(f, "zeroext"),
            Attribute::Builtin => write!(f, "builtin"),
            Attribute::Cold => write!(f, "cold"),
            Attribute::OptimizeNone => write!(f, "optnone"),
            Attribute::InAlloca => write!(f, "inalloca"),
            Attribute::NonNull => write!(f, "nonnull"),
            Attribute::JumpTable => write!(f, "jumptable"),
            Attribute::Dereferenceable { len } => write!(f, "dereferenceable({})", len),
            Attribute::DereferenceableOrNull { len } => {
                write!(f, "dereferenceableornull({})", len)
            }
            Attribute::Convergent => write!(f, "convergent"),
            Attribute::SafeStack => write!(f, "safestack"),
            Attribute::ArgMemOnly => write!(f, "argmemonly"),
            Attribute::SwiftSelf => write!(f, "swiftself"),
            Attribute::SwiftError => write!(f, "swifterror"),
            Attribute::NoRecurse => write!(f, "norecurse"),
            Attribute::InaccessibleMemOnly => write!(f, "inaccessiblememonly"),
            Attribute::InaccessibleMemOrArgMemOnly => write!(f, "inaccessiblememorargmemonly"),
            Attribute::AllocSize { size, num } => write!(f, "allocsize({}, {})", size, num),
            Attribute::WriteOnly => write!(f, "writeonly"),
            Attribute::Speculatable => write!(f, "speculatable"),
            Attribute::StrictFp => write!(f, "strictfp"),
            Attribute::SanitizeHWAddress => write!(f, "sanitizehwaddress"),
            Attribute::NoCfCheck => write!(f, "nocfcheck"),
            Attribute::OptimizeForFuzzing => write!(f, "optforfuzzing"),
            Attribute::ShadowCallStack => write!(f, "shadowcallstack"),
            Attribute::SpeculativeLoadHardening => write!(f, "speculativeloadhardening"),
            Attribute::ImmArg => write!(f, "immarg"),
            Attribute::WillReturn => write!(f, "willreturn"),
            Attribute::NoFree => write!(f, "nofree"),
            Attribute::NoSync => write!(f, "nosync"),
            Attribute::SanitizeMemtag => write!(f, "sanitizememtag"),
            Attribute::Preallocated => write!(f, "preallocated"),
            Attribute::NoMerge => write!(f, "nomerge"),
            Attribute::NullPointerIsValid => write!(f, "nullpointerisvalid"),
            Attribute::NoUndef => write!(f, "noundef"),
            Attribute::ByRef => write!(f, "byref"),
            Attribute::MustProgress => write!(f, "mustprogress"),
            Attribute::NoCallback => write!(f, "nocallback"),
            Attribute::Hot => write!(f, "hot"),
            Attribute::NoProfile => write!(f, "noprofile"),
            Attribute::VScaleRange { min, max } => write!(f, "vscalerange({}, {})", min, max),
            Attribute::SwiftAsync => write!(f, "swiftasync"),
            Attribute::NoSanitizeCoverage => write!(f, "nosanitizecoverage"),
            Attribute::ElementType => write!(f, "elementtype"),
            Attribute::DisableSanitizerInstrumentation => {
                write!(f, "disablesanitizerinstrumentation")
            }
            Attribute::NoSanitizeBounds => write!(f, "nosanitizebounds"),
            Attribute::AllocatedPointer => write!(f, "allocatedpointer"),
            Attribute::AllocKind { kind } => write!(f, "allockind(\"{}\")", kind),
            Attribute::PresplitCoroutine => write!(f, "presplitcoroutine"),
            Attribute::FnRetThunkExtern => write!(f, "fnretthunkextern"),
            Attribute::SkipProfile => write!(f, "skipprofile"),
            Attribute::StringAttribute { name } => write!(f, "\"{}\"", name),
            Attribute::StringValueAttribute { name, value } => {
                write!(f, "\"{}\"=\"{}\"", name, value)
            }
            Attribute::Memory { value } => {
                write!(f, "memory({})", value)
            }
        }
    }
}

impl TryFrom<codes::attribute_kind_code::AttributeKindCode> for Attribute {
    type Error = error::ParserError;

    fn try_from(kind: codes::attribute_kind_code::AttributeKindCode) -> Result<Self, Self::Error> {
        match kind {
            codes::attribute_kind_code::AttributeKindCode::AlwaysInline => {
                return Ok(Self::AlwaysInline)
            }
            codes::attribute_kind_code::AttributeKindCode::ByVal => {
                return Ok(Self::ByVal);
            }
            codes::attribute_kind_code::AttributeKindCode::InlineHint => {
                return Ok(Self::InlineHint);
            }
            codes::attribute_kind_code::AttributeKindCode::InReg => {
                return Ok(Self::InReg);
            }
            codes::attribute_kind_code::AttributeKindCode::MinSize => {
                return Ok(Self::MinSize);
            }
            codes::attribute_kind_code::AttributeKindCode::Naked => {
                return Ok(Self::Naked);
            }
            codes::attribute_kind_code::AttributeKindCode::Nest => {
                return Ok(Self::Nest);
            }
            codes::attribute_kind_code::AttributeKindCode::NoAlias => {
                return Ok(Self::NoAlias);
            }
            codes::attribute_kind_code::AttributeKindCode::NoBuiltin => {
                return Ok(Self::NoBuiltin);
            }
            codes::attribute_kind_code::AttributeKindCode::NoCapture => {
                return Ok(Self::NoCapture);
            }
            codes::attribute_kind_code::AttributeKindCode::NoDuplicate => {
                return Ok(Self::NoDuplicate);
            }
            codes::attribute_kind_code::AttributeKindCode::NoImplicitFloat => {
                return Ok(Self::NoImplicitFloat);
            }
            codes::attribute_kind_code::AttributeKindCode::NoInline => {
                return Ok(Self::NoInline);
            }
            codes::attribute_kind_code::AttributeKindCode::NonLazyBind => {
                return Ok(Self::NonLazyBind);
            }
            codes::attribute_kind_code::AttributeKindCode::NoRedZone => {
                return Ok(Self::NoRedZone);
            }
            codes::attribute_kind_code::AttributeKindCode::NoReturn => {
                return Ok(Self::NoReturn);
            }
            codes::attribute_kind_code::AttributeKindCode::NoUnwind => {
                return Ok(Self::NoUnwind);
            }
            codes::attribute_kind_code::AttributeKindCode::OptimizeForSize => {
                return Ok(Self::OptimizeForSize);
            }
            codes::attribute_kind_code::AttributeKindCode::ReadNone => {
                return Ok(Self::ReadNone);
            }
            codes::attribute_kind_code::AttributeKindCode::ReadOnly => {
                return Ok(Self::ReadOnly);
            }
            codes::attribute_kind_code::AttributeKindCode::Returned => {
                return Ok(Self::Returned);
            }
            codes::attribute_kind_code::AttributeKindCode::ReturnsTwice => {
                return Ok(Self::ReturnsTwice);
            }
            codes::attribute_kind_code::AttributeKindCode::SExt => {
                return Ok(Self::SExt);
            }
            codes::attribute_kind_code::AttributeKindCode::StackProtect => {
                return Ok(Self::StackProtect);
            }
            codes::attribute_kind_code::AttributeKindCode::StackProtectReq => {
                return Ok(Self::StackProtectReq);
            }
            codes::attribute_kind_code::AttributeKindCode::StackProtectStrong => {
                return Ok(Self::StackProtectStrong);
            }
            codes::attribute_kind_code::AttributeKindCode::StructRet => {
                return Ok(Self::StructRet);
            }
            codes::attribute_kind_code::AttributeKindCode::SanitizeAddress => {
                return Ok(Self::SanitizeAddress);
            }
            codes::attribute_kind_code::AttributeKindCode::SanitizeThread => {
                return Ok(Self::SanitizeThread);
            }
            codes::attribute_kind_code::AttributeKindCode::SanitizeMemory => {
                return Ok(Self::SanitizeMemory);
            }
            codes::attribute_kind_code::AttributeKindCode::UwTable => {
                return Ok(Self::UwTable { sync: true });
            }
            codes::attribute_kind_code::AttributeKindCode::ZExt => {
                return Ok(Self::ZExt);
            }
            codes::attribute_kind_code::AttributeKindCode::Builtin => {
                return Ok(Self::Builtin);
            }
            codes::attribute_kind_code::AttributeKindCode::Cold => {
                return Ok(Self::Cold);
            }
            codes::attribute_kind_code::AttributeKindCode::OptimizeNone => {
                return Ok(Self::OptimizeNone);
            }
            codes::attribute_kind_code::AttributeKindCode::InAlloca => {
                return Ok(Self::InAlloca);
            }
            codes::attribute_kind_code::AttributeKindCode::NonNull => {
                return Ok(Self::NonNull);
            }
            codes::attribute_kind_code::AttributeKindCode::JumpTable => {
                return Ok(Self::JumpTable);
            }
            codes::attribute_kind_code::AttributeKindCode::Convergent => {
                return Ok(Self::Convergent);
            }
            codes::attribute_kind_code::AttributeKindCode::SafeStack => {
                return Ok(Self::SafeStack);
            }
            codes::attribute_kind_code::AttributeKindCode::ArgMemOnly => {
                return Ok(Self::ArgMemOnly);
            }
            codes::attribute_kind_code::AttributeKindCode::SwiftSelf => {
                return Ok(Self::SwiftSelf);
            }
            codes::attribute_kind_code::AttributeKindCode::SwiftError => {
                return Ok(Self::SwiftError);
            }
            codes::attribute_kind_code::AttributeKindCode::NoRecurse => {
                return Ok(Self::NoRecurse);
            }
            codes::attribute_kind_code::AttributeKindCode::InaccessibleMemOnly => {
                return Ok(Self::InaccessibleMemOnly);
            }
            codes::attribute_kind_code::AttributeKindCode::InaccessibleMemOrArgMemOnly => {
                return Ok(Self::InaccessibleMemOrArgMemOnly);
            }
            codes::attribute_kind_code::AttributeKindCode::WriteOnly => {
                return Ok(Self::WriteOnly);
            }
            codes::attribute_kind_code::AttributeKindCode::Speculatable => {
                return Ok(Self::Speculatable);
            }
            codes::attribute_kind_code::AttributeKindCode::StrictFp => {
                return Ok(Self::StrictFp);
            }
            codes::attribute_kind_code::AttributeKindCode::SanitizeHWAddress => {
                return Ok(Self::SanitizeHWAddress);
            }
            codes::attribute_kind_code::AttributeKindCode::NoCfCheck => {
                return Ok(Self::NoCfCheck);
            }
            codes::attribute_kind_code::AttributeKindCode::OptimizeForFuzzing => {
                return Ok(Self::OptimizeForFuzzing);
            }
            codes::attribute_kind_code::AttributeKindCode::ShadowCallStack => {
                return Ok(Self::ShadowCallStack);
            }
            codes::attribute_kind_code::AttributeKindCode::SpeculativeLoadHardening => {
                return Ok(Self::SpeculativeLoadHardening);
            }
            codes::attribute_kind_code::AttributeKindCode::ImmArg => {
                return Ok(Self::ImmArg);
            }
            codes::attribute_kind_code::AttributeKindCode::WillReturn => {
                return Ok(Self::WillReturn);
            }
            codes::attribute_kind_code::AttributeKindCode::NoFree => {
                return Ok(Self::NoFree);
            }
            codes::attribute_kind_code::AttributeKindCode::NoSync => {
                return Ok(Self::NoSync);
            }
            codes::attribute_kind_code::AttributeKindCode::SanitizeMemtag => {
                return Ok(Self::SanitizeMemtag);
            }
            codes::attribute_kind_code::AttributeKindCode::Preallocated => {
                return Ok(Self::Preallocated);
            }
            codes::attribute_kind_code::AttributeKindCode::NoMerge => {
                return Ok(Self::NoMerge);
            }
            codes::attribute_kind_code::AttributeKindCode::NullPointerIsValid => {
                return Ok(Self::NullPointerIsValid);
            }
            codes::attribute_kind_code::AttributeKindCode::NoUndef => {
                return Ok(Self::NoUndef);
            }
            codes::attribute_kind_code::AttributeKindCode::ByRef => {
                return Ok(Self::ByRef);
            }
            codes::attribute_kind_code::AttributeKindCode::MustProgress => {
                return Ok(Self::MustProgress);
            }
            codes::attribute_kind_code::AttributeKindCode::NoCallback => {
                return Ok(Self::NoCallback);
            }
            codes::attribute_kind_code::AttributeKindCode::Hot => {
                return Ok(Self::Hot);
            }
            codes::attribute_kind_code::AttributeKindCode::NoProfile => {
                return Ok(Self::NoProfile);
            }
            codes::attribute_kind_code::AttributeKindCode::SwiftAsync => {
                return Ok(Self::SwiftAsync);
            }
            codes::attribute_kind_code::AttributeKindCode::NoSanitizeCoverage => {
                return Ok(Self::NoSanitizeCoverage);
            }
            codes::attribute_kind_code::AttributeKindCode::ElementType => {
                return Ok(Self::ElementType);
            }
            codes::attribute_kind_code::AttributeKindCode::DisableSanitizerInstrumentation => {
                return Ok(Self::DisableSanitizerInstrumentation);
            }
            codes::attribute_kind_code::AttributeKindCode::NoSanitizeBounds => {
                return Ok(Self::NoSanitizeBounds);
            }
            codes::attribute_kind_code::AttributeKindCode::AllocatedPointer => {
                return Ok(Self::AllocatedPointer);
            }
            codes::attribute_kind_code::AttributeKindCode::PresplitCoroutine => {
                return Ok(Self::PresplitCoroutine);
            }
            codes::attribute_kind_code::AttributeKindCode::FnRetThunkExtern => {
                return Ok(Self::FnRetThunkExtern);
            }
            codes::attribute_kind_code::AttributeKindCode::SkipProfile => {
                return Ok(Self::SkipProfile);
            }
            _ => {
                let error = error::ParserError::InvalidAttributeKindCode {
                    code: kind as usize,
                };
                return Err(error);
            }
        }
    }
}

impl TryFrom<&mut Peekable<core::slice::Iter<'_, usize>>> for Attribute {
    type Error = error::ParserError;

    fn try_from(iter: &mut Peekable<core::slice::Iter<'_, usize>>) -> Result<Self, Self::Error> {
        /* Read attribute code */
        let code = match iter.next() {
            Some(code) => *code,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read attribute code of attribute group entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Well-known attribute */
        if code == 0 {
            let kind = match iter.next() {
                Some(kind) => *kind,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read attribute kind code of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let kind = match codes::attribute_kind_code::AttributeKindCode::try_from(kind) {
                Ok(kind) => kind,
                Err(error) => {
                    log::error!(
                        "Unable to read attribute kind code of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            Self::try_from(kind)

        /* Well-known attribute with an integer value */
        } else if code == 1 {
            let kind = match iter.next() {
                Some(kind) => *kind,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read attribute kind code of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let kind = match codes::attribute_kind_code::AttributeKindCode::try_from(kind) {
                Ok(kind) => kind,
                Err(error) => {
                    log::error!(
                        "Unable to read attribute kind code of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let value = match iter.next() {
                Some(kind) => *kind,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read attribute value of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            match kind {
                codes::attribute_kind_code::AttributeKindCode::Alignment => {
                    Ok(Self::Alignment { alignment: value })
                }
                codes::attribute_kind_code::AttributeKindCode::StackAlignment => {
                    Ok(Self::StackAlignment { alignment: value })
                }
                codes::attribute_kind_code::AttributeKindCode::Dereferenceable => {
                    Ok(Self::Dereferenceable { len: value })
                }
                codes::attribute_kind_code::AttributeKindCode::DereferenceableOrNull => {
                    Ok(Self::DereferenceableOrNull { len: value })
                }
                codes::attribute_kind_code::AttributeKindCode::AllocSize => {
                    let num = value & 0xFFFFFFFF;
                    let size = (value >> 32) & 0xFFFFFFFF;
                    Ok(Self::AllocSize { size, num })
                }
                codes::attribute_kind_code::AttributeKindCode::VScaleRange => {
                    let max = value & 0xFFFFFFFF;
                    let min = (value >> 32) & 0xFFFFFFFF;
                    Ok(Self::VScaleRange { min, max })
                }
                codes::attribute_kind_code::AttributeKindCode::AllocAlign => {
                    todo!("TODO: Implement AllocAlign")
                }
                codes::attribute_kind_code::AttributeKindCode::AllocKind => {
                    if value == 0 {
                        return Ok(Self::AllocKind {
                            kind: String::from("unknown"),
                        });
                    }

                    let mut kind = String::new();
                    const KINDS: [(usize, &str); 6] = [
                        (1 << 0, "alloc"),
                        (1 << 1, "realloc"),
                        (1 << 2, "free"),
                        (1 << 3, "uninitialized"),
                        (1 << 4, "zeroed"),
                        (1 << 5, "aligned"),
                    ];
                    for (numeric_value, str_value) in KINDS {
                        if value & numeric_value != 0 {
                            kind.push_str(str_value);
                            kind.push_str(",");
                        }
                    }
                    if kind.ends_with(",") {
                        kind.remove(kind.len() - 1);
                    }

                    Ok(Self::AllocKind { kind })
                }
                codes::attribute_kind_code::AttributeKindCode::UwTable => {
                    let sync = (value & 0b1) != 0;
                    Ok(Self::UwTable { sync })
                }
                codes::attribute_kind_code::AttributeKindCode::Memory => {
                    let value = match value {
                        0 => String::from("none"),
                        1 => String::from("argmen: read"),
                        2 => String::from("argmen: write"),
                        3 => String::from("argmen: readwrite"),
                        12 => String::from("inaccessiblemem: readwrite"),
                        15 => String::from("argmem: readwrite, inaccessiblemem: readwrite"),
                        16 => String::from("readwrite, argmem: none, inaccessiblemem: none"),
                        17 => String::from("read, inaccessiblemem: none"),
                        21 => String::from("read"),
                        34 => String::from("write, inaccessiblemem: none"),
                        47 => String::from("write, argmem: readwrite, inaccessiblemem: readwrite"),
                        48 => String::from("write, argmem: readwrite, inaccessiblemem: readwrite"),
                        51 => String::from("readwrite, inaccessiblemem: none"),
                        x => String::from(alloc::format!("unknown({:x}", x)),
                    };
                    Ok(Self::Memory { value })
                }
                _ => {
                    let error = error::ParserError::InvalidAttributeKindCode {
                        code: kind as usize,
                    };
                    log::error!(
                        "Unable to read well-known attribute (with integer value) code of attribute code entry: {}",
                        error
                    );
                    return Err(error);
                }
            }

        /* String attribute */
        } else if code == 3 {
            let mut name = String::new();
            while let Some(operand) = iter.next() {
                let character = char::from_u32(*operand as u32).unwrap_or('�');
                name.push(character);
            }

            Ok(Self::StringAttribute { name })

        /* String attribute with a string value */
        } else if code == 4 {
            let mut pair = vec![String::new()];
            while pair.len() < 3 {
                let operand = match iter.next() {
                    Some(operand) => operand,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse string attribute (with string value) in attribute group entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                if *operand == 0 {
                    pair.push(String::new());
                    continue;
                }

                let character = char::from_u32(*operand as u32).unwrap_or('�');
                pair.last_mut().unwrap().push(character);
            }

            pair.pop();
            let value = pair.pop().unwrap();
            let name = pair.pop().unwrap();
            Ok(Self::StringValueAttribute { name, value })

        /* Type attribute */
        } else if code == 6 {
            /* Get attribute kind */
            let kind = match iter.next() {
                Some(kind) => *kind,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read attribute kind code of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let kind = match codes::attribute_kind_code::AttributeKindCode::try_from(kind) {
                Ok(kind) => kind,
                Err(error) => {
                    log::error!(
                        "Unable to read attribute kind code of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            /* Get associated type */
            let _ty = match iter.next() {
                Some(ty) => *ty,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read associated type of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            Self::try_from(kind)

        /* Unknown code */
        } else {
            let error = error::ParserError::InvalidAttributeCode { code };
            log::error!(
                "Unable to read attribute code of attribute group entry: {}",
                error
            );
            return Err(error);
        }
    }
}

/// Attribute Group
///
/// The `PARAMATTR_GROUP_BLOCK` record defines an new attribute group which can be referenced
/// within the `PARAMATTR_CODE_ENTRY`.
///
/// Encoding: `[ENTRY, grpid, paramidx, attr0, attr1, ...]`. For encoding of `attr<n>` see
/// [AttributeKingCode](crate::parser::codes::attribute_kind_code::AttributeKindCode).
///
/// See [PARAMATTR_GRP_CODE_ENTRY Record](https://www.llvm.org/docs/BitCodeFormat.html#paramattr-grp-code-entry-record).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct AttributeGroup {
    /// Group ID (which may be referenced by `PARAMATTR_CODE_ENTRY`.
    pub group_id: usize,
    /// Target of the attribute group.
    pub target: AttributeGroupTarget,
    /// List of supplied attributes.
    pub attributes: Vec<Attribute>,
}

impl Display for AttributeGroup {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "AttributeGroup(ID: {}, Target: {}, Attributes: ",
            self.group_id, self.target,
        )?;

        let attributes_len = self.attributes.len();
        for (i, attribute) in self.attributes.iter().enumerate() {
            write!(f, "{}", attribute)?;
            if i < attributes_len - 1 {
                write!(f, ", ")?;
            }
        }

        write!(f, ")")
    }
}

impl<'a> ProcessRecord<AttributeGroup> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `AttributeGroup` record
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [InvalidAttributeCode ](crate::error::ParserError::InvalidAttributeCode)
    fn process_unabbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<AttributeGroup>, error::ParserError> {
        /* Read group id */
        let group_id = match record.operands.get(0) {
            Some(group_id) => *group_id,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read group id of attribute group entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Read target */
        let target = match record.operands.get(1) {
            Some(target) => AttributeGroupTarget::from(*target),
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read target of attribute group entry: {}", error);
                return Err(error);
            }
        };

        /* Read attributes */
        let mut attributes = Vec::new();
        let mut operands = record.operands[2..].iter().peekable();
        while operands.peek().is_some() {
            let attribute = match Attribute::try_from(&mut operands) {
                Ok(attribute) => attribute,
                Err(error) => {
                    log::error!(
                        "Unable to read attribute of attribute group entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

            attributes.push(attribute);
        }

        let attr_group = AttributeGroup {
            group_id,
            target,
            attributes,
        };
        log::debug!("{}", attr_group);

        self.attribute_group_table
            .insert(attr_group.group_id, attr_group);
        return Ok(PhantomData::default());
    }
}
