//! Br instruction

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::basic_block;
use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Br instruction
///
/// The `br` instruction is used to cause control flow to transfer to a different basic block in
/// the current function. There are two forms of this instruction, corresponding to a conditional
/// branch and an unconditional branch.
///
/// # Syntax
///
/// ```llvm
/// br i1 <cond>, label <iftrue>, label <iffalse>
/// br label <dest>
/// ```
///
/// See [`br` Instruction](https://llvm.org/docs/LangRef.html#br-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Br {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// (Optional) Condition variable.
    pub condition: Option<operand::Operand>,

    /// Unconditional destination target using BasicBlockID.
    pub dst_label: Option<basic_block::BasicBlockID>,
    /// Conditional destination target (if true) using BasicBlockID.
    pub if_true_dst_label: Option<basic_block::BasicBlockID>,
    /// Conditional destination target (if false) using BasicBlockID.
    pub if_false_dst_label: Option<basic_block::BasicBlockID>,

    /// Unconditional destination target using relative addressing based on the ProgramCounter.
    pub dst: Option<program_counter::PCOffset>,
    /// Conditional destination target (if true) using relative addressing based on the ProgramCounter.
    pub if_true_dst: Option<program_counter::PCOffset>,
    /// Conditional destination target (if false) using relative addressing based on the ProgramCounter.
    pub if_false_dst: Option<program_counter::PCOffset>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Br {
    /// Create new `br` instruction.
    ///
    /// Depending on the `condition` parameter, an unconditional or conditional may be generated: If
    /// `Some(condition)` is passed, the `if_true_dst_label`, `if_false_dst_label`, `if_true_dst`
    /// and `if_false_dst` will be used. Otherwise an unconditional branch instruction to
    /// `dst_label`/`dst` will be emitted.
    ///
    /// # Examples
    ///
    /// ```
    /// use llvm_ir_parser::bitcode::basic_block::{BasicBlock, BasicBlockID};
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::program_counter::PCOffset;
    /// use llvm_ir_parser::bitcode::instructions::br::Br;
    /// use llvm_ir_parser::bitcode::operand::Operand;
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    ///
    /// /* Define condition operand */
    /// let local_var_cond = LocalVariableRef::new(LocalVariable::new(0, ty_i32).unwrap());
    /// let operand_cond = Operand::LocalVariable(local_var_cond);
    ///
    /// /* Create new unique basic block ID */
    /// let basic_block_id: BasicBlockID = 1; // Jump to Basic Block 1
    /// let pc_offset: PCOffset = 5; // Jump five instructions forward
    ///
    /// let br = Br::new(Some(operand_cond), Some(basic_block_id), None, None, Some(pc_offset),
    /// None, None);
    /// ```
    pub fn new(
        condition: Option<operand::Operand>,
        dst_label: Option<basic_block::BasicBlockID>,
        if_true_dst_label: Option<basic_block::BasicBlockID>,
        if_false_dst_label: Option<basic_block::BasicBlockID>,
        dst: Option<program_counter::PCOffset>,
        if_true_dst: Option<program_counter::PCOffset>,
        if_false_dst: Option<program_counter::PCOffset>,
    ) -> Self {
        Self {
            pc: 0,
            condition,
            dst_label,
            if_true_dst_label,
            if_false_dst_label,
            dst,
            if_true_dst,
            if_false_dst,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Br {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Br {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Br {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Br {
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

impl TerminatorInstruction for Br {
    fn is_terminator(&self) -> bool {
        true
    }
}

impl UnaryInstruction for Br {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Br {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::Operand {
        panic!();
    }
}

impl Display for Br {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "br ")?;
        if let Some(dst_label) = &self.dst_label {
            write!(f, "label %{}", dst_label)?;

            if let Some(debug_info) = &self.debug_info {
                write!(f, ", !dbg {}", debug_info.id().unwrap())?;
            }

            return Ok(());
        }

        if let (Some(condition), Some(if_true_dst_label), Some(if_false_dst_label)) = (
            &self.condition,
            &self.if_true_dst_label,
            &self.if_false_dst_label,
        ) {
            write!(f, "i1 {}", condition)?;
            write!(f, ", label %{}", if_true_dst_label)?;
            write!(f, ", label %{}", if_false_dst_label)?;

            if let Some(debug_info) = &self.debug_info {
                write!(f, ", !dbg {}", debug_info.id().unwrap())?;
            }

            return Ok(());
        }

        panic!();
    }
}
