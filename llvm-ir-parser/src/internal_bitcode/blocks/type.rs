//! (Internal) LLVM Type Representation.

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use core::mem::align_of;
use core::mem::size_of;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// LLVM Type
///
/// Within the `TYPE_BLOCK`, each record (except from `Numentry`) will add an entry to the module
/// global type table. Each of those entries may be referenced by instructions, constants,
/// metadata, or other records in general.
///
/// # Note
/// While being specified by the LLVM IR format, the `StructName` Code will be internally handle as
/// a string instead of its own type abstraction.
///
/// See [TYPE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#type-block-contents).
#[derive(Debug)]
pub enum Type {
    /// Uninitialized type.
    ///
    /// The LLVM specification allows forward-references to (yet) non-existing types. Therefore,
    /// the parser will make use of this special type to resolve the actual target at some later
    /// point where all types are known.
    Uninitialized,

    /// The `NUMENTRY` record contains a single value which indicates the total number of type code entries in the type table of the module.
    /// Encoding: `[NUMENTRY, numentries]`.
    Numentry {
        /// Number of entries within type block.
        len: usize,
    },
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
        ty: TypeInternalRef,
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
        ty: TypeInternalRef,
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
        tys: Vec<TypeInternalRef>,
    },
    /// The `FUNCTION` record adds a function type to the type table.
    /// Encoding: `[FUNCTION, vararg, retty, ...paramty... ]`.
    Function {
        /// Variadic flag.
        variadic: bool,
        /// Type of return value.
        ret_ty: TypeInternalRef,
        /// Type of parameters.
        param_tys: Vec<TypeInternalRef>,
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
            Type::Uninitialized => {
                if let Type::Uninitialized = other {
                    return true;
                }
            }
            Type::Numentry { len } => {
                if let Type::Numentry { len: o_len } = other {
                    return len == o_len;
                }
            }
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
    /// # Panics
    /// The `size()` function will panic, if one of the following types is used:
    /// * `Type::__UNINITIALIZED`
    /// * `Type::Numentry`
    /// * `Type::Void`
    /// * `Type::Label`
    /// * `Type::Opaque`
    /// * `Type::Integer`, if its `width` is not `1`, `8`, `16`, `32` or `64`
    /// * `Type::Metadata`
    /// * `Type::Function`
    pub fn size(&self) -> usize {
        match self {
            Type::Uninitialized => panic!("Unable to determine size of '__UNINITIALIZED'!"),
            Type::Numentry { len: _ } => panic!("Unable to determine size of 'NUMENTRY'!"),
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
                _ => panic!("Unable to determine size of `integer` with {} bits", width),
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
    /// # Panics
    /// The `alignment()` function will panic, if one of the following types is used:
    /// * `Type::__UNINITIALIZED`
    /// * `Type::Numentry`
    /// * `Type::Void`
    /// * `Type::Label`
    /// * `Type::Opaque`
    /// * `Type::Integer`, if its `width` is not `1`, `8`, `16`, `32` or `64`
    /// * `Type::Metadata`
    /// * `Type::Function`
    pub fn alignment(&self) -> usize {
        match self {
            Type::Uninitialized => panic!("Unable to determine alignment of '__UNINITIALIZED'!"),
            Type::Numentry { len: _ } => panic!("Unable to determine alignment of 'NUMENTRY'!"),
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
                _ => panic!(
                    "Unable to determine alignment of `integer` with {} bits",
                    width
                ),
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
            Type::Uninitialized => None,
            Type::Numentry { len: _ } => None,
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
            Self::Uninitialized => write!(f, "UNINITIALIZED_TYPE"),
            Self::Numentry { len } => write!(f, "Numentry({})", len),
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

impl<'a> ProcessRecord<Type> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated records within `TYPE` block.
    ///
    /// Each parsed abbreviated type will be added to the internal type table.
    ///
    /// * `record`: Abbreviated record
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Type>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of module entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to parse code of module entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let code = match codes::type_code::TypeCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::type_code::TypeCode::Numentry => todo!("TODO: Impelement Numentry"),
            codes::type_code::TypeCode::Void => todo!("TODO: Implement Void"),
            codes::type_code::TypeCode::Float => todo!("TODO: Implement Float"),
            codes::type_code::TypeCode::Double => todo!("TODO: Implement Double"),
            codes::type_code::TypeCode::Label => todo!("TODO: Implement Label"),
            codes::type_code::TypeCode::Opaque => todo!("TODO: Implement Opaque"),
            codes::type_code::TypeCode::Integer => todo!("TODO: Implement Integer"),
            codes::type_code::TypeCode::Pointer => {
                /* Parse pointee type */
                let ty_idx = match record.values.get(1) {
                    Some(ty_idx) => ty_idx,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty_idx = match ty_idx {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty = self.get_or_create_type(&mut bitcode, ty_idx);

                /* Parse address space */
                let addr_space = match record.values.get(2) {
                    Some(addr_space) => addr_space,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read address space of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let addr_space = match addr_space {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let pointer = Type::Pointer { ty, addr_space };
                log::debug!("{}", pointer);

                let pointer = TypeInternalRef::new(pointer);
                self.add_type_definition(&mut bitcode, pointer);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Half => todo!("TODO: Implement Half"),
            codes::type_code::TypeCode::Array => {
                /* Parse len */
                let len = match record.values.get(1) {
                    Some(len) => len,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read array length of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let len = match len {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read array length of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse type */
                let ty_idx = match record.values.get(2) {
                    Some(ty_idx) => ty_idx,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read array type of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty_idx = match ty_idx {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read array type of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let ty = self.get_or_create_type(&mut bitcode, ty_idx);

                let array = Type::Array { len, ty };
                log::debug!("{}", array);

                let array = TypeInternalRef::new(array);
                self.add_type_definition(&mut bitcode, array);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Vector => todo!("TODO: Implement Vector"),
            codes::type_code::TypeCode::X86FP80 => todo!("TODO: Implement X86FP80"),
            codes::type_code::TypeCode::FP128 => todo!("TODO: Implement FP128"),
            codes::type_code::TypeCode::PPCFP128 => todo!("TODO: Implement PPCFP128"),
            codes::type_code::TypeCode::Metadata => {
                let metadata = Type::Metadata;
                log::debug!("{}", metadata);

                let metadata = TypeInternalRef::new(metadata);
                self.add_type_definition(&mut bitcode, metadata);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::X86MMX => todo!("TODO: Implement X86MMX"),
            codes::type_code::TypeCode::StructAnon => {
                /* Parse packed flag */
                let packed = match record.values.get(1) {
                    Some(packed) => packed,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read packed flag of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let packed = match packed {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value == 1,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read packed flag of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse member types */
                let tys = match record.values.get(2) {
                    Some(tys) => tys,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read struct member types of type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read struct member types of type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let mut member_types = Vec::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::LiteralOperand { value }
                        | record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            let ty = self.get_or_create_type(&mut bitcode, *value);

                            member_types.push(ty);
                        }

                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to read member type of type entry: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    }
                }

                let structure = Type::Struct {
                    name: None,
                    packed,
                    tys: member_types,
                };
                log::debug!("{}", structure);

                let structure = TypeInternalRef::new(structure);
                self.add_type_definition(&mut bitcode, structure);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::StructName => {
                /* Parse name */
                let tys = match record.values.get(1) {
                    Some(tys) => tys,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read name of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read name of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let mut name = String::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::Char6Operand { value } => {
                            name.push(*value);
                        }

                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to read name of type entry: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    }
                }

                self.current_name_struct_type = Some(name);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::StructNamed => {
                /* Parse packed flag */
                let packed = match record.values.get(1) {
                    Some(packed) => packed,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read packed flag of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let packed = match packed {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value == 1,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read packed flag of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse member types */
                let tys = match record.values.get(2) {
                    Some(tys) => tys,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read struct member types of type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read struct member types of type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let mut member_types = Vec::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::LiteralOperand { value }
                        | record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            let ty = self.get_or_create_type(&mut bitcode, *value);

                            member_types.push(ty);
                        }

                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to read member type of type entry: {}", error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    }
                }

                /* Try to get struct name */
                let name = self.current_name_struct_type.take();

                let structure = Type::Struct {
                    name,
                    packed,
                    tys: member_types,
                };
                log::debug!("{}", structure);

                let structure = TypeInternalRef::new(structure);
                self.add_type_definition(&mut bitcode, structure);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Function => {
                /* Parse variadic flag */
                let variadic = match record.values.get(1) {
                    Some(variadic) => variadic,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to read variadic flag of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let variadic = match variadic {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value == 1,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to read variadic flag of type entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse return/parameter types */
                let tys = match record.values.get(2) {
                    Some(tys) => tys,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read function return/parameter types of type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read function return/parameter types of type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Ensure existance of return type (at least) */
                if tys.len() == 0 {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read function return type of type entry: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }

                let mut ret_param_types = Vec::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::LiteralOperand { value }
                        | record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            let ty = self.get_or_create_type(&mut bitcode, *value);

                            ret_param_types.push(ty);
                        }

                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to read function return/parameter type of type entry: {}",
                                error
                            );
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    }
                }

                let function = Type::Function {
                    variadic,
                    ret_ty: ret_param_types[0].clone(),
                    param_tys: ret_param_types[1..].iter().cloned().collect(),
                };
                log::debug!("{}", function);

                let function = TypeInternalRef::new(function);
                self.add_type_definition(&mut bitcode, function);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Token => todo!("TODO: Implement Token"),
            codes::type_code::TypeCode::Bfloat => todo!("TODO: Implement Bfloat"),
            codes::type_code::TypeCode::X86AMX => todo!("TODO: Implement X86AMX"),
            codes::type_code::TypeCode::OpaquePointer => {
                /* Parse address space */
                let addr_space = match record.values.get(1) {
                    Some(addr_space) => addr_space,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read address space field of OpaquePointer for type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let addr_space = match addr_space {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read address space field of OpaquePointer for type entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let opaque_ptr = Type::OpaquePointer { addr_space };
                log::debug!("{}", opaque_ptr);

                let opaque_ptr = TypeInternalRef::new(opaque_ptr);
                self.add_type_definition(&mut bitcode, opaque_ptr);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
        }
    }

    /// Process unabbreviated records within `TYPE` block.
    ///
    /// Each parsed unabbreviated type will be added to the internal type table.
    ///
    /// * `record`: Unabbreviated record
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Type>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse record code */
        let code = match codes::type_code::TypeCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::type_code::TypeCode::Numentry => {
                let len = match record.operands.get(0) {
                    Some(len) => *len,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse len of type number of entries: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let numentry = Type::Numentry { len };
                log::debug!("{}", numentry);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Void => {
                let void = Type::Void;
                log::debug!("{}", void);

                let void = TypeInternalRef::new(void);
                self.add_type_definition(&mut bitcode, void);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Float => {
                let float = Type::Float;
                log::debug!("{}", float);

                let float = TypeInternalRef::new(float);
                self.add_type_definition(&mut bitcode, float);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Double => {
                let double = Type::Double;
                log::debug!("{}", double);

                let double = TypeInternalRef::new(double);
                self.add_type_definition(&mut bitcode, double);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Label => {
                let label = Type::Label;
                log::debug!("{}", label);

                let label = TypeInternalRef::new(label);
                self.add_type_definition(&mut bitcode, label);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Opaque => {
                /* Get StructName */
                let name = match self.current_name_struct_type.take() {
                    Some(name) => name,
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse name of opaque type: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let opaque = Type::Opaque { name };
                log::debug!("{}", opaque);

                let opaque = TypeInternalRef::new(opaque);
                self.add_type_definition(&mut bitcode, opaque);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Integer => {
                let width = match record.operands.get(0) {
                    Some(width) => *width,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse integer type: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let integer = Type::Integer { width };
                log::debug!("{}", integer);

                let integer = TypeInternalRef::new(integer);
                self.add_type_definition(&mut bitcode, integer);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Pointer => todo!("TODO: Implement Pointer"),
            codes::type_code::TypeCode::Half => todo!("TODO: Implement Half"),
            codes::type_code::TypeCode::Array => todo!("TODO: Implement Array"),
            codes::type_code::TypeCode::Vector => todo!("TODO: Implement Vector"),
            codes::type_code::TypeCode::X86FP80 => todo!("TODO: Implement X86FP80"),
            codes::type_code::TypeCode::FP128 => todo!("TODO: Implement FP128"),
            codes::type_code::TypeCode::PPCFP128 => todo!("TODO: Implement PPCFP128"),
            codes::type_code::TypeCode::Metadata => {
                let metadata = Type::Metadata;
                log::debug!("{}", metadata);

                let metadata = TypeInternalRef::new(metadata);
                self.add_type_definition(&mut bitcode, metadata);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::X86MMX => todo!("TODO: Implement X86MMX"),
            codes::type_code::TypeCode::StructAnon => todo!("TODO: Implement StructAnon"),
            codes::type_code::TypeCode::StructName => {
                let mut name = String::new();
                for operand in record.operands.iter() {
                    let character = char::try_from(u32::try_from(*operand).unwrap()).unwrap();
                    name.push(character);
                }
                self.current_name_struct_type = Some(name);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::StructNamed => todo!("TODO: Implement StructNamed"),
            codes::type_code::TypeCode::Function => todo!("TODO: Implement Function"),
            codes::type_code::TypeCode::Token => todo!("TODO: Implement Token"),
            codes::type_code::TypeCode::Bfloat => todo!("TODO: Implement Bfloat"),
            codes::type_code::TypeCode::X86AMX => todo!("TODO: Implement X86AMX"),
            codes::type_code::TypeCode::OpaquePointer => todo!("TODO: Implement OpaquePointer"),
        }
    }
}

/// Shared (mutable) type reference.
pub type TypeInternalRef = reference::InternalReference<Type>;

/// Return type of LLVM IR object.
pub trait InternalTyped {
    /// Return the type of a LLVM IR object.
    fn typed(&self) -> TypeInternalRef;
}

impl<'a> bitcode_reader::BitcodeReader<'a> {
    pub(crate) fn get_type(&mut self, bitcode: &Bitcode, idx: usize) -> Option<TypeInternalRef> {
        return bitcode.types.get(idx).cloned();
    }

    pub(crate) fn get_or_create_type(
        &mut self,
        bitcode: &mut Bitcode,
        idx: usize,
    ) -> TypeInternalRef {
        // In case of a forward reference, create default value entry
        while idx >= bitcode.types.len() {
            bitcode
                .types
                .push(TypeInternalRef::new(Type::Uninitialized));
        }

        return bitcode.types[idx].clone();
    }

    pub(crate) fn add_type_definition(&mut self, bitcode: &mut Bitcode, ty: TypeInternalRef) {
        // Add new default entry (if necessary)
        while self.current_type_idx >= bitcode.types.len() {
            bitcode
                .types
                .push(TypeInternalRef::new(Type::Uninitialized));
        }

        // Update entry
        *bitcode.types[self.current_type_idx].as_mut() =
            reference::InternalReference::try_unwrap(ty).unwrap();

        // Increment type index
        self.current_type_idx += 1;
    }
}
