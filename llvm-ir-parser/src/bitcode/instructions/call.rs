//! Call instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;
use crate::parser::codes::opcode;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Call instruction.
///
/// The `call` instruction represents a simple function call.
///
/// # Syntax
/// ```llvm
/// <result> = [tail | musttail | notail ] call [fast-math flags] [cconv] [ret attrs] [addrspace(<num>)]
///            <ty>|<fnty> <fnptrval>(<function args>) [fn attrs] [ operand bundles ]
/// ```
/// See [`call` Instruction](https://llvm.org/docs/LangRef.html#call-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Called function type
    pub ty: ty::TypeRef,
    /// Invoked function
    pub func: operand::Operand,
    /// Destination operand.
    pub dst_operand: Option<operand::Operand>,
    /// Parameters.
    pub parameters: Vec<operand::Operand>,
    /// Variadic Flag.
    pub variadic: bool,
    /// Call marker.
    pub call_markers: Vec<opcode::CallMarkersFlag>,
    // Fast-Math marker.
    // fm_marker: opcode::FastMathMap,
    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Call {
    /// Create new `call` instruction.
    pub fn new(
        ty: ty::TypeRef,
        func: operand::Operand,
        dst_operand: Option<operand::Operand>,
        parameters: Vec<operand::Operand>,
        variadic: bool,
        call_markers: Vec<opcode::CallMarkersFlag>,
    ) -> Self {
        Self {
            pc: 0,
            ty,
            func,
            dst_operand,
            parameters,
            variadic,
            call_markers,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Call {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Call {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Call {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Call {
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

impl TerminatorInstruction for Call {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Call {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Call {
    fn has_result(&self) -> bool {
        self.dst_operand.is_some()
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone().unwrap()
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(dst_operand) = &self.dst_operand {
            write!(f, "{} = call", dst_operand)?;
        } else {
            write!(f, "call")?;
        }

        if let Some(dst_operand) = &self.dst_operand {
            write!(f, " {}", dst_operand.typed())?;
        } else {
            write!(f, " void")?;
        }

        write!(f, " {}", self.func)?;

        write!(f, "(")?;
        let parameter_list_len = self.parameters.len();
        for (i, parameter) in self.parameters.iter().enumerate() {
            match parameter {
                operand::Operand::Constant(entry) => {
                    write!(f, "{} {}", entry.as_ref().typed(), entry)?;
                }
                operand::Operand::Function(entry) => {
                    write!(f, "{} {}", entry.upgrade().unwrap().as_ref().typed(), entry)?
                }
                operand::Operand::GlobalVariable(entry) => {
                    write!(f, "{} {}", entry.as_ref().typed(), entry)?;
                }
                operand::Operand::LocalVariable(entry) => {
                    write!(f, "{} {}", entry.as_ref().typed(), entry)?;
                }
                operand::Operand::Metadata(entry) => {
                    match entry.id() {
                        Some(id) => write!(f, "metadata {}", id)?,
                        None => write!(f, "metadata {}", entry)?,
                    };
                }
            };

            if i < parameter_list_len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, ")")?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
