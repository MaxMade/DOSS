//! LLVM Type Representation.

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Display;

use core::mem::align_of;
use core::mem::size_of;

use crate::bitcode::reference;

/// LLVM Type
#[derive(Debug)]
pub enum Type {
    /// The `VOID` record adds a void type to the type table.
    /// Encoding: `[VOID]`.
    Void,
    /// The `FLOAT` record adds a float (32-bit floating point) type to the type table.
    /// Encoding: `[FLOAT]`.
    Float,
    /// The `DOUBLE` record adds a double (64-bit floating point) type to the type table.
    /// Encoding: `[DOUBLE]`.
    Double,
    /// The LABEL record adds a label type to the type table.
    /// Encoding: `[LABEL]`.
    Label,
    /// Opaque type.
    Opaque {
        /// Name of opaque type.
        name: String,
    },
    /// The `INTEGER` record adds an integer type to the type table.
    /// Encoding: `[INTEGER, width]`.
    Integer {
        /// Integer width in bits.
        width: usize,
    },
    /// The `POINTER` record adds a pointer type to the type table.
    /// Encoding: `[POINTER, pointee type, address space]`.
    Pointer {
        /// Referenced type.
        ty: TypeRef,
        /// Referenced address space (defaults to `0`).
        addr_space: usize,
    },
    // Half,
    /// The `ARRAY` record adds an array type to the type table.
    /// Encoding: `[ARRAY, numelts, eltty]`.
    Array {
        /// Array length.
        len: usize,
        /// Element type.
        ty: TypeRef,
    },
    // Vector {
    //     len: usize,
    //     ty: TypeRef,
    // },
    // X86FP80,
    // FP128,
    // PPCFP128,
    /// The METADATA record adds a metadata type to the type table.
    /// Encoding: `[METADATA]`.
    Metadata,
    // X86MMX,
    /// The `STRUCT_ANON` record adds a literal struct type to the type table.
    /// The `STRUCT_NAMED` record adds an identified struct type to the type table, with a
    /// name defined by a previously encountered STRUCT_NAME record.
    /// Encoding: `[STRUCT_ANON, ispacked, ...eltty...]` or `[STRUCT_NAMED, ispacked, ...eltty...]`.
    Struct {
        /// (Optional) struct name.
        name: Option<String>,
        /// Packed flag.
        packed: bool,
        /// List of embedded types.
        tys: Vec<TypeRef>,
    },
    /// The `FUNCTION` record adds a function type to the type table.
    /// Encoding: `[FUNCTION, vararg, retty, ...paramty... ]`.
    Function {
        /// Variadic flag.
        variadic: bool,
        /// Type of return value.
        ret_ty: TypeRef,
        /// Type of parameters.
        param_tys: Vec<TypeRef>,
    },
    // Token,
    // Bfloat,
    // X86AMX,
    /// Opaque pointer.
    OpaquePointer {
        /// Referenced address space (defaults to `0`).
        addr_space: usize,
    },
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        match self {
            Type::Void => {
                if let Type::Void = other {
                    return true;
                }
            }
            Type::Float => {
                if let Type::Float = other {
                    return true;
                }
            }
            Type::Double => {
                if let Type::Double = other {
                    return true;
                }
            }
            Type::Label => {
                if let Type::Label = other {
                    return true;
                }
            }
            Type::Opaque { name } => {
                if let Type::Opaque { name: o_name } = other {
                    return name == o_name;
                }
            }
            Type::Integer { width } => {
                if let Type::Integer { width: o_width } = other {
                    return width == o_width;
                }
            }
            Type::Pointer { ty, addr_space } => {
                if let Type::Pointer {
                    ty: o_ty,
                    addr_space: o_addr_space,
                } = other
                {
                    return (ty == o_ty) && (addr_space == o_addr_space);
                }

                if let Type::OpaquePointer {
                    addr_space: o_addr_space,
                } = other
                {
                    return addr_space == o_addr_space;
                }

                if let Type::Function { .. } = other {
                    return &*ty.as_ref() == other;
                }
            }
            Type::Array { len, ty } => {
                if let Type::Array {
                    len: o_len,
                    ty: o_ty,
                } = other
                {
                    return (len == o_len) && (ty == o_ty);
                }
            }
            Type::Metadata => {
                if let Type::Metadata = other {
                    return true;
                }
            }
            Type::Struct { name, packed, tys } => {
                if let Type::Struct {
                    name: o_name,
                    packed: o_packed,
                    tys: o_tys,
                } = other
                {
                    return (name == o_name) && (packed == o_packed) && (tys == o_tys);
                }
            }
            Type::Function {
                variadic,
                ret_ty,
                param_tys,
            } => {
                if let Type::Function {
                    variadic: o_variadic,
                    ret_ty: o_ret_ty,
                    param_tys: o_param_tys,
                } = other
                {
                    return (variadic == o_variadic)
                        && (ret_ty == o_ret_ty)
                        && (param_tys == o_param_tys);
                }

                if let Type::Pointer {
                    ty: o_ty,
                    addr_space: _,
                } = other
                {
                    return self == &*o_ty.as_ref();
                }

                if let Type::OpaquePointer { addr_space: _ } = other {
                    return true;
                }
            }
            Type::OpaquePointer { addr_space } => {
                if let Type::Pointer {
                    ty: _,
                    addr_space: o_addr_space,
                } = other
                {
                    return addr_space == o_addr_space;
                }

                if let Type::OpaquePointer {
                    addr_space: o_addr_space,
                } = other
                {
                    return addr_space == o_addr_space;
                }

                if let Type::Function { .. } = other {
                    return true;
                }
            }
        }

