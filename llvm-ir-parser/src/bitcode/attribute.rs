use std::convert::TryFrom;
use std::fmt::Display;
use std::iter::Peekable;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::record;
use crate::codes;
use crate::error;

#[derive(Debug, PartialEq, Eq)]
pub enum AttributeGroupTarget {
    ReturnValue,
    Function,
    Parameter(usize),
}

impl Display for AttributeGroupTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AttributeGroupTarget::ReturnValue => write!(f, "Return Value"),
            AttributeGroupTarget::Function => write!(f, "Function"),
            AttributeGroupTarget::Parameter(idx) => write!(f, "{}. Parameter", idx),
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

#[derive(Debug, PartialEq, Eq)]
pub enum Attribute {
    Alignment {
        alignment: usize,
    },
    AlwaysInline,
    ByVal,
    InlineHint,
    InReg,
    MinSize,
    Naked,
    Nest,
    NoAlias,
    NoBuiltin,
    NoCapture,
    NoDuplicate,
    NoImplicitFloat,
    NoInline,
    NonLazyBind,
    NoRedZone,
    NoReturn,
    NoUnwind,
    OptimizeForSize,
    ReadNone,
    ReadOnly,
    Returned,
    ReturnsTwice,
    SExt,
    StackAlignment {
        alignment: usize,
    },
    StackProtect,
    StackProtectReq,
    StackProtectStrong,
    StructRet,
    SanitizeAddress,
    SanitizeThread,
    SanitizeMemory,
    UwTable,
    ZExt,
    Builtin,
    Cold,
    OptimizeNone,
    InAlloca,
    NonNull,
    JumpTable,
    Dereferenceable {
        len: usize,
    },
    DereferenceableOrNull {
        len: usize,
    },
    Convergent,
    SafeStack,
    ArgMemOnly,
    SwiftSelf,
    SwiftError,
    NoRecurse,
    InaccessibleMemOnly,
    InaccessibleMemOrArgMemOnly,
    AllocSize {
        size: usize,
        num: usize,
    },
    WriteOnly,
    Speculatable,
    StrictFp,
    SanitizeHWAddress,
    NoCfCheck,
    OptimizeForFuzzing,
    ShadowCallStack,
    SpeculativeLoadHardening,
    ImmArg,
    WillReturn,
    NoFree,
    NoSync,
    SanitizeMemtag,
    Preallocated,
    NoMerge,
    NullPointerIsValid,
    NoUndef,
    ByRef,
    MustProgress,
    NoCallback,
    Hot,
    NoProfile,
    VScaleRange {
        min: usize,
        max: usize,
    },
    SwiftAsync,
    NoSanitizeCoverage,
    ElementType,
    DisableSanitizerInstrumentation,
    NoSanitizeBounds,
    AllocAlign {
        size: usize,
        num: usize,
        alignment: usize,
    },
    AllocatedPointer,
    AllocKind,
    PresplitCoroutine,
    FnRetThunkExtern,
    SkipProfile,
    StringAttribute {
        name: String,
    },
    StringValueAttribute {
        name: String,
        value: String,
    },
}

