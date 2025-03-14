//! (Internal) Br instruction

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::basic_block;
use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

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
    pub condition: Option<operand::OperandInternalRef>,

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
    pub debug_info: Option<MetadataInternalRef>,
}

impl Br {
    /// Create new `br` instruction.
    ///
    /// Depending on the `condition` parameter, an unconditional or conditional may be generated: If
    /// `Some(condition)` is passed, the `if_true_dst_label`, `if_false_dst_label`, `if_true_dst`
    /// and `if_false_dst` will be used. Otherwise an unconditional branch instruction to
    /// `dst_label`/`dst` will be emitted.
    pub fn new(
        condition: Option<operand::OperandInternalRef>,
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

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Br {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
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

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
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

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Br {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        panic!();
    }
}

impl Display for Br {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "br ")?;
        if let Some(dst_label) = &self.dst_label {
            write!(f, "label %{}", dst_label)?;

            if let Some(debug_info) = &self.debug_info {
                write!(f, "! dbg {}", debug_info)?;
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
                write!(f, "! dbg {}", debug_info)?;
            }

            return Ok(());
        }

        panic!();
    }
}

impl<'a> ProcessRecord<Br> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `br` record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Br>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Check for conditional/unconditional br instruction. */
        if record.operands.len() == 1 {
            let dst = match record.operands.get(0) {
                Some(dst) => *dst,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to process destination basic block ID of br instruction: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            let br = instruction::Instruction::Br(Br {
                pc: self.allocate_pc(),
                condition: None,

                dst_label: Some(dst),
                if_true_dst_label: None,
                if_false_dst_label: None,

                dst: None,
                if_true_dst: None,
                if_false_dst: None,
                debug_info: None,
            });
            log::debug!("{}", br);

            /* Get function */
            let function = match bitcode.functions.get(self.current_function_idx) {
                Some(function) => function,
                None => {
                    let error = error::ParserError::UnknownFunction;
                    log::error!("Unable to identify surrounding function of br: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            let br = instruction::InstructionInternalRef::new(br);
            bitcode.instructions.push(br.clone());
            function.as_mut().add_instruction(br);

            self.bitcode = Some(bitcode);
            return Ok(PhantomData::default());
        } else if record.operands.len() == 3 {
            let if_true_dst = match record.operands.get(0) {
                Some(if_true_dst) => *if_true_dst,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!("Unable to process destination basic block ID (true branch) of br instruction: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            let if_false_dst = match record.operands.get(1) {
                Some(if_false_dst) => *if_false_dst,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!("Unable to process destination basic block ID (false branch) of br instruction: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            let condition = match record.operands.get(2) {
                Some(condition) => *condition,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!("Unable to process condition operand of br: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };
            let condition = match self.get_or_create_operand_rev(condition.try_into().unwrap()) {
                Some(constant) => constant,
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!("Unable to process condition operand type of br: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            let br = instruction::Instruction::Br(Br {
                pc: self.allocate_pc(),
                condition: Some(condition),

                dst_label: None,
                if_true_dst_label: Some(if_true_dst),
                if_false_dst_label: Some(if_false_dst),

                dst: None,
                if_true_dst: None,
                if_false_dst: None,
                debug_info: None,
            });
            log::debug!("{}", br);

            /* Get function */
            let function = match bitcode.functions.get(self.current_function_idx) {
                Some(function) => function,
                None => {
                    let error = error::ParserError::UnknownFunction;
                    log::error!("Unable to identify surrounding function of br: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            let br = instruction::InstructionInternalRef::new(br);
            bitcode.instructions.push(br.clone());
            function.as_mut().add_instruction(br);

            self.bitcode = Some(bitcode);
            return Ok(PhantomData::default());
        }

        let error = error::ParserError::InvalidRecordOperandNumber;
        log::error!("Unable to process br instruction: {}", error);
        self.bitcode = Some(bitcode);
        return Err(error);
    }
}
