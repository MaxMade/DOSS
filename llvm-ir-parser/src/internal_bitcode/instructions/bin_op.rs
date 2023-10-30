//! BinOp instruction.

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
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// BinOp instruction.
///
/// Binary operators are used to do most of the computation in a program.
/// They require two operands of the same type, execute an operation on them, and produce a single value.
///
/// See [Binary Operations](https://llvm.org/docs/LangRef.html#binary-operations).
#[derive(Debug, PartialEq, Eq)]
pub struct BinOp {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Left source operand.
    pub left_src_operand: operand::OperandInternalRef,
    /// Right source operand.
    pub right_src_operand: operand::OperandInternalRef,
    /// Opcode.
    pub opcode: codes::opcode::BinaryOpcode,
    /// Signal error upon signed overflow.
    pub poison_signed_overflow: bool,
    /// Signal error upon unsigned overflow.
    pub poison_unsigned_overflow: bool,
    /// Signal error upon non-exect match.
    pub poison_non_exact: bool,
}

impl BinOp {
    /// Create new `binop` instruction.
    ///
    /// # Example
    ///
    /// ```
    /// use llvm_ir_parser::bitcode::blocks::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::blocks::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::bin_op::BinOp;
    /// use llvm_ir_parser::bitcode::operand::{Operand,OperandRef};
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    /// use llvm_ir_parser::parser::codes::opcode::BinaryOpcode;
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    ///
    /// /* Define left source operand
    ///  *
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_left_src = LocalVariableRef::new(LocalVariable::new(0, ty_i32.clone()).unwrap());
    /// let operand_left_src = OperandRef::new(Operand::LocalVariable(local_var_left_src));
    ///
    /// /* Define right source operand
    ///  *
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_right_src = LocalVariableRef::new(LocalVariable::new(0, ty_i32.clone()).unwrap());
    /// let operand_right_src = OperandRef::new(Operand::LocalVariable(local_var_right_src));
    ///
    /// /* Define destination source operand
    ///  */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(0, ty_i32.clone()).unwrap());
    /// let operand_dst = OperandRef::new(Operand::LocalVariable(local_var_dst));
    ///
    /// let bin_op_add = BinOp::new(operand_dst, operand_left_src, operand_right_src,
    ///     BinaryOpcode::Add, false, false, false);
    /// ```
    ///
    /// # Panics
    /// This function will panic, if the types of the left source operand, right source operand and
    /// destination operand will not match!
    pub fn new(
        dst_operand: operand::OperandInternalRef,
        left_src_operand: operand::OperandInternalRef,
        right_src_operand: operand::OperandInternalRef,
        opcode: codes::opcode::BinaryOpcode,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Self {
        assert!(
            &*dst_operand.as_ref().internal_typed().as_ref()
                == &*right_src_operand.as_ref().internal_typed().as_ref()
        );
        assert!(
            &*dst_operand.as_ref().internal_typed().as_ref()
                == &*right_src_operand.as_ref().internal_typed().as_ref()
        );

        Self {
            pc: 0,
            dst_operand,
            left_src_operand,
            right_src_operand,
            opcode,
            poison_signed_overflow,
            poison_unsigned_overflow,
            poison_non_exact,
        }
    }
}

impl ProgramCounter for BinOp {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl AtomicInstruction for BinOp {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for BinOp {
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

impl UnaryInstruction for BinOp {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl TerminatorInstruction for BinOp {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl HasDestinationOperand for BinOp {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for BinOp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.dst_operand)?;
        write!(f, " = {}", self.opcode)?;
        if self.poison_unsigned_overflow {
            write!(f, " nuw")?;
        }
        if self.poison_signed_overflow {
            write!(f, " nsw")?;
        }
        if self.poison_non_exact {
            write!(f, " exact")?;
        }
        write!(f, " {}", self.dst_operand.as_ref().internal_typed())?;
        write!(f, " {}", self.left_src_operand)?;
        write!(f, ", {}", self.right_src_operand)
    }
}

impl<'a> ProcessRecord<BinOp> for bitcode_reader::BitcodeReader<'a> {
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<PhantomData<BinOp>, error::ParserError> {
        /* Parse left_src_operand */
        let left_src_operand_idx = match record.values.get(1) {
            Some(left_src_operand_idx) => left_src_operand_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process left source operand of binOp: {}", error);
                return Err(error);
            }
        };

        let left_src_operand_idx = match left_src_operand_idx {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process left source operand of binOp: {}", error);
                return Err(error);
            }
        };

