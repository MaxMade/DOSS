//! (Internal) Phi instruction.

use crate::internal_bitcode::basic_block;
use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::internal_bitcode::operand;

use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Phi instruction
///
/// The `phi` instruction is used to implement the φ node in the SSA graph representing the function.
///
/// # Syntax
/// ```llvm
/// <result> = phi [fast-math-flags] <ty> [ <val0>, <label0>], ...
/// ```
///
/// See [`phi` Instruction](https://llvm.org/docs/LangRef.html#phi-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Phi {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,

    /// Source operands.
    pub src_operands: Vec<(basic_block::BasicBlockID, operand::OperandInternalRef)>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Phi {
    /// Create new `phi` instruction.
    pub fn new(
        dst_operand: operand::OperandInternalRef,
        src_operands: Vec<(basic_block::BasicBlockID, operand::OperandInternalRef)>,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            src_operands,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Phi {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Phi {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Phi {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Phi {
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

impl TerminatorInstruction for Phi {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Phi {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Phi {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for Phi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = phi {} ",
            self.dst_operand,
            self.dst_operand.typed(),
        )?;

        let src_operands_len = self.src_operands.len();
        for (i, (basic_block_id, src_operand)) in self.src_operands.iter().enumerate() {
            write!(f, "[{}, %{}]", src_operand, basic_block_id)?;
            if i < src_operands_len - 1 {
                write!(f, ", ")?;
            }
        }

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Phi> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `phi` record within `FUNCTION` block.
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
    ) -> Result<core::marker::PhantomData<Phi>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse destintation type */
        let dst_type = match record.operands.get(0) {
            Some(dst_type) => *dst_type,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process destination type of phi: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_type = match self.get_type(&mut bitcode, dst_type) {
            Some(dst_type) => ty::TypeInternalRef::new(ty::Type::Pointer {
                ty: dst_type.clone(),
                addr_space: 0,
            }),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to process destination type of phi: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_type = match &*dst_type.as_ref() {
            ty::Type::Pointer { ty, .. } => ty.clone(),
            _ => {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Unable to process destination type of phi: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse source operand/basic block pair */
        let mut src_operands = Vec::new();
        let mut basic_block_ids = Vec::new();
        for (i, entry) in record.operands.iter().enumerate().skip(1) {
            /* Next entry is operand */
            if i % 2 == 1 {
                /* XXX: The operand is encoded as a signed offset. Hereby, a negative value refers
                 * to an forward reference. */
                let entry = match (entry & 1) == 0 {
                    true => (entry >> 1) as isize,
                    false => ((!(entry >> 1)) + 1) as isize,
                };

                let operand = match self.get_or_create_operand_rev(entry) {
                    Some(operand) => operand,
                    None => {
                        let error = error::ParserError::UnknownOperand;
                        log::error!(
                            "Unable to process source operand/basic blocks of phi pairwise: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                src_operands.push(operand);

            /* Next entry is basic block */
            } else {
                let basic_block_id = *entry;
                basic_block_ids.push(basic_block_id);
            }
        }

        /* Sanity check */
        if src_operands.len() != basic_block_ids.len() {
            let error = error::ParserError::InvalidRecordOperandNumber;
            log::error!(
                "Unable to process source operand/basic blocks of phi pairwise: {}",
                error
            );
            self.bitcode = Some(bitcode);
            return Err(error);
        }

        /* Allocate new program counter */
        let pc = self.allocate_pc();

        /* Allocate new (destination) local variable */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of phi: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_operand = match function.as_mut().alloc_local_variable(dst_type.clone()) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of phi: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        assert!(basic_block_ids.len() == src_operands.len());
        let phi = instruction::Instruction::Phi(Phi {
            pc,
            dst_operand,
            src_operands: basic_block_ids
                .iter()
                .cloned()
                .zip(src_operands.iter().cloned())
                .collect(),
            debug_info: None,
        });
        log::debug!("{} (XXX: source operands will be resolved later)", phi);

        let phi = instruction::InstructionInternalRef::new(phi);
        bitcode.instructions.push(phi.clone());
        function.as_mut().add_instruction(phi);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
