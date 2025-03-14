//! (Internal) Load instruction.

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

/// Load instruction.
///
/// The `load` instruction is used to read from memory.
///
/// # Syntax
///
/// ```llvm
/// <result> = load [volatile] <ty>, ptr <pointer>[, align <alignment>][, !nontemporal !<nontemp_node>][, !invariant.load !<empty_node>][, !invariant.group !<empty_node>][, !nonnull !<empty_node>][, !dereferenceable !<deref_bytes_node>][, !dereferenceable_or_null !<deref_bytes_node>][, !align !<align_node>][, !noundef !<empty_node>]
/// <result> = load atomic [volatile] <ty>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>]
/// ```
///
/// See [`load` Instruction](https://llvm.org/docs/LangRef.html#load-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Load {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Required alignment of source operand.
    pub alignment: usize,
    /// Volatile flag.
    pub volatile: bool,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Load {
    /// Create new `load` instruction.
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

impl ProgramCounter for Load {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Load {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Load {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Load {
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

impl TerminatorInstruction for Load {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Load {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Load {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for Load {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = load", self.dst_operand)?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {}, {} {}, align {}",
            self.dst_operand.as_ref().typed(),
            self.src_operand.as_ref().typed(),
            self.src_operand,
            self.alignment
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Load> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated `load` record within `FUNCTION` block
    ///
    /// * `record`: Abbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [InvalidRecordOperandType](crate::error::ParserError::InvalidRecordOperandType)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Load>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse source operand */
        let src_operand_idx = match record.values.get(1) {
            Some(src_operand_idx) => src_operand_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let src_operand_idx = match src_operand_idx {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value }
            | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => value,

            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process source operand of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let src_operand =
            match self.get_or_create_operand_rev((*src_operand_idx).try_into().unwrap()) {
                Some(constant) => constant.clone(),
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!("Unable to process source operand type of load: {}", error);
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        /* Parse dst_type */
        let dst_type = match record.values.get(2) {
            Some(dst_type) => dst_type,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process destination type of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_type = match dst_type {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value }
            | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => value,

            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process destination type of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_type = match self.get_type(&mut bitcode, *dst_type) {
            Some(dst_type) => dst_type.clone(),
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!("Unable to process destination type of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Compatibility Check: Pointee type of source operand must match type of destination operand */
        // if let ty::Type::Pointer { ty, addr_space: _ } = &*src_operand.as_ref().typed().as_ref() {
        //     if *ty != dst_type {
        //         let error = error::ParserError::NonCompatibleType;
        //         log::error!(
        //             "Unable to load destination operand from source operand: {} (Got: {}, Expected: {})",
        //             error,
        //             ty,
        //             dst_type
        //         );
        //         self.bitcode = Some(bitcode); return Err(error);
        //     }
        // } else if let ty::Type::OpaquePointer { addr_space: _ } =
        //     &*src_operand.as_ref().typed().as_ref()
        // {
        //     /* Will be fine (hopefully) ... */
        // } else {
        //     let error = error::ParserError::NonCompatibleType;
        //     log::error!(
        //         "Unable to load destination operand from source operand: {}",
        //         error
        //     );
        //     self.bitcode = Some(bitcode); return Err(error);
        // }

        /* Parse alignment */
        let alignment = match record.values.get(3) {
            Some(alignment) => alignment,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let alignment = match alignment {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value }
            | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => 1 << (value - 1),

            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process alignment of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse volatile */
        let volatile = match record.values.get(4) {
            Some(volatile) => volatile,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process volatile flag of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let volatile = match volatile {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value }
            | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value != 0,

            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process destination operand of load: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let pc = self.allocate_pc();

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

        let dst_operand = match function.as_mut().alloc_local_variable(dst_type.clone()) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of load: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        let load = instruction::Instruction::Load(Load {
            pc,
            dst_operand,
            src_operand,
            alignment,
            volatile,
            debug_info: None,
        });
        log::debug!("{}", load);

        let load = instruction::InstructionInternalRef::new(load);
        bitcode.instructions.push(load.clone());
        function.as_mut().add_instruction(load);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
