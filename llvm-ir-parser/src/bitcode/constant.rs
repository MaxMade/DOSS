//! Constant operand.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::parser::codes;

/// Constant operand
///
/// The records of the `Constant` blocks enumerate the entries of the module constant table.
///
/// See [Constants](https://llvm.org/docs/LangRef.html#constants) and
/// [ConstantsCodes](https://llvm.org/doxygen/namespacellvm_1_1bitc.html#a2f7b2c9070dd196b7bad476149a7ece1).
#[derive(Debug, PartialEq, Clone)]
pub enum Constant {
    /// The `NULL` value.
    Null {
        /// Underlying type.
        ty: ty::TypeRef,
    },
    /// The `UNDEFINED` value.
    Undef {
        /// Underlying type.
        ty: ty::TypeRef,
    },
    /// The `POISON` value.
    Poison {
        /// Underlying type.
        ty: ty::TypeRef,
    },
    /// A integer integer value.
    Integer {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying value.
        value: isize,
    },
    // WideInteger.
    /// A floating point value.
    Float {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying value.
        value: f64,
    },
    /// An `AGGREGATE` constant describes either an array or struct constant.
    Aggregate {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying values.
        values: Vec<operand::Operand>,
    },
    /// A (C-style) string value.
    String {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying value.
        value: String,
    },
    /// Constant binary operation.
    CeBinop {
        /// Binary opcode.
        opcode: codes::opcode::BinaryOpcode,
        /// Underlying (left) value.
        left_src_operand: operand::Operand,
        /// Underlying (right) value.
        right_src_operand: operand::Operand,
    },
    /// The result of an `cast` operation.
    CeCast {
        /// Cast opcode.
        opcode: codes::opcode::CastOpcode,

        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying value.
        operand: operand::Operand,
    },
    // CeSelect,
    // CeExtractElt,
    // CeInsertElt,
    // CeShuffleVec,
    // CeCmp,
    // CeShufVecEx,
    /// The result of an `getelementptr` operation.
    CeGep {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying type.
        base_ty: ty::TypeRef,
        /// Underlying source operand.
        src_operand: operand::Operand,
        /// List of offset operands.
        offsets: Vec<operand::Operand>,
    },
    /// The result of an `getelementptr` operation.
    CeInboundsGep {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying type.
        base_ty: ty::TypeRef,
        /// Underlying source operand.
        src_operand: operand::Operand,
        /// List of offset operands.
        offsets: Vec<operand::Operand>,
    },
    /// Blockaddress,
    Data {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Underlying values.
        values: Vec<operand::Operand>,
    },
    // CeGepWithInrangeIndex,
    // CeUnop,
    // Poison,
    // DSOLocalEquivalent,
    // NoCfiValue,
    /// Inline assembler.
    Inlineasm {
        /// Underlying type.
        ty: ty::TypeRef,
        /// Sideeffect marker.
        has_side_effects: bool,
        /// Require aligned stack.
        is_align_stack: bool,
        /// Assembler dialect.
        asm_dialect: &'static str,
        /// Inline assembler may unwind the stack.
        can_throw: bool,
        /// Actual inline assembler statement.
        asm_string: String,
        /// List of constraints.
        constraints_string: String,
    },
}

impl Constant {
    /// Determine size of constant.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 8 });
    /// let constant = ConstantRef::new(Constant::Integer { ty, value: 42 });
    /// assert!(constant.as_ref().size() == 1);
    /// ```
    ///
    /// # Panics
    /// This function will panic if `Constant::__UNINITIALIZED` is passed.
    pub fn size(&self) -> usize {
        match self {
            Constant::Null { ty } => ty.as_ref().size(),
            Constant::Integer { ty, .. } => ty.as_ref().size(),
            Constant::Float { ty, .. } => ty.as_ref().size(),
            Constant::Aggregate { ty, values: _ } => ty.as_ref().size(),
            Constant::String { ty, value: _ } => ty.as_ref().size(),
            Constant::CeCast {
                opcode: _,
                ty,
                operand: _,
            } => ty.as_ref().size(),
            Constant::Data { ty, values: _ } => ty.as_ref().size(),
            Constant::CeGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().size(),
            Constant::CeInboundsGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().size(),
            Constant::Inlineasm {
                ty,
                has_side_effects: _,
                is_align_stack: _,
                asm_dialect: _,
                can_throw: _,
                asm_string: _,
                constraints_string: _,
            } => ty.as_ref().size(),
            Constant::Undef { ty } => ty.as_ref().size(),
            Constant::Poison { ty } => ty.as_ref().size(),
            Constant::CeBinop {
                left_src_operand, ..
            } => left_src_operand.typed().as_ref().size(),
        }
    }