        let left_src_operand =
            match self.get_or_create_operand_rev(left_src_operand_idx.try_into().unwrap()) {
                Some(constant) => constant,
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!("Unable to process left source operand of binOp: {}", error);
                    return Err(error);
                }
            };

        /* Parse right_src_operand */
        let right_src_operand_idx = match record.values.get(2) {
            Some(right_src_operand_idx) => right_src_operand_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process right source operand of binOp: {}", error);
                return Err(error);
            }
        };

        let right_src_operand_idx = match right_src_operand_idx {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process right source operand of binOp: {}", error);
                return Err(error);
            }
        };

        let right_src_operand =
            match self.get_or_create_operand_rev(right_src_operand_idx.try_into().unwrap()) {
                Some(constant) => constant,
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!("Unable to process right source operand of binOp: {}", error);
                    return Err(error);
                }
            };

        // /* Check types */
        // if left_src_operand.as_ref().typed() != right_src_operand.as_ref().typed() {
        //     let error = error::ParserError::NonCompatibleType;
        //     log::error!(
        //         "Unable to process source operands of binOp: {} ({} and {})",
        //         error,
        //         left_src_operand.as_ref().typed(),
        //         right_src_operand.as_ref().typed()
        //     );
        //     return Err(error);
        // }

        /* Parse opcode */
        let opcode = match record.values.get(3) {
            Some(opcode) => opcode,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process opcode of binOp: {}", error);
                return Err(error);
            }
        };

        let opcode = match opcode {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to process opcode of binOp: {}", error);
                return Err(error);
            }
        };

        let opcode = match codes::opcode::BinaryOpcode::try_from(opcode) {
            Ok(opcode) => opcode,
            Err(error) => {
                log::error!("Unable to process opcode of binOp: {}", error);
                return Err(error);
            }
        };

        /* Parse (optional) flags */
        let mut poison_signed_overflow = false;
        let mut poison_unsigned_overflow = false;
        let mut poison_non_exact = false;
        match opcode {
            codes::opcode::BinaryOpcode::Add
            | codes::opcode::BinaryOpcode::Sub
            | codes::opcode::BinaryOpcode::Mul
            | codes::opcode::BinaryOpcode::Shl => {
                if let Some(flag) = record.values.get(4) {
                    let flag = match flag {
                        record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                        record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to process opcode of binOp: {}", error);
                            return Err(error);
                        }
                    };

                    if (flag & (1 << codes::opcode::BinOpOverflowFlag::NoSignedWrap as usize)) != 0
                    {
                        poison_signed_overflow = true;
                    } else if (flag
                        & (1 << codes::opcode::BinOpOverflowFlag::NoUnsignedWrap as usize))
                        != 0
                    {
                        poison_unsigned_overflow = true;
                    }
                }
            }
            codes::opcode::BinaryOpcode::Udiv
            | codes::opcode::BinaryOpcode::Sdiv
            | codes::opcode::BinaryOpcode::Lshr
            | codes::opcode::BinaryOpcode::Ashr => {
                if let Some(flag) = record.values.get(4) {
                    let flag = match flag {
                        record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                        record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                        record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                        _ => {
                            let error = error::ParserError::InvalidRecordOperandType;
                            log::error!("Unable to process opcode of binOp: {}", error);
                            return Err(error);
                        }
                    };

                    if (flag & (1 << codes::opcode::BinOpExactFlag::Exact as usize)) != 0 {
                        poison_non_exact = true;
                    }
                }
            }
            _ => { /* Nothing to do here */ }
        };

        /* Allocate new (destination) local variable */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of load: {}",
                    error
                );
                return Err(error);
            }
        };

        let dst_operand = match function
            .as_mut()
            .alloc_local_variable(left_src_operand.as_ref().internal_typed())
        {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of icmp: {}",
                    error
                );
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand.clone());
        let dst_operand = self.add_operand(dst_operand);

        let bin_op = instruction::Instruction::BinOp(BinOp {
            pc: self.allocate_pc(),
            dst_operand,
            left_src_operand,
            right_src_operand,
            opcode,
            poison_signed_overflow,
            poison_unsigned_overflow,
            poison_non_exact,
        });
        log::info!("{}", bin_op);

        let bin_op = instruction::InstructionInternalRef::new(bin_op);
        self.instructions.push(bin_op.clone());
        function.as_mut().add_instruction(bin_op);

        return Ok(PhantomData::default());
    }
}
