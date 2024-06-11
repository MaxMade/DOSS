//! Resolve attributes.

use crate::bitcode;
use crate::internal_bitcode;

use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn resolve_attribute(
        &mut self,
        internal_attribute: &internal_bitcode::blocks::attribute::Attribute,
    ) -> bitcode::attribute::Attribute {
        log::trace!("Resolving {}", internal_attribute);

        let attribute = match internal_attribute {
            internal_bitcode::blocks::attribute::Attribute::Alignment { alignment } => {
                bitcode::attribute::Attribute::Alignment {
                    alignment: *alignment,
                }
            }
            internal_bitcode::blocks::attribute::Attribute::AlwaysInline => {
                bitcode::attribute::Attribute::AlwaysInline
            }
            internal_bitcode::blocks::attribute::Attribute::ByVal => {
                bitcode::attribute::Attribute::ByVal
            }
            internal_bitcode::blocks::attribute::Attribute::InlineHint => {
                bitcode::attribute::Attribute::InlineHint
            }
            internal_bitcode::blocks::attribute::Attribute::InReg => {
                bitcode::attribute::Attribute::InReg
            }
            internal_bitcode::blocks::attribute::Attribute::MinSize => {
                bitcode::attribute::Attribute::MinSize
            }
            internal_bitcode::blocks::attribute::Attribute::Naked => {
                bitcode::attribute::Attribute::Naked
            }
            internal_bitcode::blocks::attribute::Attribute::Nest => {
                bitcode::attribute::Attribute::Nest
            }
            internal_bitcode::blocks::attribute::Attribute::NoAlias => {
                bitcode::attribute::Attribute::NoAlias
            }
            internal_bitcode::blocks::attribute::Attribute::NoBuiltin => {
                bitcode::attribute::Attribute::NoBuiltin
            }
            internal_bitcode::blocks::attribute::Attribute::NoCapture => {
                bitcode::attribute::Attribute::NoCapture
            }
            internal_bitcode::blocks::attribute::Attribute::NoDuplicate => {
                bitcode::attribute::Attribute::NoDuplicate
            }
            internal_bitcode::blocks::attribute::Attribute::NoImplicitFloat => {
                bitcode::attribute::Attribute::NoImplicitFloat
            }
            internal_bitcode::blocks::attribute::Attribute::NoInline => {
                bitcode::attribute::Attribute::NoInline
            }
            internal_bitcode::blocks::attribute::Attribute::NonLazyBind => {
                bitcode::attribute::Attribute::NonLazyBind
            }
            internal_bitcode::blocks::attribute::Attribute::NoRedZone => {
                bitcode::attribute::Attribute::NoRedZone
            }
            internal_bitcode::blocks::attribute::Attribute::NoReturn => {
                bitcode::attribute::Attribute::NoReturn
            }
            internal_bitcode::blocks::attribute::Attribute::NoUnwind => {
                bitcode::attribute::Attribute::NoUnwind
            }
            internal_bitcode::blocks::attribute::Attribute::OptimizeForSize => {
                bitcode::attribute::Attribute::OptimizeForSize
            }
            internal_bitcode::blocks::attribute::Attribute::ReadNone => {
                bitcode::attribute::Attribute::ReadNone
            }
            internal_bitcode::blocks::attribute::Attribute::ReadOnly => {
                bitcode::attribute::Attribute::ReadOnly
            }
            internal_bitcode::blocks::attribute::Attribute::Returned => {
                bitcode::attribute::Attribute::Returned
            }
            internal_bitcode::blocks::attribute::Attribute::ReturnsTwice => {
                bitcode::attribute::Attribute::ReturnsTwice
            }
            internal_bitcode::blocks::attribute::Attribute::SExt => {
                bitcode::attribute::Attribute::SExt
            }
            internal_bitcode::blocks::attribute::Attribute::StackAlignment { alignment } => {
                bitcode::attribute::Attribute::StackAlignment {
                    alignment: *alignment,
                }
            }
            internal_bitcode::blocks::attribute::Attribute::StackProtect => {
                bitcode::attribute::Attribute::StackProtect
            }
            internal_bitcode::blocks::attribute::Attribute::StackProtectReq => {
                bitcode::attribute::Attribute::StackProtectReq
            }
            internal_bitcode::blocks::attribute::Attribute::StackProtectStrong => {
                bitcode::attribute::Attribute::StackProtectStrong
            }
            internal_bitcode::blocks::attribute::Attribute::StructRet => {
                bitcode::attribute::Attribute::StructRet
            }
            internal_bitcode::blocks::attribute::Attribute::SanitizeAddress => {
                bitcode::attribute::Attribute::SanitizeAddress
            }
            internal_bitcode::blocks::attribute::Attribute::SanitizeThread => {
                bitcode::attribute::Attribute::SanitizeThread
            }
            internal_bitcode::blocks::attribute::Attribute::SanitizeMemory => {
                bitcode::attribute::Attribute::SanitizeMemory
            }
            internal_bitcode::blocks::attribute::Attribute::UwTable { sync } => {
                bitcode::attribute::Attribute::UwTable { sync: *sync }
            }
            internal_bitcode::blocks::attribute::Attribute::ZExt => {
                bitcode::attribute::Attribute::ZExt
            }
            internal_bitcode::blocks::attribute::Attribute::Builtin => {
                bitcode::attribute::Attribute::Builtin
            }
            internal_bitcode::blocks::attribute::Attribute::Cold => {
                bitcode::attribute::Attribute::Cold
            }
            internal_bitcode::blocks::attribute::Attribute::OptimizeNone => {
                bitcode::attribute::Attribute::OptimizeNone
            }
            internal_bitcode::blocks::attribute::Attribute::InAlloca => {
                bitcode::attribute::Attribute::InAlloca
            }
            internal_bitcode::blocks::attribute::Attribute::NonNull => {
                bitcode::attribute::Attribute::NonNull
            }
            internal_bitcode::blocks::attribute::Attribute::JumpTable => {
                bitcode::attribute::Attribute::JumpTable
            }
            internal_bitcode::blocks::attribute::Attribute::Dereferenceable { len } => {
                bitcode::attribute::Attribute::Dereferenceable { len: *len }
            }
            internal_bitcode::blocks::attribute::Attribute::DereferenceableOrNull { len } => {
                bitcode::attribute::Attribute::DereferenceableOrNull { len: *len }
            }
            internal_bitcode::blocks::attribute::Attribute::Convergent => {
                bitcode::attribute::Attribute::Convergent
            }
            internal_bitcode::blocks::attribute::Attribute::SafeStack => {
                bitcode::attribute::Attribute::SafeStack
            }
            internal_bitcode::blocks::attribute::Attribute::ArgMemOnly => {
                bitcode::attribute::Attribute::ArgMemOnly
            }
            internal_bitcode::blocks::attribute::Attribute::SwiftSelf => {
                bitcode::attribute::Attribute::SwiftSelf
            }
            internal_bitcode::blocks::attribute::Attribute::SwiftError => {
                bitcode::attribute::Attribute::SwiftError
            }
            internal_bitcode::blocks::attribute::Attribute::NoRecurse => {
                bitcode::attribute::Attribute::NoRecurse
            }
            internal_bitcode::blocks::attribute::Attribute::InaccessibleMemOnly => {
                bitcode::attribute::Attribute::InaccessibleMemOnly
            }
            internal_bitcode::blocks::attribute::Attribute::InaccessibleMemOrArgMemOnly => {
                bitcode::attribute::Attribute::InaccessibleMemOrArgMemOnly
            }
            internal_bitcode::blocks::attribute::Attribute::AllocSize { size, num } => {
                bitcode::attribute::Attribute::AllocSize {
                    size: *size,
                    num: *num,
                }
            }
            internal_bitcode::blocks::attribute::Attribute::WriteOnly => {
                bitcode::attribute::Attribute::WriteOnly
            }
            internal_bitcode::blocks::attribute::Attribute::Speculatable => {
                bitcode::attribute::Attribute::Speculatable
            }
            internal_bitcode::blocks::attribute::Attribute::StrictFp => {
                bitcode::attribute::Attribute::StrictFp
            }
            internal_bitcode::blocks::attribute::Attribute::SanitizeHWAddress => {
                bitcode::attribute::Attribute::SanitizeHWAddress
            }
            internal_bitcode::blocks::attribute::Attribute::NoCfCheck => {
                bitcode::attribute::Attribute::NoCfCheck
            }
            internal_bitcode::blocks::attribute::Attribute::OptimizeForFuzzing => {
                bitcode::attribute::Attribute::OptimizeForFuzzing
            }
            internal_bitcode::blocks::attribute::Attribute::ShadowCallStack => {
                bitcode::attribute::Attribute::ShadowCallStack
            }
            internal_bitcode::blocks::attribute::Attribute::SpeculativeLoadHardening => {
                bitcode::attribute::Attribute::SpeculativeLoadHardening
            }
            internal_bitcode::blocks::attribute::Attribute::ImmArg => {
                bitcode::attribute::Attribute::ImmArg
            }
            internal_bitcode::blocks::attribute::Attribute::WillReturn => {
                bitcode::attribute::Attribute::WillReturn
            }
            internal_bitcode::blocks::attribute::Attribute::NoFree => {
                bitcode::attribute::Attribute::NoFree
            }
            internal_bitcode::blocks::attribute::Attribute::NoSync => {
                bitcode::attribute::Attribute::NoSync
            }
            internal_bitcode::blocks::attribute::Attribute::SanitizeMemtag => {
                bitcode::attribute::Attribute::SanitizeMemtag
            }
            internal_bitcode::blocks::attribute::Attribute::Preallocated => {
                bitcode::attribute::Attribute::Preallocated
            }
            internal_bitcode::blocks::attribute::Attribute::NoMerge => {
                bitcode::attribute::Attribute::NoMerge
            }
            internal_bitcode::blocks::attribute::Attribute::NullPointerIsValid => {
                bitcode::attribute::Attribute::NullPointerIsValid
            }
            internal_bitcode::blocks::attribute::Attribute::NoUndef => {
                bitcode::attribute::Attribute::NoUndef
            }
            internal_bitcode::blocks::attribute::Attribute::ByRef => {
                bitcode::attribute::Attribute::ByRef
            }
            internal_bitcode::blocks::attribute::Attribute::MustProgress => {
                bitcode::attribute::Attribute::MustProgress
            }
            internal_bitcode::blocks::attribute::Attribute::NoCallback => {
                bitcode::attribute::Attribute::NoCallback
            }
            internal_bitcode::blocks::attribute::Attribute::Hot => {
                bitcode::attribute::Attribute::Hot
            }
            internal_bitcode::blocks::attribute::Attribute::NoProfile => {
                bitcode::attribute::Attribute::NoProfile
            }
            internal_bitcode::blocks::attribute::Attribute::VScaleRange { min, max } => {
                bitcode::attribute::Attribute::VScaleRange {
                    min: *min,
                    max: *max,
                }
            }
            internal_bitcode::blocks::attribute::Attribute::SwiftAsync => {
                bitcode::attribute::Attribute::SwiftAsync
            }
            internal_bitcode::blocks::attribute::Attribute::NoSanitizeCoverage => {
                bitcode::attribute::Attribute::NoSanitizeCoverage
            }
            internal_bitcode::blocks::attribute::Attribute::ElementType => {
                bitcode::attribute::Attribute::ElementType
            }
            internal_bitcode::blocks::attribute::Attribute::DisableSanitizerInstrumentation => {
                bitcode::attribute::Attribute::DisableSanitizerInstrumentation
            }
            internal_bitcode::blocks::attribute::Attribute::NoSanitizeBounds => {
                bitcode::attribute::Attribute::NoSanitizeBounds
            }
            internal_bitcode::blocks::attribute::Attribute::AllocatedPointer => {
                bitcode::attribute::Attribute::AllocatedPointer
            }
            internal_bitcode::blocks::attribute::Attribute::AllocKind { kind } => {
                bitcode::attribute::Attribute::AllocKind { kind: kind.clone() }
            }
            internal_bitcode::blocks::attribute::Attribute::PresplitCoroutine => {
                bitcode::attribute::Attribute::PresplitCoroutine
            }
            internal_bitcode::blocks::attribute::Attribute::FnRetThunkExtern => {
                bitcode::attribute::Attribute::FnRetThunkExtern
            }
            internal_bitcode::blocks::attribute::Attribute::SkipProfile => {
                bitcode::attribute::Attribute::SkipProfile
            }
            internal_bitcode::blocks::attribute::Attribute::StringAttribute { name } => {
                bitcode::attribute::Attribute::StringAttribute { name: name.clone() }
            }
            internal_bitcode::blocks::attribute::Attribute::StringValueAttribute {
                name,
                value,
            } => bitcode::attribute::Attribute::StringValueAttribute {
                name: name.clone(),
                value: value.clone(),
            },
            internal_bitcode::blocks::attribute::Attribute::Memory { value } => {
                bitcode::attribute::Attribute::Memory {
                    value: value.clone(),
                }
            }
        };

        return attribute;
    }
}
