use std::convert::TryFrom;
use std::fmt::Display;
use std::marker::PhantomData;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::bitcode;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::codes;
use crate::error;

#[derive(Debug, PartialEq, Eq)]
pub enum Type {
    Numentry {
        len: usize,
    },
    Void,
    Float,
    Double,
    Label,
    // Opaque {
    //     name: String,
    // },
    Integer {
        width: usize,
    },
    Pointer {
        ty: TypeRef,
        addr_space: usize,
    },
    // Half,
    Array {
        len: usize,
        ty: TypeRef,
    },
    // Vector {
    //     len: usize,
    //     ty: TypeRef,
    // },
    // X86FP80,
    // FP128,
    // PPCFP128,
    Metadata,
    // X86MMX,
    Struct {
        name: Option<String>,
        packed: bool,
        tys: Vec<TypeRef>,
    },
    Function {
        variadic: bool,
        ret_ty: TypeRef,
        param_tys: Vec<TypeRef>,
    },
    // Token,
    // Bfloat,
    // X86AMX,
    // OpaquePointer {
    //     name: String,
    //     addr_space: usize,
    // },
    StructName {
        name: String,
    },
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Numentry { len } => write!(f, "Numentry({})", len),
            Self::Void => write!(f, "void"),
            Self::Float => write!(f, "float"),
            Self::Double => write!(f, "double"),
            Self::Label => write!(f, "label"),
            // Self::Opaque { name } => write!(f, "{}", name),
            Self::Integer { width } => write!(f, "i{}", width),
            Self::Pointer { ty, .. } => write!(f, "{}*", ty),
            // Self::Half => write!(f, "half"),
            Self::Array { len, ty } => write!(f, "{}[{}]", ty, len),
            // Self::Vector { len, ty } => write!(f, "{}[{}]", ty, len),
            // Self::X86FP80 => write!(f, "x86_fp80"),
            // Self::FP128 => write!(f, "fp128"),
            // Self::PPCFP128 => write!(f, "ppc_fp128"),
            Self::Metadata => write!(f, "metadata"),
            // Self::X86MMX => write!(f, "x86_mmx"),
            Self::Struct { name, packed, tys } => {
                let tys: Vec<String> = tys.iter().map(|e| e.to_string()).collect();
                if *packed {
                    write!(
                        f,
                        "{}{{{}}} __attribute__((__packed__))",
                        name.as_ref().unwrap_or(&String::new()),
                        tys.join("; ")
                    )
                } else {
                    write!(
                        f,
                        "{}{{{}}}",
                        name.as_ref().unwrap_or(&String::new()),
                        tys.join("; ")
                    )
                }
            }
            Self::Function {
                variadic,
                ret_ty,
                param_tys,
            } => {
                let param_tys: Vec<String> = param_tys.iter().map(|e| e.to_string()).collect();
                if *variadic {
                    write!(f, "{} (*)({}, ...)", ret_ty, param_tys.join(", "))
                } else {
                    write!(f, "{} (*)({})", ret_ty, param_tys.join(", "))
                }
            }
            // Self::Token => write!(f, "token"),
            // Self::Bfloat => write!(f, "bfloat"),
            // Self::X86AMX => write!(f, "x86_amx"),
            // Self::OpaquePointer { name, .. } => write!(f, "{}*", name),
            Self::StructName { name } => write!(f, "StructName({})", name),
        }
    }
}