    /// Determine alignment of constant.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 8 });
    /// let constant = ConstantRef::new(Constant::Integer { ty, value: 42 });
    /// assert!(constant.as_ref().alignment() == 1);
    /// ```
    ///
    /// # Panics
    /// In general, the `alignmen()` function will panic if the one of the following `Constant`s is given:
    /// * `Constant::SetType`
    /// * `Constant::CeCast`
    /// Besides, the underlying call to Type::alignment() may panic as well.
    /// For more details, see [Type::size](crate::bitcode::type::Type::size)).
    pub fn alignment(&self) -> usize {
        match self {
            Constant::Null { ty } => ty.as_ref().alignment(),
            Constant::Integer { ty, .. } => ty.as_ref().alignment(),
            Constant::Float { ty, .. } => ty.as_ref().alignment(),
            Constant::Aggregate { ty, values: _ } => ty.as_ref().alignment(),
            Constant::String { ty, value: _ } => ty.as_ref().alignment(),
            Constant::CeCast {
                opcode: _,
                ty,
                operand: _,
            } => ty.as_ref().alignment(),
            Constant::Data { ty, values: _ } => ty.as_ref().alignment(),
            Constant::CeGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().alignment(),
            Constant::CeInboundsGep {
                ty,
                base_ty: _,
                src_operand: _,
                offsets: _,
            } => ty.as_ref().alignment(),
            Constant::Inlineasm { ty, .. } => ty.as_ref().alignment(),
            Constant::Undef { ty } => ty.as_ref().alignment(),
            Constant::Poison { ty } => ty.as_ref().alignment(),
            Constant::CeBinop {
                left_src_operand, ..
            } => left_src_operand.typed().as_ref().alignment(),
        }
    }
}

impl Eq for Constant {}

impl Display for Constant {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Constant::Integer { ty, value } => {
                let width = match &*ty.as_ref() {
                    ty::Type::Integer { width } => *width,
                    _ => panic!(),
                };

