//! Operand representation used by interpreter.

use core::ffi::c_void;
use core::fmt::Display;

use llvm_ir_parser::bitcode::r#type::Type as LLVMType;
use llvm_ir_parser::bitcode::r#type::TypeRef as LLVMTypeRef;

use crate::jit::interpreter::interpreter::OperandID;

/// 8-bit integer Operand.
#[derive(Debug, Clone, Copy)]
pub struct Integer8(pub i8);

impl Display for Integer8 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:#04x}", self.0)
    }
}

/// 16-bit integer Operand.
#[derive(Debug, Clone, Copy)]
pub struct Integer16(pub i16);

impl Display for Integer16 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:#06x}", self.0)
    }
}

/// 32-bit integer Operand.
#[derive(Debug, Clone, Copy)]
pub struct Integer32(pub i32);

impl Display for Integer32 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:#010x}", self.0)
    }
}

/// 64-bit integer Operand.
#[derive(Debug, Clone, Copy)]
pub struct Integer64(pub i64);

impl Display for Integer64 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:#018x}", self.0)
    }
}

/// Pointer operand.
#[derive(Debug, Clone, Copy)]
pub struct Pointer(*mut c_void);

impl Display for Pointer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:p}", self.0)
    }
}

/// Operand representation used by interpreter.
#[derive(Debug, Clone)]
pub enum Operand {
    /// 8-bit integer Operand.
    Integer8(Integer8),

    /// 16-bit integer Operand.
    Integer16(Integer16),

    /// 32-bit integer Operand.
    Integer32(Integer32),

    /// 64-bit integer Operand.
    Integer64(Integer64),

    /// Pointer operand.
    Pointer(Pointer),

    /// Pointer to local operand.
    LocalPointer(OperandID),
}

impl Operand {
    /// Create [`Operand`] from raw integer `value`.
    pub fn from_raw(ty: LLVMTypeRef, value: u64) -> Self {
        match &*ty {
            LLVMType::Void => todo!(),
            LLVMType::Float => todo!(),
            LLVMType::Double => todo!(),
            LLVMType::Label => todo!(),
            LLVMType::Opaque { .. } => todo!(),
            LLVMType::Integer { width } if *width == 8 => Operand::Integer8(Integer8(value as _)),
            LLVMType::Integer { width } if *width == 16 => {
                Operand::Integer16(Integer16(value as _))
            }
            LLVMType::Integer { width } if *width == 32 => {
                Operand::Integer32(Integer32(value as _))
            }
            LLVMType::Integer { width } if *width == 64 => {
                Operand::Integer64(Integer64(value as _))
            }
            LLVMType::Pointer { .. } => Operand::Pointer(Pointer(value as _)),
            LLVMType::Array { .. } => todo!(),
            LLVMType::Metadata => todo!(),
            LLVMType::Struct { .. } => todo!(),
            LLVMType::Function { .. } => todo!(),
            LLVMType::OpaquePointer { .. } => Operand::Pointer(Pointer(value as _)),
            _ => panic!("Unexpected type: {}", ty),
        }
    }

    /// Get raw integer value from [`Operand`].
    pub fn to_raw(operand: Operand) -> u64 {
        match operand {
            Operand::Integer8(_) => todo!(),
            Operand::Integer16(_) => todo!(),
            Operand::Integer32(_) => todo!(),
            Operand::Integer64(_) => todo!(),
            Operand::Pointer(_) => todo!(),
            Operand::LocalPointer(_) => todo!(),
        }
    }

    /// Create `Operand` from raw integer `value`.
    pub fn zeroed(ty: LLVMTypeRef) -> Self {
        Self::from_raw(ty, 0)
    }
}

impl Display for Operand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Operand::Integer8(operand) => write!(f, "{}", operand),
            Operand::Integer16(operand) => write!(f, "{}", operand),
            Operand::Integer32(operand) => write!(f, "{}", operand),
            Operand::Integer64(operand) => write!(f, "{}", operand),
            Operand::Pointer(operand) => write!(f, "{}", operand),
            Operand::LocalPointer(operand) => write!(f, "{}", operand),
        }
    }
}