impl ProcessRecord<Type> for bitcode::Bitcode {
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Type>, error::JitError> {
        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of module entry: {}", error);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to parse code of module entry: {}", error);
                return Err(error);
            }
        };
        let code = match codes::type_code::TypeCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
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
                let ty = match record.values.get(1) {
                    Some(ty) => ty,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match ty {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match self.types.get(ty) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        return Err(error);
                    }
                };

                /* Parse address space */
                let addr_space = match record.values.get(2) {
                    Some(addr_space) => addr_space,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read address space of type entry: {}", error);
                        return Err(error);
                    }
                };

                let addr_space = match addr_space {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    _ => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to read pointer type of type entry: {}", error);
                        return Err(error);
                    }
                };

                let pointer = Type::Pointer { ty, addr_space };
                log::info!("{}", pointer);

                let pointer = TypeRef::new(pointer);
                self.types.push(pointer);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Half => todo!("TODO: Implement Half"),
            codes::type_code::TypeCode::Array => {
                /* Parse len */
                let len = match record.values.get(1) {
                    Some(len) => len,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read array length of type entry: {}", error);
                        return Err(error);
                    }
                };

                let len = match len {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read array length of type entry: {}", error);
                        return Err(error);
                    }
                };

                /* Parse type */
                let ty_idx = match record.values.get(2) {
                    Some(ty_idx) => ty_idx,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read array type of type entry: {}", error);
                        return Err(error);
                    }
                };

                let ty_idx = match ty_idx {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                    | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read array type of type entry: {}", error);
                        return Err(error);
                    }
                };

                let ty = match self.types.get(ty_idx) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::JitError::UnknownType;
                        log::error!("Unable to read array type of type entry: {}", error);
                        return Err(error);
                    }
                };

                let array = Type::Array { len, ty };
                log::info!("{}", array);

                let array = TypeRef::new(array);
                self.types.push(array);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Vector => todo!("TODO: Implement Vector"),
            codes::type_code::TypeCode::X86FP80 => todo!("TODO: Implement X86FP80"),
            codes::type_code::TypeCode::FP128 => todo!("TODO: Implement FP128"),
            codes::type_code::TypeCode::PPCFP128 => todo!("TODO: Implement PPCFP128"),
            codes::type_code::TypeCode::Metadata => {
                let metadata = Type::Metadata;
                log::info!("{}", metadata);

                let metadata = TypeRef::new(metadata);
                self.types.push(metadata);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::X86MMX => todo!("TODO: Implement X86MMX"),
            codes::type_code::TypeCode::StructAnon => todo!("TODO: Implement StructAnon"),
            codes::type_code::TypeCode::StructName => {
                /* Prase name */
                let tys = match record.values.get(1) {
                    Some(tys) => tys,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read name of type entry: {}", error);
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read name of type entry: {}", error);
                        return Err(error);
                    }
                };

                let mut name = String::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::Char6Operand { value } => {
                            if *value != '.' {
                                name.push(*value);
                            } else {
                                name.push(' ');
                            }
                        }

                        _ => {
                            let error = error::JitError::InvalidRecordOperandType;
                            log::error!("Unable to read name of type entry: {}", error);
                            return Err(error);
                        }
                    }
                }

                let struct_name = Type::StructName { name };
                log::info!("{}", struct_name);

                let struct_name = TypeRef::new(struct_name);
                self.types.push(struct_name);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::StructNamed => {
                /* Parse packed flag */
                let packed = match record.values.get(1) {
                    Some(packed) => packed,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read packed flag of type entry: {}", error);
                        return Err(error);
                    }
                };

                let packed = match packed {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value == 1,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read packed flag of type entry: {}", error);
                        return Err(error);
                    }
                };

                /* Prase member types */
                let tys = match record.values.get(2) {
                    Some(tys) => tys,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read struct member types of type entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read struct member types of type entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let mut member_types = Vec::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::LiteralOperand { value }
                        | record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            let ty = match self.types.get(*value) {
                                Some(ty) => ty.clone(),
                                None => {
                                    let error = error::JitError::UnknownType;
                                    log::error!(
                                        "Unable to read member type of type entry: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            };

                            member_types.push(ty);
                        }

                        _ => {
                            let error = error::JitError::InvalidRecordOperandType;
                            log::error!("Unable to read member type of type entry: {}", error);
                            return Err(error);
                        }
                    }
                }

                /* Try to get struct name */
                let name = self.types.last().map_or(None, |ty| match ty.deref() {
                    Type::StructName { name } => Some(name.clone()),
                    _ => None,
                });

                /* XXX: May remove StructName afterwards */
                if let Some(ty) = self.types.last() {
                    match ty.as_ref() {
                        ty::Type::StructName { .. } => {
                            self.types.pop();
                        }
                        _ => { /* Nothing to do here */ }
                    }
                }

                let structure = Type::Struct {
                    name,
                    packed,
                    tys: member_types,
                };
                log::info!("{}", structure);

                let structure = TypeRef::new(structure);
                self.types.push(structure);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Function => {
                /* Parse variadic flag */
                let variadic = match record.values.get(1) {
                    Some(variadic) => variadic,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to read variadic flag of type entry: {}", error);
                        return Err(error);
                    }
                };

                let variadic = match variadic {
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value == 1,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!("Unable to read variadic flag of type entry: {}", error);
                        return Err(error);
                    }
                };

                /* Prase return/parameter types */
                let tys = match record.values.get(2) {
                    Some(tys) => tys,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to read function return/parameter types of type entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                let tys = match tys {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => values,
                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read function return/parameter types of type entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                /* Ensure existance of return type (at least) */
                if tys.len() == 0 {
                    let error = error::JitError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to read function return type of type entry: {}",
                        error
                    );
                    return Err(error);
                }

                let mut ret_param_types = Vec::new();
                for ty in tys.iter() {
                    match ty {
                        record::AbbreviatedRecordOperand::LiteralOperand { value }
                        | record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                        | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                            let ty = match self.types.get(*value) {
                                Some(ty) => ty.clone(),
                                None => {
                                    let error = error::JitError::UnknownType;
                                    log::error!(
                                        "Unable to read pointer type of type entry: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            };

                            ret_param_types.push(ty);
                        }

                        _ => {
                            let error = error::JitError::InvalidRecordOperandType;
                            log::error!(
                                "Unable to read function return/parameter type of type entry: {}",
                                error
                            );
                            return Err(error);
                        }
                    }
                }

                let function = Type::Function {
                    variadic,
                    ret_ty: ret_param_types[0].clone(),
                    param_tys: ret_param_types[1..].iter().cloned().collect(),
                };
                log::info!("{}", function);

                let function = TypeRef::new(function);
                self.types.push(function);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Token => todo!("TODO: Implement Token"),
            codes::type_code::TypeCode::Bfloat => todo!("TODO: Implement Bfloat"),
            codes::type_code::TypeCode::X86AMX => todo!("TODO: Implement X86AMX"),
            codes::type_code::TypeCode::OpaquePointer => todo!("TODO: Implement OpaquePointer"),
        }
    }

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Type>, error::JitError> {
        /* Parse record code */
        let code = match codes::type_code::TypeCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of module entry: {}", error);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::type_code::TypeCode::Numentry => {
                let len = match record.operands.get(0) {
                    Some(len) => *len,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse len of type number of entries: {}", error);
                        return Err(error);
                    }
                };

                let numentry = Type::Numentry { len };
                log::info!("{}", numentry);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Void => {
                let void = Type::Void;
                log::info!("{}", void);

                let void = TypeRef::new(void);
                self.types.push(void);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Float => {
                let float = Type::Float;
                log::info!("{}", float);

                let float = TypeRef::new(float);
                self.types.push(float);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Double => {
                let double = Type::Double;
                log::info!("{}", double);

                let double = TypeRef::new(double);
                self.types.push(double);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Label => {
                let label = Type::Label;
                log::info!("{}", label);

                let label = TypeRef::new(label);
                self.types.push(label);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::Opaque => todo!("TODO: Implement Opaque"),
            codes::type_code::TypeCode::Integer => {
                let width = match record.operands.get(0) {
                    Some(width) => *width,
                    None => {
                        let error = error::JitError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse integer type: {}", error);
                        return Err(error);
                    }
                };

                let integer = Type::Integer { width };
                log::info!("{}", integer);

                let integer = TypeRef::new(integer);
                self.types.push(integer);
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
                log::info!("{}", metadata);

                let metadata = TypeRef::new(metadata);
                self.types.push(metadata);
                return Ok(PhantomData::default());
            }
            codes::type_code::TypeCode::X86MMX => todo!("TODO: Implement X86MMX"),
            codes::type_code::TypeCode::StructAnon => todo!("TODO: Implement StructAnon"),
            codes::type_code::TypeCode::StructName => todo!("TODO: Implement StructName"),
            codes::type_code::TypeCode::StructNamed => todo!("TODO: Implement StructNamed"),
            codes::type_code::TypeCode::Function => todo!("TODO: Implement Function"),
            codes::type_code::TypeCode::Token => todo!("TODO: Implement Token"),
            codes::type_code::TypeCode::Bfloat => todo!("TODO: Implement Bfloat"),
            codes::type_code::TypeCode::X86AMX => todo!("TODO: Implement X86AMX"),
            codes::type_code::TypeCode::OpaquePointer => todo!("TODO: Implement OpaquePointer"),
        }
    }
}

impl AsRef<Type> for TypeRef {
    fn as_ref(&self) -> &Type {
        self.0.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRef(Rc<Type>);

impl Deref for TypeRef {
    type Target = Type;

    fn deref(&self) -> &Type {
        self.0.deref()
    }
}

impl Display for TypeRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl TypeRef {
    pub fn new(ty: Type) -> Self {
        Self(Rc::new(ty))
    }
}

pub trait Typed {
    fn typed(&self) -> TypeRef;
}
