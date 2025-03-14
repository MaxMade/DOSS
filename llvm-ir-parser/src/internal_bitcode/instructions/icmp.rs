//! (Internal) ICmp instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::parser::codes;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// ICmp instruction.
///
/// The ‘icmp’ instruction returns a boolean value or a vector of boolean values based on comparison of its two integer, integer vector, pointer, or pointer vector operands.
///
/// # Syntax
///
/// ```llvm
/// <result> = icmp <cond> <ty> <op1>, <op2>
/// ```
///
/// See [`icmp` Instruction](https://llvm.org/docs/LangRef.html#icmp-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct ICmp {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Left source operand.
    pub left_src_operand: operand::OperandInternalRef,
    /// Right source operand.
    pub right_src_operand: operand::OperandInternalRef,
    /// Comparision kind.
    pub kind: codes::opcode::CmpPredicateCodes,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl ICmp {
    /// Create new `icmp` instruction.
    pub fn new(
        dst_operand: operand::OperandInternalRef,
        left_src_operand: operand::OperandInternalRef,
        right_src_operand: operand::OperandInternalRef,
        kind: codes::opcode::CmpPredicateCodes,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            left_src_operand,
            right_src_operand,
            kind,
            debug_info: None,
        }
    }
}

impl ProgramCounter for ICmp {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for ICmp {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for ICmp {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for ICmp {
    fn is_binary(&self) -> bool {
        true
    }

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        self.left_src_operand.clone()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
        self.right_src_operand.clone()
    }
}

impl TerminatorInstruction for ICmp {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for ICmp {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for ICmp {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for ICmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = icmp {} {} {}, {}",
            self.dst_operand,
            self.kind,
            self.left_src_operand.as_ref().typed(),
            self.left_src_operand,
            self.right_src_operand
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<ICmp> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `icmp` record within `FUNCTION` block.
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
    ) -> Result<core::marker::PhantomData<ICmp>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse left_src_operand */
        let left_src_operand_idx = match record.operands.get(0) {
            Some(left_src_operand_idx) => *left_src_operand_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process left source operand of icmp: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let left_src_operand =
            match self.get_or_create_operand_rev(left_src_operand_idx.try_into().unwrap()) {
                Some(constant) => constant,
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!("Unable to process left source operand of icmp: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        /* Parse right_src_operand */
        let right_src_operand_idx = match record.operands.get(1) {
            Some(right_src_operand_idx) => *right_src_operand_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process right source operand of icmp: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let right_src_operand =
            match self.get_or_create_operand_rev(right_src_operand_idx.try_into().unwrap()) {
                Some(constant) => constant,
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!("Unable to process right source operand of icmp: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        // /* Sanity type check */
        // if left_src_operand.as_ref().typed() != right_src_operand.as_ref().typed() {
        //     let error = error::ParserError::NonCompatibleType;
        //     log::error!(
        //         "Unable to process source operands of icmp: {} ({} and {})",
        //         error,
        //         left_src_operand.as_ref().typed(),
        //         right_src_operand.as_ref().typed()
        //     );
        //     self.bitcode = Some(bitcode); return Err(error);
        // }
        // match &*left_src_operand.as_ref().typed().as_ref() {
        //     ty::Type::Integer { width: _ } => { /* Nothing to do here. */ }
        //     ty::Type::Pointer {
        //         ty: _,
        //         addr_space: _,
        //     } => { /* Nothing to do here. */ }
        //     ty::Type::OpaquePointer { addr_space: _ } => { /* Nothing to do here. */ }
        //     _ => {
        //         let error = error::ParserError::NonCompatibleType;
        //         log::error!("Unable to process source operands of icmp: {} (Expected: Integer/Pointer/Vector, Got: {})", error, left_src_operand.as_ref().typed());
        //         self.bitcode = Some(bitcode); return Err(error);
        //     }
        // }

        /* Parse kind */
        let kind = match record.operands.get(2) {
            Some(kind) => *kind,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process right source operand of icmp: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let kind = match codes::opcode::CmpPredicateCodes::try_from(kind) {
            Ok(kind) => kind,
            Err(error) => {
                log::error!("Unable to process predicate kind of icmp: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Sanity check of kind */
        match kind {
            codes::opcode::CmpPredicateCodes::ICmpEq => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpNe => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpUgt => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpUge => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpUlt => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpUle => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpSgt => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpSge => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpSlt => { /* Nothing to do here. */ }
            codes::opcode::CmpPredicateCodes::ICmpSle => { /* Nothing to do here. */ }
            _ => {
                let error = error::ParserError::InvalidOpcode {
                    code: kind as usize,
                };
                log::error!("Unable to process predicate kind of icmp: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        }

        /* Allocate new (destination) local variable */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of load: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_operand = match function
            .as_mut()
            .alloc_local_variable(ty::TypeInternalRef::new(ty::Type::Integer { width: 1 }))
        {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of icmp: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        let icmp = instruction::Instruction::ICmp(ICmp {
            pc: self.allocate_pc(),
            dst_operand,
            left_src_operand,
            right_src_operand,
            kind,
            debug_info: None,
        });
        log::debug!("{}", icmp);

        let icmp = instruction::InstructionInternalRef::new(icmp);
        bitcode.instructions.push(icmp.clone());
        function.as_mut().add_instruction(icmp);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
