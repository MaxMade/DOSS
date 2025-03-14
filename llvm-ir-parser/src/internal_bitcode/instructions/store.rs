//! (Internal) Store instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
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

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Store instruction
///
/// The `store` instruction is used to write to memory.
///
/// # Syntax
///
/// ```llvm
/// store [volatile] <ty> <value>, ptr <pointer>[, align <alignment>][, !nontemporal !<nontemp_node>][, !invariant.group !<empty_node>]                ; yields void
/// store atomic [volatile] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>] ; yields void
/// ```
///
/// See [`store` Instruction](https://llvm.org/docs/LangRef.html#store-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Store {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Required alignemnt for destination operand.
    pub alignment: usize,
    /// Volatile flag.
    pub volatile: bool,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Store {
    /// Create new `store` instruction.
    pub fn new(
        dst_operand: operand::OperandInternalRef,
        src_operand: operand::OperandInternalRef,
        alignment: usize,
        volatile: bool,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            src_operand,
            alignment,
            volatile,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Store {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Store {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Store {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Store {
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

impl TerminatorInstruction for Store {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Store {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Store {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        panic!();
    }
}

impl Display for Store {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "store")?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {} {}, {} {}, align {}",
            self.src_operand.as_ref().typed(),
            self.src_operand,
            self.dst_operand.as_ref().typed(),
            self.dst_operand,
            self.alignment
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Store> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `store` record within `FUNCTION` block.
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
    ) -> Result<core::marker::PhantomData<Store>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse destination operand */
        let dst_operand = match record.operands.get(0) {
            Some(dst_operand) => *dst_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process destination operand of store: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = match self.get_or_create_operand_rev(dst_operand.try_into().unwrap()) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!(
                    "Unable to process destination operand type of store: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse src_operand */
        let src_operand = match record.operands.get(1) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of store: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let src_operand = match self.get_or_create_operand_rev(src_operand.try_into().unwrap()) {
            Some(src_operand) => src_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of store: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        // /* Compatibility Check: Pointee type of destination operand must match type of source operand */
        // if let ty::Type::Pointer { ty, addr_space: _ } = &*dst_operand.as_ref().typed().as_ref() {
        //     if *ty != src_operand.as_ref().typed() {
        //         let error = error::ParserError::NonCompatibleType;
        //         log::error!(
        //             "Unable to store source operand to destination operand: {}",
        //             error
        //         );
        //         self.bitcode = Some(bitcode); return Err(error);
        //     }
        // }

        /* Parse alignment */
        let alignment = match record.operands.get(2) {
            Some(alignment) => 1 << (*alignment - 1),
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of store: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse volatile */
        let volatile = match record.operands.get(3) {
            Some(volatile) => *volatile != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process volatile flag of store: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let store = instruction::Instruction::Store(Store {
            pc: self.allocate_pc(),
            dst_operand,
            src_operand,
            alignment,
            volatile,
            debug_info: None,
        });
        log::debug!("{}", store);

        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function,
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to identify surrounding function of store: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let store = instruction::InstructionInternalRef::new(store);
        bitcode.instructions.push(store.clone());
        function.as_mut().add_instruction(store);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
