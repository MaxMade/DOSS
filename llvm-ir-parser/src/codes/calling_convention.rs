use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

/// Calling Convention Codes
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum CallingCollectionCode {
    /// C-Style Calling Convention.
    CCC = 0,
    /// Fast Calling Convention.
    FastCC = 8,
    /// Cold Calling Convention.
    ColdCC = 9,
    /// Webkit JavaScript Calling Convention.
    WebkitJsCC = 12,
    /// Any Reg Calling Convention.
    AnyRegCC = 13,
    /// Preserve Most Calling Convention
    PreserveMostCC = 14,
    /// Preserve All Calling Convention
    PreserveAllCC = 15,
    /// Swift Calling Convention
    SwiftCC = 16,
    /// Cxx Fast TLS Calling Convention.
    CxxFastTlsCC = 17,
    /// Tail Calling Convention.
    TailCC = 18,
    /// CF Guard Calling Convention.
    CfGuardCheckCC = 19,
    /// Swift Tail Calling Convention.
    SwiftTailCC = 20,
    /// x86 Standard Calling Convention.
    X86StdCallCC = 64,
    /// x86 Fast Calling Convention.
    X86FastCallCC = 65,
    /// ARM APCS Calling Convention.
    ArmApcsCC = 66,
    /// ARM AAPCS Calling Convention.
    ArmAapcsCC = 67,
    /// ARM AAPCS Vfp Calling Convention.
    ArmAapcsVfpCC = 68,
}

impl Display for CallingCollectionCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CallingCollectionCode::CCC => write!(f, "C Calling Convention"),
            CallingCollectionCode::FastCC => write!(f, "Fast Calling Convention"),
            CallingCollectionCode::ColdCC => write!(f, "Cold Calling Convention"),
            CallingCollectionCode::WebkitJsCC => write!(f, "Webkit JavaScript Calling Convention"),
            CallingCollectionCode::AnyRegCC => write!(f, "AnyReg Calling Convention"),
            CallingCollectionCode::PreserveMostCC => write!(f, "Preserve Most Calling Convention"),
            CallingCollectionCode::PreserveAllCC => write!(f, "Preserve All Calling Convention"),
            CallingCollectionCode::SwiftCC => write!(f, "Swift Calling Convention"),
            CallingCollectionCode::CxxFastTlsCC => write!(f, "Cxx Fast Tls Calling Convention"),
            CallingCollectionCode::TailCC => write!(f, "Tail Calling Convention"),
            CallingCollectionCode::CfGuardCheckCC => write!(f, "Cf Guard Check Calling Convention"),
            CallingCollectionCode::SwiftTailCC => write!(f, "Swift Tail Calling Convention"),
            CallingCollectionCode::X86StdCallCC => write!(f, "X86 Std Call Calling Convention"),
            CallingCollectionCode::X86FastCallCC => write!(f, "X86 Fast Call Calling Convention"),
            CallingCollectionCode::ArmApcsCC => write!(f, "Arm APCS Calling Convention"),
            CallingCollectionCode::ArmAapcsCC => write!(f, "Arm AAPCS Calling Convention"),
            CallingCollectionCode::ArmAapcsVfpCC => write!(f, "Arm AAPCS Vfp Calling Convention"),
        }
    }
}

impl TryFrom<usize> for CallingCollectionCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::CCC as usize {
            return Ok(Self::CCC);
        } else if value == Self::FastCC as usize {
            return Ok(Self::FastCC);
        } else if value == Self::ColdCC as usize {
            return Ok(Self::ColdCC);
        } else if value == Self::WebkitJsCC as usize {
            return Ok(Self::WebkitJsCC);
        } else if value == Self::AnyRegCC as usize {
            return Ok(Self::AnyRegCC);
        } else if value == Self::PreserveMostCC as usize {
            return Ok(Self::PreserveMostCC);
        } else if value == Self::PreserveAllCC as usize {
            return Ok(Self::PreserveAllCC);
        } else if value == Self::SwiftCC as usize {
            return Ok(Self::SwiftCC);
        } else if value == Self::CxxFastTlsCC as usize {
            return Ok(Self::CxxFastTlsCC);
        } else if value == Self::TailCC as usize {
            return Ok(Self::TailCC);
        } else if value == Self::CfGuardCheckCC as usize {
            return Ok(Self::CfGuardCheckCC);
        } else if value == Self::SwiftTailCC as usize {
            return Ok(Self::SwiftTailCC);
        } else if value == Self::X86StdCallCC as usize {
            return Ok(Self::X86StdCallCC);
        } else if value == Self::X86FastCallCC as usize {
            return Ok(Self::X86FastCallCC);
        } else if value == Self::ArmApcsCC as usize {
            return Ok(Self::ArmApcsCC);
        } else if value == Self::ArmAapcsCC as usize {
            return Ok(Self::ArmAapcsCC);
        } else if value == Self::ArmAapcsVfpCC as usize {
            return Ok(Self::ArmAapcsVfpCC);
        } else {
            let error = error::JitError::InvalidCallingConventionCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