impl Display for Attribute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Attribute::Alignment { alignment } => write!(f, "alignment({})", alignment),
            Attribute::AlwaysInline => write!(f, "always_inline"),
            Attribute::ByVal => write!(f, "by_val"),
            Attribute::InlineHint => write!(f, "inline_hint"),
            Attribute::InReg => write!(f, "in_reg"),
            Attribute::MinSize => write!(f, "min_size"),
            Attribute::Naked => write!(f, "naked"),
            Attribute::Nest => write!(f, "nest"),
            Attribute::NoAlias => write!(f, "no_alias"),
            Attribute::NoBuiltin => write!(f, "no_builtin"),
            Attribute::NoCapture => write!(f, "no_capture"),
            Attribute::NoDuplicate => write!(f, "no_duplicate"),
            Attribute::NoImplicitFloat => write!(f, "no_implicit_float"),
            Attribute::NoInline => write!(f, "no_inline"),
            Attribute::NonLazyBind => write!(f, "non_lazy_bind"),
            Attribute::NoRedZone => write!(f, "no_red_zone"),
            Attribute::NoReturn => write!(f, "no_return"),
            Attribute::NoUnwind => write!(f, "no_unwind"),
            Attribute::OptimizeForSize => write!(f, "optimize_for_size"),
            Attribute::ReadNone => write!(f, "read_none"),
            Attribute::ReadOnly => write!(f, "read_only"),
            Attribute::Returned => write!(f, "returned"),
            Attribute::ReturnsTwice => write!(f, "returns_twice"),
            Attribute::SExt => write!(f, "s_ext"),
            Attribute::StackAlignment { alignment } => write!(f, "stack_alignment({})", alignment),
            Attribute::StackProtect => write!(f, "stack_protect"),
            Attribute::StackProtectReq => write!(f, "stack_protect_req"),
            Attribute::StackProtectStrong => write!(f, "stack_protect_strong"),
            Attribute::StructRet => write!(f, "struct_ret"),
            Attribute::SanitizeAddress => write!(f, "sanitize_address"),
            Attribute::SanitizeThread => write!(f, "sanitize_thread"),
            Attribute::SanitizeMemory => write!(f, "sanitize_memory"),
            Attribute::UwTable => write!(f, "uw_table"),
            Attribute::ZExt => write!(f, "z_ext"),
            Attribute::Builtin => write!(f, "builtin"),
            Attribute::Cold => write!(f, "cold"),
            Attribute::OptimizeNone => write!(f, "optimize_none"),
            Attribute::InAlloca => write!(f, "in_alloca"),
            Attribute::NonNull => write!(f, "non_null"),
            Attribute::JumpTable => write!(f, "jump_table"),
            Attribute::Dereferenceable { len } => write!(f, "dereferenceable({})", len),
            Attribute::DereferenceableOrNull { len } => {
                write!(f, "dereferenceable_or_null({})", len)
            }
            Attribute::Convergent => write!(f, "convergent"),
            Attribute::SafeStack => write!(f, "safestack"),
            Attribute::ArgMemOnly => write!(f, "argmemonly"),
            Attribute::SwiftSelf => write!(f, "swift_self"),
            Attribute::SwiftError => write!(f, "swift_error"),
            Attribute::NoRecurse => write!(f, "no_recurse"),
            Attribute::InaccessibleMemOnly => write!(f, "inaccessiblemem_only"),
            Attribute::InaccessibleMemOrArgMemOnly => write!(f, "inaccessiblemem_or_argmemonly"),
            Attribute::AllocSize { size, num } => write!(f, "alloc_size({}, {})", size, num),
            Attribute::WriteOnly => write!(f, "writeonly"),
            Attribute::Speculatable => write!(f, "speculatable"),
            Attribute::StrictFp => write!(f, "strict_fp"),
            Attribute::SanitizeHWAddress => write!(f, "sanitize_hwaddress"),
            Attribute::NoCfCheck => write!(f, "nocf_check"),
            Attribute::OptimizeForFuzzing => write!(f, "opt_for_fuzzing"),
            Attribute::ShadowCallStack => write!(f, "shadowcallstack"),
            Attribute::SpeculativeLoadHardening => write!(f, "speculative_load_hardening"),
            Attribute::ImmArg => write!(f, "immarg"),
            Attribute::WillReturn => write!(f, "willreturn"),
            Attribute::NoFree => write!(f, "nofree"),
            Attribute::NoSync => write!(f, "nosync"),
            Attribute::SanitizeMemtag => write!(f, "sanitize_memtag"),
            Attribute::Preallocated => write!(f, "preallocated"),
            Attribute::NoMerge => write!(f, "no_merge"),
            Attribute::NullPointerIsValid => write!(f, "null_pointer_is_valid"),
            Attribute::NoUndef => write!(f, "noundef"),
            Attribute::ByRef => write!(f, "byref"),
            Attribute::MustProgress => write!(f, "mustprogress"),
            Attribute::NoCallback => write!(f, "no_callback"),
            Attribute::Hot => write!(f, "hot"),
            Attribute::NoProfile => write!(f, "no_profile"),
            Attribute::VScaleRange { min, max } => write!(f, "vscale_range({}, {})", min, max),
            Attribute::SwiftAsync => write!(f, "swift_async"),
            Attribute::NoSanitizeCoverage => write!(f, "no_sanitize_coverage"),
            Attribute::ElementType => write!(f, "elementtype"),
            Attribute::DisableSanitizerInstrumentation => {
                write!(f, "disable_sanitizer_instrumentation")
            }
            Attribute::NoSanitizeBounds => write!(f, "no_sanitize_bounds"),
            Attribute::AllocAlign {
                size,
                num,
                alignment,
            } => write!(f, "alloc_align({}, {}, {})", size, num, alignment),
            Attribute::AllocatedPointer => write!(f, "allocated_pointer"),
            Attribute::AllocKind => write!(f, "alloc_kind"),
            Attribute::PresplitCoroutine => write!(f, "presplit_coroutine"),
            Attribute::FnRetThunkExtern => write!(f, "fnretthunk_extern"),
            Attribute::SkipProfile => write!(f, "skip_profile"),
            Attribute::StringAttribute { name } => write!(f, "{}", name),
            Attribute::StringValueAttribute { name, value } => write!(f, "{}({})", name, value),
        }
    }
}

