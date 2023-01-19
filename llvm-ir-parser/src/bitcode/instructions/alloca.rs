use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::instructions::instruction;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::bitcode::reference;
use crate::error;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Alloca instruction.
///
/// The `alloca` instruction allocates memory on the stack frame of the current function, which will be automatically freed upon exiting.
/// If the address space is not explicitly specified, the object is allocated in the address space described by the module-global [datalayout](crate::bitcode::blocks::module::Module) string.
///
/// # Syntax
/// ```llvm
/// <result> = alloca [inalloca] <type> [, <ty> <NumElements>] [, align <alignment>] [, addrspace(<num>)]`
/// ```
/// See [`alloca` Instruction](https://llvm.org/docs/LangRef.html#alloca-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Alloca {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Required alignment of destination operand.
    pub alignment: usize,
}

impl ProgramCounter for Alloca {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for Alloca {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Alloca {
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

impl TerminatorInstruction for Alloca {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Alloca {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Alloca {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for Alloca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        /* Try to evaluate source operand */
        let src_operand_value = match &self.src_operand {
            operand::Operand::Constant(constant) => match &*constant.as_ref() {
                constant::Constant::Integer { value, .. } => Some(*value),
                _ => panic!("Source operand must be constant integer value!"),
            },
            _ => None,
        };

        /* Get destination pointee type */
        let dst_pointee_type = match &*self.dst_operand.typed().as_ref() {
            ty::Type::Pointer { ty, .. } => ty.clone(),
            _ => panic!("Type of destination operand must be a pointer!"),
        };

        /* Use short format */
        if let Some(value) = src_operand_value {
            if value == 1 {
                return write!(
                    f,
                    "{} = alloca {}, align {}",
                    self.dst_operand, dst_pointee_type, self.alignment
                );
            }
        }

        /* Use fallback format */
        write!(
            f,
            "{} = alloca {}, {}, align {}",
            self.dst_operand, dst_pointee_type, self.src_operand, self.alignment
        )
    }
}

impl ProcessRecord<Alloca> for bitcode::Bitcode {
    /// Process unabbreviated `alloca` record within `FUNCTION` block
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::JitError::InvalidRecordOperandNumber)
    /// * [UnknownType](crate::error::JitError::UnknownType)
    /// * [InvalidRecordOperandType](crate::error::JitError::InvalidRecordOperandType)
    /// * [UnknownFunction](crate::error::JitError::UnknownFunction)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Alloca>, error::JitError> {
        /* Parse destination type */
        let dst_type = match record.operands.get(0) {
            Some(dst_type) => *dst_type,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process destination operand type of alloca: {}",
                    error
                );
                return Err(error);
            }
        };
        let dst_type = match self.get_type(dst_type) {
            Some(dst_type) => reference::Reference::new(ty::Type::Pointer {
                ty: dst_type.clone(),
                addr_space: 0,
            }),
            None => {
                let error = error::JitError::UnknownType;
                log::error!(
                    "Unable to process destination operand type of alloca: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse source type */
        let src_type = match record.operands.get(1) {
            Some(src_type) => *src_type,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand type of alloca: {}", error);
                return Err(error);
            }
        };
        let src_type = match self.get_type(src_type) {
            Some(src_type) => src_type.clone(),
            None => {
                let error = error::JitError::UnknownType;
                log::error!("Unable to process source operand type of alloca: {}", error);
                return Err(error);
            }
        };
        match &*src_type.as_ref() {
            ty::Type::Integer { .. } => { /* Nothing to do here */ }
            _ => {
                let error = error::JitError::UnknownType;
                log::error!("Unable to evaluate source operand of alloca: {}", error);
                return Err(error);
            }
        }

        /* Parse src_operand */
        let src_operand = match record.operands.get(2) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of alloca: {}", error);
                return Err(error);
            }
        };

        let src_operand = match self.get_constant(src_operand) {
            Some(constant) => constant,
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!("Unable to process source operand of alloca: {}", error);
                return Err(error);
            }
        };

        if src_operand.as_ref().typed() != src_type {
            let error = error::JitError::InvalidRecordOperandType;
            log::error!("Unexpected source operand type: {}", error);
            return Err(error);
        }

        let src_operand = operand::Operand::Constant(src_operand);

        /* Parse alignment */
        let alignment = match record.operands.get(3) {
            Some(alignment) => 1 << (*alignment - 65),
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of alloca: {}", error);
                return Err(error);
            }
        };

        /* Allocate new (destination) local variable */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of alloca: {}",
                    error
                );
                return Err(error);
            }
        };

        let dst_operand = match function.as_mut().alloc_local_variable(dst_type.clone()) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of alloca: {}",
                    error
                );
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        self.add_operand(dst_operand.clone());

        let alloca = instruction::Instruction::Alloca(Alloca {
            pc: self.allocate_pc(),
            dst_operand,
            src_operand,
            alignment,
        });
        log::info!("{}", alloca);

        let alloca = instruction::InstructionRef::new(alloca);
        self.instructions.push(alloca.clone());
        function.as_mut().add_instruction(alloca);

        return Ok(PhantomData::default());
    }
}
