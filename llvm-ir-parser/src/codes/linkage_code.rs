use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum LinkageCode {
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

impl Display for LinkageCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinkageCode::External => write!(f, "external"),
            LinkageCode::Weak => write!(f, "weak"),
            LinkageCode::Appending => write!(f, "appending"),
            LinkageCode::Internal => write!(f, "internal"),
            LinkageCode::LinkOnce => write!(f, "link_once"),
            LinkageCode::DllImport => write!(f, "dll_import"),
            LinkageCode::DLLExport => write!(f, "dll_export"),
            LinkageCode::ExternWeak => write!(f, "extern_weak"),
            LinkageCode::Common => write!(f, "common"),
            LinkageCode::Private => write!(f, "private"),
            LinkageCode::WeakOdr => write!(f, "weak_odr"),
            LinkageCode::LinkonceOdr => write!(f, "link_onc_eodr"),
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
