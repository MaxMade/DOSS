use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub enum Linkage {
    External = 0,
    Weak = 1,
    Appending = 2,
    Internal = 3,
    LinkOnce = 4,
    DllImport = 5,
    DLLExport = 6,
    ExternWeak = 7,
    Common = 8,
    Private = 9,
    WeakOdr = 10,
    LinkonceOdr = 11,
    AvailableExternally = 12,
}

impl Display for Linkage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Linkage::External => write!(f, "External"),
            Linkage::Weak => write!(f, "Weak"),
            Linkage::Appending => write!(f, "Appending"),
            Linkage::Internal => write!(f, "Internal"),
            Linkage::LinkOnce => write!(f, "LinkOnce"),
            Linkage::DllImport => write!(f, "DllImport"),
            Linkage::DLLExport => write!(f, "DLLExport"),
            Linkage::ExternWeak => write!(f, "ExternWeak"),
            Linkage::Common => write!(f, "Common"),
            Linkage::Private => write!(f, "Private"),
            Linkage::WeakOdr => write!(f, "WeakOdr"),
            Linkage::LinkonceOdr => write!(f, "LinkonceOdr"),
            Linkage::AvailableExternally => write!(f, "AvailableExternally"),
        }
    }
}

impl TryFrom<usize> for Linkage {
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
            let error = error::JitError::InvalidVisibilityCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
