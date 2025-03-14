//! (Internal) Compare & Exchange instruction.
use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;

use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::parser;
use alloc::vec;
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

/// CompareExchange instruction.
///
/// The `cmpxchg` instruction is used to atomically modify memory. It loads a value in memory and compares it to a given value. If they are equal, it tries to store a new value into the memory.
///
/// # Syntax
/// ```llvm
/// cmpxchg [weak] [volatile] ptr <pointer>, <ty> <cmp>, <ty> <new> [syncscope("<target-scope>")] <success ordering> <failure ordering>[, align <alignment>] ; yields  { ty, i1 }
/// ```
///
/// See [`cmpxchg` Instruction](https://llvm.org/docs/LangRef.html#cmpxchg-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct CompareExchange {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Expected value.
    pub expected_value: operand::OperandInternalRef,
    /// Next value.
    pub next_value: operand::OperandInternalRef,

    /// Volatile flag.
    pub volatile: bool,
    /// Weak flag.
    pub weak: bool,

    /// Sync scope ID.
    pub ssid: parser::codes::opcode::SyncScope,
    /// Atomic ordering (in case of success).
    pub success_ordering: parser::codes::opcode::AtomicOrderingCode,
    /// Atomic ordering (in case of failure).
    pub failure_ordering: parser::codes::opcode::AtomicOrderingCode,

    /// Alignment.
    pub alignment: usize,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl CompareExchange {
    /// Create new `cmpxchg` instruction.
    pub fn new(
        src_operand: operand::OperandInternalRef,
        dst_operand: operand::OperandInternalRef,
        expected_value: operand::OperandInternalRef,
        next_value: operand::OperandInternalRef,
        volatile: bool,
        weak: bool,
        ssid: parser::codes::opcode::SyncScope,
        success_ordering: parser::codes::opcode::AtomicOrderingCode,
        failure_ordering: parser::codes::opcode::AtomicOrderingCode,
        alignment: usize,
    ) -> Self {
        Self {
            pc: 0,
            src_operand,
            dst_operand,
            expected_value,
            next_value,
            volatile,
            weak,
            ssid,
            success_ordering,
            failure_ordering,
            alignment,
            debug_info: None,
        }
    }
}

impl ProgramCounter for CompareExchange {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for CompareExchange {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for CompareExchange {
    fn is_atomic(&self) -> bool {
        true
    }
}

impl BinaryInstruction for CompareExchange {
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

impl TerminatorInstruction for CompareExchange {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for CompareExchange {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for CompareExchange {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for CompareExchange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = cmpxchg ", self.dst_operand)?;

        if self.weak {
            write!(f, "weak ")?;
        }

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(f, "ptr {}, ", self.src_operand)?;
        write!(
            f,
            "{} {}, ",
            self.expected_value.as_ref().typed(),
            self.expected_value
        )?;
        write!(
            f,
            "{} {} ",
            self.next_value.as_ref().typed(),
            self.next_value
        )?;
        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{} ", self.success_ordering)?;
        write!(f, "{}, ", self.failure_ordering)?;
        write!(f, "align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<CompareExchange> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `cmpxchg` record within `FUNCTION` block
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand).
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<CompareExchange>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of cmpxchg: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse ptr */
        let ptr = match record.operands.get(0) {
            Some(ptr) => *ptr,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read pointer of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ptr = self
            .get_or_create_operand_rev(ptr.try_into().unwrap())
            .unwrap();

        /* Parse expected_value operand */
        let expected_value = match record.operands.get(1) {
            Some(expected_value) => *expected_value,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read (expected) expectedrent value operand of cmpxchg: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let expected_value = self
            .get_or_create_operand_rev(expected_value.try_into().unwrap())
            .unwrap();

        /* Parse next_value operand */
        let next_value = match record.operands.get(2) {
            Some(next_value) => *next_value,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read (expected) next value operand of cmpxchg: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let next_value = self
            .get_or_create_operand_rev(next_value.try_into().unwrap())
            .unwrap();

        /* Parse volatile flag */
        let volatile = match record.operands.get(3) {
            Some(volatile) => *volatile != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read volatile flag of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse success-ordering flag */
        let success_ordering = match record.operands.get(4) {
            Some(success_ordering) => *success_ordering,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read success-ordering flag of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let success_ordering =
            match parser::codes::opcode::AtomicOrderingCode::try_from(success_ordering) {
                Ok(success_ordering) => success_ordering,
                Err(error) => {
                    log::error!(
                        "Unable to process success-ordering flag of cmpxchg: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        /* Parse sync scope ID flag */
        let ssid = match record.operands.get(5) {
            Some(ssid) => *ssid,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read sync scope ID of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ssid = match parser::codes::opcode::SyncScope::try_from(ssid) {
            Ok(ssid) => ssid,
            Err(error) => {
                log::error!("Unable to process sync scope ID of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse failure-ordering flag */
        let failure_ordering = match record.operands.get(6) {
            Some(failure_ordering) => *failure_ordering,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read failure-ordering flag of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let failure_ordering =
            match parser::codes::opcode::AtomicOrderingCode::try_from(failure_ordering) {
                Ok(failure_ordering) => failure_ordering,
                Err(error) => {
                    log::error!(
                        "Unable to process failure-ordering flag of cmpxchg: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        /* Parse weak flag */
        let weak = match record.operands.get(7) {
            Some(weak) => *weak != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read weak flag of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse alignment */
        let alignment = match record.operands.get(8) {
            Some(alignment) => 1 << *alignment,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read alignment of cmpxchg: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Allocate destination operand */
        let dst_type = ty::TypeInternalRef::new(ty::Type::Struct {
            name: None,
            packed: false,
            tys: vec![
                expected_value.as_ref().typed(),
                ty::TypeInternalRef::new(ty::Type::Integer { width: 1 }),
            ],
        });
        let dst_operand = match function.as_mut().alloc_local_variable(dst_type) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of cmpxchg: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand.clone());
        let dst_operand = self.add_operand(dst_operand);

        let cmpxchg = instruction::Instruction::CompareExchange(CompareExchange {
            pc: self.allocate_pc(),
            src_operand: ptr,
            dst_operand,
            expected_value,
            next_value,
            volatile,
            weak,
            ssid,
            success_ordering,
            failure_ordering,
            alignment,
            debug_info: None,
        });
        log::debug!("{}", cmpxchg);

        let cmpxchg = instruction::InstructionInternalRef::new(cmpxchg);
        bitcode.instructions.push(cmpxchg.clone());
        function.as_mut().add_instruction(cmpxchg);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
