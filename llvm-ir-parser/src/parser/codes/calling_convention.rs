//! Calling Convention Codes

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Calling Convention Codes
///
/// Each LLVM function, `call`/`invokes` instruction can all have an *optional* calling convention specifier. The calling convention of any pair of dynamic caller/callee must match, otherwise the behaviour of the program is undefined.
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record) and [Calling Conventions](https://llvm.org/docs/LangRef.html#calling-conventions).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum CallingConventionCode {
    /// C-Style calling convention.
    CCC = 0,
    /// Fast calling convention.
    FastCC = 8,
    /// Cold calling convention.
    ColdCC = 9,
    /// Webkit JavaScript calling convention.
    WebkitJsCC = 12,
    /// Dynamic calling convention for code patching.
    AnyRegCC = 13,
    /// *PreserveMost* calling convention.
    PreserveMostCC = 14,
    /// *PreserveAll* calling convention
    PreserveAllCC = 15,
    /// Swift calling convention
    SwiftCC = 16,
    /// Cxx fast TLS calling convention.
    CxxFastTlsCC = 17,
    /// Tail calling convention.
    TailCC = 18,
    /// Windows control clow guard calling convention.
    CfGuardCheckCC = 19,
    /// Swift tail calling convention.
    SwiftTailCC = 20,
    /// x86 standard calling convention.
    X86StdCallCC = 64,
    /// x86 fast calling convention.
    X86FastCallCC = 65,
    /// ARM APCS calling convention.
    ArmApcsCC = 66,
    /// ARM AAPCS calling convention.
    ArmAapcsCC = 67,
    /// ARM AAPCS Vfp calling convention.
    ArmAapcsVfpCC = 68,
}

impl Display for CallingConventionCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CallingConventionCode::CCC => write!(f, "C Calling Convention"),
            CallingConventionCode::FastCC => write!(f, "Fast Calling Convention"),
            CallingConventionCode::ColdCC => write!(f, "Cold Calling Convention"),
            CallingConventionCode::WebkitJsCC => write!(f, "Webkit JavaScript Calling Convention"),
            CallingConventionCode::AnyRegCC => write!(f, "AnyReg Calling Convention"),
            CallingConventionCode::PreserveMostCC => write!(f, "PreserveMost Calling Convention"),
            CallingConventionCode::PreserveAllCC => write!(f, "PreserveAll Calling Convention"),
            CallingConventionCode::SwiftCC => write!(f, "Swift Calling Convention"),
            CallingConventionCode::CxxFastTlsCC => write!(f, "Cxx Fast Tls Calling Convention"),
            CallingConventionCode::TailCC => write!(f, "Tail Calling Convention"),
            CallingConventionCode::CfGuardCheckCC => write!(f, "CF Guard Check Calling Convention"),
            CallingConventionCode::SwiftTailCC => write!(f, "Swift Tail Calling Convention"),
            CallingConventionCode::X86StdCallCC => {
                write!(f, "X86 Standard Call Calling Convention")
            }
            CallingConventionCode::X86FastCallCC => write!(f, "X86 Fast Call Calling Convention"),
            CallingConventionCode::ArmApcsCC => write!(f, "Arm APCS Calling Convention"),
            CallingConventionCode::ArmAapcsCC => write!(f, "Arm AAPCS Calling Convention"),
            CallingConventionCode::ArmAapcsVfpCC => write!(f, "Arm AAPCS Vfp Calling Convention"),
        }
    }
}

impl TryFrom<usize> for CallingConventionCode {
    type Error = error::ParserError;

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
            let error = error::ParserError::InvalidCallingConventionCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