impl TryFrom<&mut Peekable<std::slice::Iter<'_, usize>>> for Attribute {
    type Error = error::JitError;

    fn try_from(iter: &mut Peekable<std::slice::Iter<'_, usize>>) -> Result<Self, Self::Error> {
        /* Read attribute code */
        let code = match iter.next() {
            Some(code) => *code,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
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
                    let error = error::JitError::InvalidRecordOperandNumber;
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
                    return Ok(Self::UwTable);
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
                codes::attribute_kind_code::AttributeKindCode::AllocKind => {
                    return Ok(Self::AllocKind);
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
                    let error = error::JitError::InvalidAttributeKindCode { code };
                    log::error!(
                        "Unable to well-known attribute code of attribute code entry: {}",
                        error
                    );
                    return Err(error);
                }
            }

        /* Well-known attribute with an integer value */
        } else if code == 1 {
            let kind = match iter.next() {
                Some(kind) => *kind,
                None => {
                    let error = error::JitError::InvalidRecordOperandNumber;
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
                    let error = error::JitError::InvalidRecordOperandNumber;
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
                _ => {
                    let error = error::JitError::InvalidAttributeKindCode { code };
                    log::error!(
                        "Unable to well-known attribute (with integer value) code of attribute code entry: {}",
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
                        let error = error::JitError::InvalidRecordOperandNumber;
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

        /* Unknown code */
        } else {
            let error = error::JitError::InvalidAttributeCode { code };
            log::error!(
                "Unable to read attribute code of attribute group entry: {}",
                error
            );
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AttributeGroup {
    pub group_id: usize,
    pub target: AttributeGroupTarget,
    pub attributes: Vec<AttributeRef>,
}

impl Display for AttributeGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let list: Vec<String> = self.attributes.iter().map(|e| e.to_string()).collect();
        write!(
            f,
            "AttributeGroup(ID: {}, Target: {}, Attributes: {})",
            self.group_id,
            self.target,
            list.join(", ")
        )
    }
}

impl TryFrom<record::Record> for AttributeGroup {
    type Error = error::JitError;

    fn try_from(value: record::Record) -> Result<Self, Self::Error> {
        match value {
            record::Record::AbbreviatedRecord(record) => Self::try_from(record),
            record::Record::UnabbreviatedRecord(record) => Self::try_from(record),
        }
    }
}

impl TryFrom<record::AbbreviatedRecord> for AttributeGroup {
    type Error = error::JitError;

    fn try_from(value: record::AbbreviatedRecord) -> Result<Self, Self::Error> {
        todo!("TODO: Implement AttributeGroup::try_from({})", value)
    }
}

impl TryFrom<record::UnabbreviatedRecord> for AttributeGroup {
    type Error = error::JitError;

    fn try_from(value: record::UnabbreviatedRecord) -> Result<Self, Self::Error> {
        /* Read group id */
        let group_id = match value.operands.get(0) {
            Some(group_id) => *group_id,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read group id of attribute group entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Read target */
        let target = match value.operands.get(1) {
            Some(target) => AttributeGroupTarget::from(*target),
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read target of attribute group entry: {}", error);
                return Err(error);
            }
        };

        /* Read attributes */
        let mut attributes = Vec::new();
        let mut operands = value.operands[2..].iter().peekable();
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

            attributes.push(AttributeRef::new(attribute));
        }

        Ok(Self {
            group_id,
            target,
            attributes,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeRef(Rc<Attribute>);

impl AsRef<Attribute> for AttributeRef {
    fn as_ref(&self) -> &Attribute {
        self.0.as_ref()
    }
}

impl Deref for AttributeRef {
    type Target = Attribute;

    fn deref(&self) -> &Attribute {
        self.0.deref()
    }
}

impl Display for AttributeRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AttributeRef {
    pub fn new(ty: Attribute) -> Self {
        Self(Rc::new(ty))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeGroupRef(Rc<AttributeGroup>);

impl AsRef<AttributeGroup> for AttributeGroupRef {
    fn as_ref(&self) -> &AttributeGroup {
        self.0.as_ref()
    }
}

impl Deref for AttributeGroupRef {
    type Target = AttributeGroup;

    fn deref(&self) -> &AttributeGroup {
        self.0.deref()
    }
}

impl Display for AttributeGroupRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AttributeGroupRef {
    pub fn new(ty: AttributeGroup) -> Self {
        Self(Rc::new(ty))
    }
}
