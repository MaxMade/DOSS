//! Linkage Codes.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Linkage Codes.
///
/// All global variables and functions have to specify its linkage type.
///
/// See [MODULE_CODE_GLOBALVAR](https://www.llvm.org/docs/BitCodeFormat.html#module-code-globalvar-record) and [Linkage Types](https://llvm.org/docs/LangRef.html#linkage-types).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LinkageCode {
    /// External linkage.
    External = 0,
    /// Weak linkage: Same as `LinkOnce`, except unreferenced globals may not be discarded.
    Weak = 1,
    /// Appending linkage: Merge multiple symbols by appending within object file.
    Appending = 2,
    /// Internal linkage: Same as `Private`, except the value shows as a local symbol in the object file.
    Internal = 3,
    /// Link-once linkage: Multiple symbols will be merged at link time.
    LinkOnce = 4,
    /// DLL import linkage.
    DllImport = 5,
    /// DLL export linkage.
    DLLExport = 6,
    /// Extern (weak) linkage: Same as `Weak` execept undefined references will become null.
    ExternWeak = 7,
    /// Common linkage: Same as `Weak`, except must have a zero initializer.
    Common = 8,
    /// Private linkage: Only directly accessible by objects in the current module.
    Private = 9,
    /// Weak one-definition-rulelinkage.
    WeakOdr = 10,
    /// Link-once one-definition-rule linkage
    LinkOnceOdr = 11,
    /// Available externally linkage.
    AvailableExternally = 12,
    /// Link-once one-definition-rule linkage (but only replaced by something equivalent).
    LinkOnceOdrLinkage = 19,
}

impl Display for LinkageCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LinkageCode::External => write!(f, "external"),
            LinkageCode::Weak => write!(f, "weak"),
            LinkageCode::Appending => write!(f, "appending"),
            LinkageCode::Internal => write!(f, "internal"),
            LinkageCode::LinkOnce => write!(f, "linkonce"),
            LinkageCode::DllImport => write!(f, "dllimport"),
            LinkageCode::DLLExport => write!(f, "dllexport"),
            LinkageCode::ExternWeak => write!(f, "extern_weak"),
            LinkageCode::Common => write!(f, "common"),
            LinkageCode::Private => write!(f, "private"),
            LinkageCode::WeakOdr => write!(f, "weak_odr"),
            LinkageCode::LinkOnceOdr => write!(f, "linkonce_odr"),
            LinkageCode::AvailableExternally => write!(f, "available_externally"),
            LinkageCode::LinkOnceOdrLinkage => write!(f, "linkonce_odr_linkage"),
        }
    }
}

impl TryFrom<usize> for LinkageCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::External as usize {
            Ok(Self::External)
        } else if value == Self::Weak as usize {
            Ok(Self::Weak)
        } else if value == Self::Appending as usize {
            Ok(Self::Appending)
        } else if value == Self::Internal as usize {
            Ok(Self::Internal)
        } else if value == Self::LinkOnce as usize {
            Ok(Self::LinkOnce)
        } else if value == Self::DllImport as usize {
            Ok(Self::DllImport)
        } else if value == Self::DLLExport as usize {
            Ok(Self::DLLExport)
        } else if value == Self::ExternWeak as usize {
            Ok(Self::ExternWeak)
        } else if value == Self::Common as usize {
            Ok(Self::Common)
        } else if value == Self::Private as usize {
            Ok(Self::Private)
        } else if value == Self::WeakOdr as usize {
            Ok(Self::WeakOdr)
        } else if value == Self::LinkOnceOdr as usize {
            Ok(Self::LinkOnceOdr)
        } else if value == Self::AvailableExternally as usize {
            Ok(Self::AvailableExternally)
        } else if value == Self::LinkOnceOdrLinkage as usize {
            Ok(Self::LinkOnceOdrLinkage)
        } else {
            let error = error::ParserError::InvalidLinkageCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