        return false;
    }
}

impl Eq for Type {}

impl Type {
    /// Determine size of type in memory.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::r#type::Type;
    /// let ty = Type::Integer{ width: 32 };
    /// assert!(ty.size() == 4);
    /// ```
    ///
    /// # Panics
    /// The `size()` function will panic, if one of the following types is used:
    /// * `Type::__UNINITIALIZED`
    /// * `Type::Numentry`
    /// * `Type::Void`
    /// * `Type::Label`
    /// * `Type::Opaque`
    /// * `Type::Metadata`
    /// * `Type::Function`
    pub fn size(&self) -> usize {
        match self {
            Type::Void => panic!("Unable to determine size of 'void' type"),
            Type::Float => size_of::<f32>(),
            Type::Double => size_of::<f64>(),
            Type::Label => panic!("Unable to determine size of 'LABEL'"),
            Type::Opaque { name: _ } => panic!("Unable to determine size of 'OPAQUE'"),
            Type::Integer { width } => match width {
                1 => size_of::<bool>(),
                8 => size_of::<i8>(),
                16 => size_of::<i16>(),
                32 => size_of::<i32>(),
                64 => size_of::<i64>(),
                x => {
                    let size = x.next_power_of_two().checked_shr(3).unwrap_or(1);
                    log::warn!("Rounded size of '{}': {}", self, size);
                    size
                }
            },
            Type::Pointer {
                ty: _,
                addr_space: _,
            } => size_of::<*mut u8>(),
            Type::Array { len, ty } => len * ty.as_ref().size(),
            Type::Metadata => panic!("Unable to determine size of 'Metadata'"),
            Type::Struct {
                name: _,
                packed,
                tys,
            } => {
                if *packed {
                    let mut size = 0;
                    for ty in tys {
                        size += ty.as_ref().size();
                    }

                    return size;
                } else {
                    let mut size = 0;
                    for ty in tys.iter() {
                        /* Align next member */
                        let reminder = size % ty.as_ref().alignment();
                        if reminder != 0 {
                            size += ty.as_ref().alignment() - reminder;
                        }

                        /* Add size of member */
                        size += ty.as_ref().size();
                    }

                    // XXX: According to section 6.7.2.1 of C99 standard, "[t]here may be unnamed
                    // padding at the end of a structure or union". Clang/LLVM (version 18.1.8)
                    // seems to pad structs the required alignment of the first member.
                    if let Some(ty) = tys.first() {
                        let alignment = ty.alignment();
                        let reminder = size % alignment;
                        if reminder != 0 {
                            size += alignment - reminder;
                        }
                    }

                    return size;
                }
            }
            Type::Function {
                variadic: _,
                ret_ty: _,
                param_tys: _,
            } => panic!("Unable to determine size of 'FUNCTION'"),
            Type::OpaquePointer { addr_space: _ } => size_of::<*mut u8>(),
        }
    }

    /// Determine alignment of type in memory.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::r#type::Type;
    /// let ty = Type::Integer{ width: 8 };
    /// assert!(ty.size() == 1);
    /// ```
    ///
    /// # Panics
    /// The `alignment()` function will panic, if one of the following types is used:
    /// * `Type::__UNINITIALIZED`
    /// * `Type::Numentry`
    /// * `Type::Void`
    /// * `Type::Label`
    /// * `Type::Opaque`
    /// * `Type::Metadata`
    /// * `Type::Function`
    pub fn alignment(&self) -> usize {
        match self {
            Type::Void => panic!("Unable to determine alignment of 'void' type"),
            Type::Float => align_of::<f32>(),
            Type::Double => align_of::<f64>(),
            Type::Label => panic!("Unable to determine alignment of 'LABEL'"),
            Type::Opaque { name: _ } => panic!("Unable to determine alignment of 'OPAQUE'"),
            Type::Integer { width } => match width {
                1 => align_of::<bool>(),
                8 => align_of::<i8>(),
                16 => align_of::<i16>(),
                32 => align_of::<i32>(),
                64 => align_of::<i64>(),
                x => {
                    let size = x.next_power_of_two().checked_shr(3).unwrap_or(1);
                    log::warn!("Rounded alignment of '{}': {}", self, size);
                    size
                }
            },
            Type::Pointer {
                ty: _,
                addr_space: _,
            } => align_of::<*mut u8>(),
            Type::Array { len: _, ty } => ty.as_ref().alignment(),
            Type::Metadata => panic!("Unable to determine alignment of 'Metadata'"),
            Type::Struct {
                name: _,
                packed: _,
                tys,
            } => {
                /* Alignment of struct is equal to alignment of largest member */
                let mut alignment = 1;
                for ty in tys.iter() {
                    let ty_alignment = ty.as_ref().alignment();
                    if ty_alignment > alignment {
                        alignment = ty_alignment;
                    }
                }
                alignment
            }
            Type::Function {
                variadic: _,
                ret_ty: _,
                param_tys: _,
            } => panic!("Unable to determine alignment of 'FUNCTION'"),
            Type::OpaquePointer { addr_space: _ } => align_of::<*mut u8>(),
        }
    }

