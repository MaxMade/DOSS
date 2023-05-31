//! DLL Storage Class Code.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// DLL Storage Class Code
///
/// Each global variable, function or alias can specify one of the following DLL storage class.
///
/// See [MODULE_CODE_GLOBALVAR Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-globalvar-record) and [DLL Storage Classes](https://llvm.org/docs/LangRef.html#dll-storage-classes).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum DLLStorageClassCode {
    /// Default.
    Default = 0,
    /// DLL import.
    DLLImport = 1,
    /// DLL export.
    DLLExport = 2,
}

impl Display for DLLStorageClassCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DLLStorageClassCode::Default => write!(f, "Default"),
            DLLStorageClassCode::DLLImport => write!(f, "DLLImport"),
            DLLStorageClassCode::DLLExport => write!(f, "DLLExport"),
        }
    }
}

impl TryFrom<usize> for DLLStorageClassCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Default as usize {
            Ok(Self::Default)
        } else if value == Self::DLLImport as usize {
            Ok(Self::DLLImport)
        } else if value == Self::DLLExport as usize {
            Ok(Self::DLLExport)
        } else {
            let error = error::ParserError::InvalidDLLStorageClassCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