                if width == 1 {
                    if *value != 0 {
                        write!(f, "true")
                    } else {
                        write!(f, "false")
                    }
                } else {
                    write!(f, "{}", value)
                }
            }
            Constant::Float { ty: _, value } => write!(f, "{}", value),
            Constant::String { ty, value } => {
                let expected_length = match &*ty.as_ref() {
                    ty::Type::Array { len, ty: _ } => *len,
                    _ => panic!("Type of CString must be an array!"),
                };

                let mut got_length = 0;
                write!(f, "c\"")?;
                for character in value.chars() {
                    if character.is_ascii() && character.ne(&'\"') {
                        write!(f, "{}", character)?;
                    } else {
                        write!(f, "\\{:02x}", character as u8)?;
                    }

                    got_length += 1;
                }

                if got_length < expected_length {
                    write!(f, "\\00")?;
                }

                write!(f, "\"")
            }
            Constant::Aggregate { ty, values } => match &*ty.as_ref() {
                ty::Type::Array { .. } => {
                    write!(f, "[")?;
                    let values_len = values.len();
                    for (i, value) in values.iter().enumerate() {
                        write!(f, "{} {}", value.typed(), value)?;
                        if i < values_len - 1 {
                            write!(f, ", ")?;
                        }
                    }
                    write!(f, "]")
                }
                ty::Type::Struct { .. } => {
                    write!(f, "{{")?;
                    let values_len = values.len();
                    for (i, value) in values.iter().enumerate() {
                        write!(f, "{} {}", value.typed(), value)?;
                        if i < values_len - 1 {
                            write!(f, ", ")?;
                        }
                    }
                    write!(f, "}}")
                }
                _ => panic!("Aggregate constant must be either a structure or an array!"),
            },
            Constant::Null { ty } => match *ty.as_ref() {
                ty::Type::Integer { .. } => {
                    write!(f, "0")
                }
                ty::Type::Array { .. } => write!(f, "zeroinitializer"),
                ty::Type::Struct { .. } => write!(f, "zeroinitializer"),
                _ => {
                    write!(f, "null")
                }
            },
            Constant::CeCast {
                opcode,
                ty,
                operand,
            } => write!(f, "{} ({} {} to {})", opcode, operand.typed(), operand, ty),
            Constant::Data { ty: _, values } => {
                write!(f, "[")?;
                let values_len = values.len();
                for (i, value) in values.iter().enumerate() {
                    write!(f, "{} {}", value.typed(), value)?;
                    if i < values_len - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "]")
            }
            Constant::CeGep {
                ty: _,
                base_ty,
                src_operand,
                offsets,
            } => {
                write!(f, "getelementptr")?;
                write!(
                    f,
                    " ({}, {} {}, ",
                    base_ty,
                    src_operand.typed(),
                    src_operand
                )?;

                let offsets_len = offsets.len();
                for (i, offset) in offsets.iter().enumerate() {
                    write!(f, "{} {}", offset.typed(), offset)?;
                    if i < offsets_len - 1 {
                        write!(f, ", ")?;
                    }
                }

                write!(f, ")")
            }
            Constant::CeInboundsGep {
                ty: _,
                base_ty,
                src_operand,
                offsets,
            } => {
                write!(f, "getelementptr inbounds")?;
                write!(
                    f,
                    " ({}, {} {}, ",
                    base_ty,
                    src_operand.typed(),
                    src_operand
                )?;

                let offsets_len = offsets.len();
                for (i, offset) in offsets.iter().enumerate() {
                    write!(f, "{} {}", offset.typed(), offset)?;
                    if i < offsets_len - 1 {
                        write!(f, ", ")?;
                    }
                }

                write!(f, ")")
            }
            Constant::Inlineasm {
                ty: _,
                has_side_effects,
                is_align_stack: _,
                asm_dialect: _,
                can_throw: _,
                asm_string,
                constraints_string,
            } => {
                write!(f, "asm")?;
                if *has_side_effects {
                    write!(f, " sideeffect")?;
                }

                write!(
                    f,
                    " \"{}\", \"{}\"",
                    asm_string.trim(),
                    constraints_string.trim()
                )
            }
            Constant::Undef { ty: _ } => write!(f, "undef"),
            Constant::Poison { ty: _ } => write!(f, "poison"),
            Constant::CeBinop {
                opcode,
                left_src_operand,
                right_src_operand,
            } => {
                write!(
                    f,
                    "{} ({} {}, {}{})",
                    opcode,
                    left_src_operand.typed(),
                    left_src_operand,
                    right_src_operand.typed(),
                    right_src_operand
                )
            }
        }
    }
}

impl Typed for Constant {
    fn typed(&self) -> ty::TypeRef {
        match self {
            Constant::Null { ty, .. } => ty.clone(),
            Constant::Integer { ty, .. } => ty.clone(),
            Constant::Float { ty, .. } => ty.clone(),
            Constant::Aggregate { ty, .. } => ty.clone(),
            Constant::String { ty, .. } => ty.clone(),
            Constant::CeCast { ty, .. } => ty.clone(),
            Constant::Data { ty, .. } => ty.clone(),
            Constant::CeGep { ty, .. } => ty.clone(),
            Constant::CeInboundsGep { ty, .. } => ty.clone(),
            Constant::Inlineasm { ty, .. } => ty.clone(),
            Constant::Undef { ty } => ty.clone(),
            Constant::Poison { ty } => ty.clone(),
            Constant::CeBinop {
                left_src_operand, ..
            } => left_src_operand.typed(),
        }
    }
}

/// Shared reference to constant.
pub type ConstantRef = reference::Reference<Constant>;
