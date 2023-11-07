//! Call instruction.

use crate::bitcode::function;
use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::parser::codes::opcode;
use alloc::string::String;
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
    pub func: operand::OperandRef,
    /// Destination operand.
    pub dst_operand: Option<operand::OperandRef>,
    /// Parameters.
    pub parameters: Vec<operand::OperandRef>,
    /// Variadic Flag.
    pub variadic: bool,
    /// Call marker.
    pub call_markers: Vec<opcode::CallMarkersFlag>,
    // Fast-Math marker.
    // fm_marker: opcode::FastMathMap,
}

impl Call {
    /// Create new `call` instruction.
    pub fn new(
        ty: ty::TypeRef,
        func: operand::OperandRef,
        dst_operand: Option<operand::OperandRef>,
        parameters: Vec<operand::OperandRef>,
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
        }
    }
}

impl ProgramCounter for Call {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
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

    fn get_left_operand(&self) -> operand::OperandRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandRef {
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

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for Call {
    fn has_result(&self) -> bool {
        self.dst_operand.is_some()
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        self.dst_operand.as_ref().unwrap().clone()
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
            write!(f, " {}", dst_operand.as_ref().typed())?;
        } else {
            write!(f, " void")?;
        }

        write!(f, " {}", self.func)?;

        write!(f, "(")?;

        let parameter_list: Vec<String> = self
            .parameters
            .iter()
            .map(|e| match &*e.as_ref() {
                operand::Operand::Constant(entry) => {
                    alloc::fmt::format(core::format_args!("{} {}", entry.as_ref().typed(), entry))
                }
                operand::Operand::Function(entry) => alloc::fmt::format(core::format_args!(
                    "{} {}",
                    entry.upgrade().unwrap().as_ref().typed(),
                    entry
                )),
                operand::Operand::GlobalVariable(entry) => {
                    alloc::fmt::format(core::format_args!("{} {}", entry.as_ref().typed(), entry))
                }
                operand::Operand::LocalVariable(entry) => {
                    alloc::fmt::format(core::format_args!("{} {}", entry.as_ref().typed(), entry))
                }
            })
            .collect();
        write!(f, "{}", parameter_list.join(", "))?;

        write!(f, ")")
    }
}
