use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::instructions::instruction;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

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
    pub dst_operand: operand::Operand,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Required alignemnt for destination operand.
    pub alignment: usize,
    /// Volatile flag.
    pub volatile: bool,
}

impl ProgramCounter for Store {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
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

    fn get_left_operand(&self) -> operand::Operand {
        panic!()
    }

    fn get_right_operand(&self) -> operand::Operand {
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

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Store {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::Operand {
        panic!();
    }
}

impl Display for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "store")?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {} {}, {} {}, align {}",
            self.src_operand.typed(),
            self.src_operand,
            self.dst_operand.typed(),
            self.dst_operand,
            self.alignment
        )
    }
}

impl ProcessRecord<Store> for bitcode::Bitcode {
    /// Process unabbreviated `store` record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::JitError::InvalidRecordOperandNumber)
    /// * [UnknownOperand](crate::error::JitError::UnknownOperand)
    /// * [UnknownFunction](crate::error::JitError::UnknownFunction)
    /// * [NonCompatibleType](crate::error::JitError::NonCompatibleType)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Store>, error::JitError> {
        /* Parse destination operand */
        let dst_operand = match record.operands.get(0) {
            Some(dst_operand) => *dst_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process destination operand of store: {}", error);
                return Err(error);
            }
        };
        let dst_operand = match self.get_operand(dst_operand) {
            Ok(dst_operand) => dst_operand.clone(),
            Err(error) => {
                log::error!(
                    "Unable to process destination operand type of store: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse src_operand */
        let src_operand = match record.operands.get(1) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of store: {}", error);
                return Err(error);
            }
        };

        let mut src_operand = match self.get_operand(src_operand) {
            Ok(src_operand) => src_operand.clone(),
            Err(error) => {
                log::error!("Unable to process source operand of store: {}", error);
                return Err(error);
            }
        };

        /* Compatibility Check: Pointee type of destination operand must match type of source operand */
        if let ty::Type::Pointer { ty, addr_space: _ } = &*dst_operand.typed().as_ref() {
            /* XXX: LLVM might generate instructions with implicit type casts as part of its
             * operands, such as:
             * `store i8* inttoptr (i64 42 to i8*), i8** %9, align 8`
             * For more details, see tests_inputs/main_fake_init/test.ll.
             *
             * For convenience, the bitcode parser will introduce an fresh local variable for this
             * expression.
             */
            if let operand::Operand::Constant(constant) = &src_operand.clone() {
                if let constant::Constant::CeCast { .. } = &*constant.as_ref() {
                    let cast_instruction =
                        match self.convert_implicit_cast(constant.clone(), ty.clone()) {
                            Ok(cast_instruction) => cast_instruction,
                            Err(error) => {
                                log::error!(
                                "Unable to convert constant cast to explicit cast instruction: {}",
                                error
                            );
                                return Err(error);
                            }
                        };

                    match &*cast_instruction.as_ref() {
                        instruction::Instruction::CastOp(cast_instruction) => {
                            /* Update parameter */
                            src_operand = cast_instruction.dst_operand.clone();
                        }
                        _ => panic!("Result of Bitcode::convert_implicit_cast must be CastOp"),
                    };
                };
            }

            if *ty != src_operand.typed() {
                let error = error::JitError::NonCompatibleType;
                log::error!(
                    "Unable to store source operand to destination operand: {}",
                    error
                );
                return Err(error);
            }
        } else {
            match dst_operand {
                operand::Operand::GlobalVariable(_) => { /* Stores to global variables are fine! */
                }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::error!(
                        "Unable to store source operand to destination operand: {}",
                        error
                    );
                    return Err(error);
                }
            };
        }

        /* Parse alignment */
        let alignment = match record.operands.get(2) {
            Some(alignment) => 1 << (*alignment - 1),
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of store: {}", error);
                return Err(error);
            }
        };

        /* Parse volatile */
        let volatile = match record.operands.get(3) {
            Some(volatile) => *volatile != 0,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process volatile flag of store: {}", error);
                return Err(error);
            }
        };

        let store = instruction::Instruction::Store(Store {
            pc: self.allocate_pc(),
            dst_operand,
            src_operand,
            alignment,
            volatile,
        });
        log::info!("{}", store);

        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function,
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!(
                    "Unable to identify surrounding function of store: {}",
                    error
                );
                return Err(error);
            }
        };

        let store = instruction::InstructionRef::new(store);
        self.instructions.push(store.clone());
        function.as_mut().add_instruction(store);

        return Ok(PhantomData::default());
    }
}