    /// Get offset of n-th member.
    ///
    /// * `mem_idx`: 0-based member index.
    pub fn offset_of(&self, mem_idx: usize) -> Option<usize> {
        match self {
            Type::Void => None,
            Type::Float => None,
            Type::Double => None,
            Type::Label => None,
            Type::Opaque { name: _ } => None,
            Type::Integer { width: _ } => None,
            Type::Pointer { ty, addr_space: _ } => {
                return Some(ty.as_ref().size() * mem_idx);
            }
            Type::Array { len, ty } => {
                if mem_idx >= *len {
                    return None;
                }

                return Some(ty.as_ref().size() * mem_idx);
            }
            Type::Metadata => None,
            Type::Struct {
                name: _,
                packed,
                tys,
            } => {
                if mem_idx >= tys.len() {
                    return None;
                }

                if *packed {
                    let mut offset = 0usize;
                    for ty in &tys[0..mem_idx] {
                        offset += ty.as_ref().size();
                    }
                    return Some(offset);
                } else {
                    let mut offset = 0usize;
                    for (i, ty) in tys[0..=mem_idx].iter().enumerate() {
                        let size = ty.as_ref().size();
                        let alignment = ty.as_ref().alignment();

                        let reminder = offset % alignment;
                        if reminder != 0 {
                            offset += alignment - reminder;
                        }

                        if i != mem_idx {
                            offset += size;
                        }
                    }
                    return Some(offset);
                }
            }
            Type::Function {
                variadic: _,
                ret_ty: _,
                param_tys: _,
            } => None,
            Type::OpaquePointer { addr_space: _ } => None,
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Void => write!(f, "void"),
            Self::Float => write!(f, "float"),
            Self::Double => write!(f, "double"),
            Self::Label => write!(f, "label"),
            Self::Opaque { name } => write!(f, "%{}", name),
            // Self::Opaque { name } => write!(f, "{}", name),
            Self::Integer { width } => write!(f, "i{}", width),
            Self::Pointer { ty, .. } => write!(f, "{}*", ty),
            // Self::Half => write!(f, "half"),
            Self::Array { len, ty } => write!(f, "[{} x {}]", len, ty),
            // Self::Vector { len, ty } => write!(f, "{}[{}]", ty, len),
            // Self::X86FP80 => write!(f, "x86_fp80"),
            // Self::FP128 => write!(f, "fp128"),
            // Self::PPCFP128 => write!(f, "ppc_fp128"),
            Self::Metadata => write!(f, "metadata"),
            // Self::X86MMX => write!(f, "x86_mmx"),
            Self::Struct {
                name,
                packed: _,
                tys,
            } => match name {
                Some(name) => {
                    write!(f, "%{}", name)
                }
                None => {
                    write!(f, "{{")?;
                    let tys_len = tys.len();
                    for (i, ty) in tys.iter().enumerate() {
                        write!(f, "{}", ty)?;
                        if i < tys_len - 1 {
                            write!(f, ", ")?;
                        }
                    }
                    write!(f, "}}")
                }
            },
            Self::Function {
                variadic,
                ret_ty,
                param_tys,
            } => {
                let param_tys: Vec<String> = param_tys.iter().map(|e| e.to_string()).collect();
                if *variadic && param_tys.len() == 0 {
                    write!(f, "{} (...)", ret_ty)
                } else if *variadic && param_tys.len() != 0 {
                    write!(f, "{} (", ret_ty)?;
                    for param_ty in param_tys.iter() {
                        write!(f, "{}, ", param_ty)?;
                    }
                    write!(f, "...)")
                } else {
                    let param_tys_len = param_tys.len();
                    write!(f, "{} (", ret_ty)?;
                    for (i, param_ty) in param_tys.iter().enumerate() {
                        write!(f, "{}", param_ty)?;
                        if i < param_tys_len - 1 {
                            write!(f, ", ")?;
                        }
                    }
                    write!(f, ")")
                }
            }
            // Self::Token => write!(f, "token"),
            // Self::Bfloat => write!(f, "bfloat"),
            // Self::X86AMX => write!(f, "x86_amx"),
            Type::OpaquePointer { addr_space: _ } => write!(f, "ptr"),
        }
    }
}

/// Shared type reference.
pub type TypeRef = reference::Reference<Type>;

/// Return type of LLVM IR object.
pub trait Typed {
    /// Return the type of a LLVM IR object.
    fn typed(&self) -> TypeRef;
}
