use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

/// Linkage Codes.
///
/// See [MODULE_CODE_GLOBALVAR](https://www.llvm.org/docs/BitCodeFormat.html#module-code-globalvar-record).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LinkageCode {
    /// External linkage.
    External = 0,
    /// Weak linkage.
    Weak = 1,
    /// Appending linkage.
    Appending = 2,
    /// Internal linkage.
    Internal = 3,
    /// Link-once linkage.
    LinkOnce = 4,
    /// DLL import linkage.
    DllImport = 5,
    /// DLL export linkage.
    DLLExport = 6,
    /// Extern (weak) linkage.
    ExternWeak = 7,
    /// Common linkage.
    Common = 8,
    /// Private linkage.
    Private = 9,
    /// Weak order linkage.
    WeakOdr = 10,
    /// Link-once order linkage
    LinkonceOdr = 11,
    /// Available externally linkage.
    AvailableExternally = 12,
}

impl Display for LinkageCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
            LinkageCode::LinkonceOdr => write!(f, "linkonce_odr"),
            LinkageCode::AvailableExternally => write!(f, "available_externally"),
        }
    }
}

impl TryFrom<usize> for LinkageCode {
    type Error = error::JitError;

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
        } else if value == Self::LinkonceOdr as usize {
            Ok(Self::LinkonceOdr)
        } else if value == Self::AvailableExternally as usize {
            Ok(Self::AvailableExternally)
        } else {
            let error = error::JitError::InvalidLinkageCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
