//! Cast instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::program_counter::ProgramCounter;
use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::parser::codes;

use crate::bitcode::program_counter;

/// Cast instruction.
///
/// # `trunc` instruction.
///
/// The `trunc` instruction truncates its operand to the type ty2.
///
/// ## Syntax
/// ```llvm
/// <result> = trunc <ty> <value> to <ty2>
/// ```
///
/// # `zext` instruction.
///
/// The `zext` instruction zero extends its operand to type ty2.
///
/// ## Syntax
/// ```llvm
/// <result> = zext <ty> <value> to <ty2>
/// ```
///
/// # `sext` instruction.
///
/// The `sext` instruction sign extends its operand to type ty2.
///
/// ## Syntax
/// ```llvm
/// <result> = sext <ty> <value> to <ty2>
///
/// # `ptrtoint` instruction.
///
/// The `ptrtoint` instruction converts the pointer or a vector of pointers value to the integer (or vector of integers) type ty2.
///
/// ## Syntax
/// ```llvm
/// <result> = ptrtoint <ty> <value> to <ty2>
///
/// # `inttoptr` instruction.
///
/// The `inttoptr` instruction converts an integer value to a pointer type, ty2.
///
/// ## Syntax
/// ```llvm
/// <result> = inttoptr <ty> <value> to <ty2>
///
/// # `bitcast` instruction.
///
/// The `bitcast` instruction converts value to type ty2 without changing any bits.
///
/// ## Syntax
/// ```llvm
/// <result> = bitcast <ty> <value> to <ty2>
/// ```
///
/// See [`trunc .. to` Instruction](https://llvm.org/docs/LangRef.html#trunc-to-instruction).
/// See [`zext .. to` Instruction](https://llvm.org/docs/LangRef.html#zext-to-instruction).
/// See [`sext .. to` Instruction](https://llvm.org/docs/LangRef.html#sext-to-instruction).
/// See [`ptrtoint .. to` Instruction](https://llvm.org/docs/LangRef.html#ptrtoint-to-instruction).
/// See [`inttoptr .. to` Instruction](https://llvm.org/docs/LangRef.html#inttoptr-to-instruction).
/// See [`bitcast .. to` Instruction](https://llvm.org/docs/LangRef.html#bitcast-to-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct CastOp {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination type.
    pub dst_ty: ty::TypeRef,
    /// Source type.
    pub src_ty: ty::TypeRef,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Cast opcode
    pub opcode: codes::opcode::CastOpcode,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl CastOp {
    /// Create new `castop` instruction.
    pub fn new(
        dst_ty: ty::TypeRef,
        src_ty: ty::TypeRef,
        dst_operand: operand::Operand,
        src_operand: operand::Operand,
        opcode: codes::opcode::CastOpcode,
    ) -> Self {
        Self {
            pc: 0,
            dst_ty,
            src_ty,
            dst_operand,
            src_operand,
            opcode,
            debug_info: None,
        }
    }
}

impl ProgramCounter for CastOp {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for CastOp {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for CastOp {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for CastOp {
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

impl TerminatorInstruction for CastOp {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for CastOp {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::Operand {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for CastOp {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for CastOp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = {} {} {} to {}",
            self.dst_operand, self.opcode, self.src_ty, self.src_operand, self.dst_ty
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
