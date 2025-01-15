//! getelementptr instruction.

use crate::bitcode::constant;
use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Gep instruction.
/// The `getelementptr` instruction is used to get the address of a subelement of an aggregate data structure.
/// It performs address calculation only and does not access memory.
/// The instruction can also be used to calculate a vector of such addresses.
///
/// # Syntax
/// ```llvm
/// <result> = getelementptr <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
/// <result> = getelementptr inbounds <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
/// <result> = getelementptr <ty>, <N x ptr> <ptrval>, [inrange] <vector index type> <idx>
/// ```
///
/// See [`getelementptr` Instruction](https://llvm.org/docs/LangRef.html#getelementptr-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Gep {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Inbounds flag.
    pub in_bounds: bool,
    /// Underlying type.
    pub base_ty: ty::TypeRef,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Offsets.
    pub offsets: Vec<operand::Operand>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Gep {
    /// Create new `getelementptr` instruction.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::gep::Gep;
    /// use llvm_ir_parser::bitcode::operand::Operand;
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    /// let ty_ptr = TypeRef::new(Type::OpaquePointer { addr_space: 0 });
    /// let ty_struct = TypeRef::new(Type::Struct {
    ///     name: Some("struct.test".to_string()),
    ///     packed: false,
    ///     tys: vec![ty_i32.clone(), ty_i32.clone()]
    /// });
    ///
    /// /* Define source operand
    ///
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_src = LocalVariableRef::new(LocalVariable::new(0, ty_ptr.clone()).unwrap());
    /// let operand_src = Operand::LocalVariable(local_var_src);
    ///
    /// /* Define destination operand */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(1, ty_ptr.clone()).unwrap());
    /// let operand_dst = Operand::LocalVariable(local_var_dst);
    ///
    /// /* Define offsets */
    /// let const_offset_0 = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 0
    /// });
    /// let operand_offset_0 =
    ///     Operand::Constant(const_offset_0.clone());
    ///
    /// let const_offset_1 = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 1
    /// });
    /// let operand_offset_1 =
    ///     Operand::Constant(const_offset_1.clone());
    ///
    /// let gep = Gep::new(
    ///     true,
    ///     ty_struct,
    ///     operand_src,
    ///     operand_dst, vec![operand_offset_0, operand_offset_1]
    /// );
    ///
    /// assert!(
    ///     format!("{}", gep) ==
    ///         "%1 = getelementptr inbounds %struct.test, ptr %0, i32 0, i32 1"
    /// );
    /// ```
    pub fn new(
        in_bounds: bool,
        base_ty: ty::TypeRef,
        src_operand: operand::Operand,
        dst_operand: operand::Operand,
        offsets: Vec<operand::Operand>,
    ) -> Self {
        Self {
            pc: 0,
            in_bounds,
            base_ty,
            src_operand,
            dst_operand,
            offsets,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Gep {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Gep {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Gep {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Gep {
    fn is_binary(&self) -> bool {
        false
    }

    fn get_left_operand(&self) -> operand::Operand {
        panic!()
    }

    fn get_right_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl TerminatorInstruction for Gep {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Gep {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::Operand {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for Gep {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for Gep {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = getelementptr", self.dst_operand)?;
        if self.in_bounds {
            write!(f, " inbounds")?;
        }

        /* XXX: Most of the time, the type of a global variable is interpreted as a pointer,
         * however here the actual type must be used. */
        match self.src_operand {
            operand::Operand::GlobalVariable(_) => {
                if let ty::Type::Pointer { ty, addr_space: _ } = &*self.base_ty {
                    write!(f, " {}", ty)?;
                } else {
                    write!(f, " {}", self.base_ty)?;
                }
            }
            _ => {
                write!(f, " {}", self.base_ty)?;
            }
        }
        write!(f, ", {} {}", self.src_operand.typed(), self.src_operand)?;

        for offset in self.offsets.iter() {
            write!(f, ", {} {}", offset.typed(), offset)?;
        }

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}

/// Resulting [`Offset`] for [`Gep`].
#[derive(Debug, Eq, PartialEq)]
pub struct Offset {
    src: operand::Operand,
    indices: Vec<operand::Operand>,
    scales: Vec<usize>,
    displacement: usize,
}

impl Offset {
    /// Get underlying source operand.
    pub fn src(&self) -> &operand::Operand {
        &self.src
    }

    /// Get an [`Iterator`] over all (scaled) indices.
    pub fn indices(
        &self,
    ) -> core::iter::Zip<core::slice::Iter<'_, operand::Operand>, core::slice::Iter<'_, usize>>
    {
        assert!(self.indices.len() == self.scales.len());
        self.indices.iter().zip(self.scales.iter())
    }

    /// Get displacement.
    pub fn displacement(&self) -> usize {
        self.displacement
    }

    /// Calculate [`Offset`] for [`Gep`].
    pub fn calculate(gep: &Gep) -> Self {
        Self::resolve(
            gep.base_ty.clone(),
            gep.src_operand.clone(),
            &gep.offsets[..],
        )
    }

    /// Calculate [`Offset`] for [`CeGep`](constant::Constant::CeGep)/[`CeInboundsGep`](constant::Constant::CeInboundsGep).
    pub fn calculate_const(const_gep: &constant::Constant) -> Self {
        match const_gep {
            constant::Constant::CeGep {
                ty: _,
                base_ty,
                src_operand,
                offsets,
            } => Self::resolve(base_ty.clone(), src_operand.clone(), &offsets[..]),
            constant::Constant::CeInboundsGep {
                ty: _,
                base_ty,
                src_operand,
                offsets,
            } => Self::resolve(base_ty.clone(), src_operand.clone(), &offsets[..]),
            _ => panic!("Unable to calculate Offset based on {}", const_gep),
        }
    }

    /// Check if [`Offset`] can be evaluated as a constant.
    pub fn is_constant(&self) -> bool {
        assert!(self.indices.len() == self.scales.len());
        self.indices.is_empty()
    }

    fn resolve(base_ty: ty::TypeRef, src: operand::Operand, offsets: &[operand::Operand]) -> Self {
        let mut indices = Vec::new();
        let mut scales = Vec::new();
        let mut displacement = 0;

        // Get more accurate representation of the type
        let mut ty = match src.typed().as_ref() {
            ty::Type::Pointer { .. } => ty::TypeRef::new(ty::Type::Pointer {
                ty: base_ty.clone(),
                addr_space: 0,
            }),
            ty::Type::OpaquePointer { .. } => ty::TypeRef::new(ty::Type::Pointer {
                ty: base_ty.clone(),
                addr_space: 0,
            }),
            _ => base_ty.clone(),
        };

        // Loop till all offsets are processed
        for offset in offsets.iter() {
            match ty.as_ref() {
                ty::Type::Pointer {
                    ty: next_ty,
                    addr_space: _,
                } => {
                    let scale = next_ty.size();
                    match offset {
                        operand::Operand::Constant(constant) => {
                            // Try to calculate scaled index
                            match constant.as_ref() {
                                constant::Constant::Null { ty: _ } => {
                                    displacement += 0 * scale;
                                }
                                constant::Constant::Integer { ty: _, value } => {
                                    displacement += usize::try_from(*value).unwrap() * scale;
                                }
                                _ => panic!(
                                    "Did not expect {} as input type of getelementptr instruction",
                                    ty
                                ),
                            }
                        }
                        operand::Operand::GlobalVariable(_)
                        | operand::Operand::LocalVariable(_) => {
                            indices.push(offset.clone());
                            scales.push(scale);
                            assert!(indices.len() == scales.len());
                        }
                        _ => panic!(
                            "Did not expect {} as operand of getelementptr instruction",
                            offset
                        ),
                    }

                    // Update type
                    ty = next_ty.clone();
                }
                ty::Type::Array {
                    len: _,
                    ty: next_ty,
                } => {
                    let scale = next_ty.size();
                    match offset {
                        operand::Operand::Constant(constant) => {
                            // Try to calculate index
                            match constant.as_ref() {
                                constant::Constant::Null { ty: _ } => {
                                    displacement += 0 * scale;
                                }
                                constant::Constant::Integer { ty: _, value } => {
                                    displacement += usize::try_from(*value).unwrap() * scale;
                                }
                                _ => panic!(
                                    "Did not expect {} as input type of getelementptr instruction",
                                    ty
                                ),
                            };
                        }
                        operand::Operand::GlobalVariable(_)
                        | operand::Operand::LocalVariable(_) => {
                            indices.push(offset.clone());
                            scales.push(scale);
                            assert!(indices.len() == scales.len());
                        }
                        _ => panic!(
                            "Did not expect {} as operand of getelementptr instruction",
                            offset
                        ),
                    }

                    // Update type
                    ty = next_ty.clone();
                }
                ty::Type::Struct {
                    name: _,
                    packed,
                    tys,
                } => {
                    let mut next_ty = ty.clone();
                    let offset = match offset {
                        operand::Operand::Constant(constant) => {
                            // Try to calculate scaled index
                            match constant.as_ref() {
                                constant::Constant::Null { ty: _ } => 0,
                                constant::Constant::Integer { ty: _, value } => {
                                    usize::try_from(*value).unwrap()
                                }
                                _ => panic!(
                                    "Did not expect {} as input type of getelementptr instruction",
                                    ty
                                ),
                            }
                        }
                        _ => panic!(
                            "Did not expect {} as operand of getelementptr instruction",
                            offset
                        ),
                    };

                    let struct_size = ty.size();
                    let struct_alignment = ty.alignment();

                    // Skip preceeding struct members
                    let mut relative_displacement = 0;
                    for i in 0..=offset {
                        // Update ty
                        next_ty = tys[i].clone();

                        // Only update ty, not displacement
                        if i == offset {
                            break;
                        }

                        let size = next_ty.size();
                        let alignment = next_ty.alignment();

                        if !packed {
                            // Meet required alignment
                            assert!(alignment <= struct_alignment);
                            relative_displacement =
                                (relative_displacement + alignment - 1) & !(alignment - 1);
                        }

                        // Skip member
                        relative_displacement += size;
                    }

                    // Consider alignment of current member
                    let size = tys[offset].size();
                    let alignment = tys[offset].alignment();
                    if !packed {
                        // Meet required alignment
                        assert!(alignment <= struct_alignment);
                        relative_displacement =
                            (relative_displacement + alignment - 1) & !(alignment - 1);
                    }
                    assert!(relative_displacement + size <= struct_size);

                    displacement += relative_displacement;
                    ty = next_ty;
                }
                ty::Type::OpaquePointer { addr_space: _ } => todo!(),
                _ => panic!(
                    "Did not expect {} as input type of getelementptr instruction",
                    ty
                ),
            }
        }

        Self {
            src,
            indices,
            scales,
            displacement,
        }
    }
}
