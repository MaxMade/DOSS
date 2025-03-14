//! (Internal) Cast instruction.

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
    pub dst_ty: ty::TypeInternalRef,
    /// Source type.
    pub src_ty: ty::TypeInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Cast opcode
    pub opcode: codes::opcode::CastOpcode,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl CastOp {
    /// Create new `castop` instruction.
    pub fn new(
        dst_ty: ty::TypeInternalRef,
        src_ty: ty::TypeInternalRef,
        dst_operand: operand::OperandInternalRef,
        src_operand: operand::OperandInternalRef,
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

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for CastOp {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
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

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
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

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for CastOp {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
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
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<CastOp> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated `cast` record within `FUNCTION` block
    ///
    /// * `record`: Abbreviated record.
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<CastOp>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Parse source operand */
        let src_operand = match record.values.get(1) {
            Some(src_operand) => src_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to parse source operand of cast instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let src_operand = match src_operand {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to parse source operand of cast instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let src_operand = match self.get_or_create_operand_rev(src_operand.try_into().unwrap()) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!(
                    "Unable to parse source operand of cast instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let src_ty = src_operand.as_ref().typed();

        /* Parse destination type */
        let dst_ty = match record.values.get(2) {
            Some(dst_ty) => dst_ty,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to parse destination type of cast instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_ty = match dst_ty {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to parse destination type of cast instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_ty = match self.get_type(&mut bitcode, dst_ty) {
            Some(dst_ty) => dst_ty.clone(),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!(
                    "Unable to parse destination type of cast instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse opcode */
        let opcode = match record.values.get(3) {
            Some(opcode) => opcode,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to parse opcode of cast instruction: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let opcode = match opcode {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to parse opcode of cast instruction: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let opcode = match codes::opcode::CastOpcode::try_from(opcode) {
            Ok(opcode) => opcode,
            Err(error) => {
                log::error!("Unable to parse opcode of cast instruction: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* XXX: Overwrite dst_ty in case of inttoptr */
        let dst_ty = match opcode {
            codes::opcode::CastOpcode::IntToPtr => {
                ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 })
            }
            _ => dst_ty,
        };

        /* Allocate new (destination) local variable */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of cast: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_operand = match function.as_mut().alloc_local_variable(dst_ty.clone()) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of cast: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        let cast_op = instruction::Instruction::CastOp(CastOp {
            pc: self.allocate_pc(),
            dst_operand,
            src_operand,
            dst_ty,
            src_ty,
            opcode,
            debug_info: None,
        });
        log::debug!("{}", cast_op);

        let cast = instruction::InstructionInternalRef::new(cast_op);
        bitcode.instructions.push(cast.clone());
        function.as_mut().add_instruction(cast);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
