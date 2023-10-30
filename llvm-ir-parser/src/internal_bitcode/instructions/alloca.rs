//! Alloca instruction.

use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::constant;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Alloca instruction.
///
/// The `alloca` instruction allocates memory on the stack frame of the current function, which will be automatically freed upon exiting.
/// If the address space is not explicitly specified, the object is allocated in the address space described by the module-global [datalayout](crate::internal_bitcode::blocks::module::Module) string.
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
    /// Allocated type.
    pub ty: ty::TypeInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Required alignment of destination operand.
    pub alignment: usize,
}

impl Alloca {
    /// Create new `alloca` instruction.
    ///
    /// # Examples
    ///
    /// ```
    /// use llvm_ir_parser::bitcode::blocks::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::blocks::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::alloca::Alloca;
    /// use llvm_ir_parser::bitcode::operand::{Operand,OperandRef};
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    /// let ty_ptr = TypeRef::new(Type::OpaquePointer { addr_space: 0 });
    ///
    /// /* Define source operand */
    /// let const_src = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 1
    /// });
    /// let operand_src =
    ///     OperandRef::new(Operand::Constant(const_src.clone()));
    ///
    /// /* Define destination operand */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(0, ty_ptr).unwrap());
    /// let operand_dst = OperandRef::new(Operand::LocalVariable(local_var_dst));
    ///
    /// let alloca = Alloca::new(ty_i32.clone(), operand_dst, operand_src,
    /// ty_i32.as_ref().alignment());
    /// ```
    ///
    /// # Panics
    /// The type of the destination pointer, must be
    /// [`OpaquePointer`](crate::internal_bitcode::blocks::type::Type::OpaquePointer). Otherwise, this
    /// function will panic!
    pub fn new(
        ty: ty::TypeInternalRef,
        dst_operand: operand::OperandInternalRef,
        src_operand: operand::OperandInternalRef,
        alignment: usize,
    ) -> Self {
        assert!(
            &*dst_operand.as_ref().internal_typed().as_ref()
                == &ty::Type::OpaquePointer { addr_space: 0 },
            "Destination type must be an opaque pointer!"
        );

        Self {
            pc: 0,
            ty,
            dst_operand,
            src_operand,
            alignment,
        }
    }
}

impl ProgramCounter for Alloca {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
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

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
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

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Alloca {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for Alloca {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        /* Try to evaluate source operand */
        let src_operand_value = match &*self.src_operand.as_ref() {
            operand::Operand::Constant(constant) => match &*constant.as_ref() {
                constant::Constant::Integer { value, .. } => Some(*value),
                _ => panic!("Source operand must be constant integer value!"),
            },
            _ => None,
        };

        /* Use short format */
        if let Some(value) = src_operand_value {
            if value == 1 {
                return write!(
                    f,
                    "{} = alloca {}, align {}",
                    self.dst_operand, self.ty, self.alignment
                );
            }
        }

        /* Use fallback format */
        write!(
            f,
            "{} = alloca {}, {}, align {}",
            self.dst_operand, self.ty, self.src_operand, self.alignment
        )
    }
}

impl<'a> ProcessRecord<Alloca> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `alloca` record within `FUNCTION` block
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [InvalidRecordOperandType](crate::error::ParserError::InvalidRecordOperandType)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Alloca>, error::ParserError> {
        /* Parse destination type */
        let dst_type = match record.operands.get(0) {
            Some(dst_type) => *dst_type,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process destination operand type of alloca: {}",
                    error
                );
                return Err(error);
            }
        };
        let dst_type = match self.get_type(dst_type) {
            Some(dst_type) => dst_type,
            None => {
                let error = error::ParserError::UnknownType;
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
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand type of alloca: {}", error);
                return Err(error);
            }
        };
        let src_type = match self.get_type(src_type) {
            Some(src_type) => src_type.clone(),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to process source operand type of alloca: {}", error);
                return Err(error);
            }
        };
        match &*src_type.as_ref() {
            ty::Type::Integer { .. } => { /* Nothing to do here */ }
            _ => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to evaluate source operand of alloca: {}", error);
                return Err(error);
            }
        }

        /* Parse src_operand */
        let src_operand = match record.operands.get(2) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of alloca: {}", error);
                return Err(error);
            }
        };

        let src_operand = self.get_or_create_operand(src_operand);

        /* Parse alignment */
        let alignment = match record.operands.get(3) {
            Some(alignment) => 1 << (*alignment - 65),
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of alloca: {}", error);
                return Err(error);
            }
        };

        /* Allocate new (destination) local variable */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of alloca: {}",
                    error
                );
                return Err(error);
            }
        };

        let dst_operand = match function
            .as_mut()
            .alloc_local_variable(ty::TypeInternalRef::new(ty::Type::OpaquePointer {
                addr_space: 0,
            })) {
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
        let dst_operand = self.add_operand(dst_operand);

        let alloca = instruction::Instruction::Alloca(Alloca {
            pc: self.allocate_pc(),
            ty: dst_type,
            dst_operand,
            src_operand,
            alignment,
        });
        log::info!("{}", alloca);

        let alloca = instruction::InstructionInternalRef::new(alloca);
        self.instructions.push(alloca.clone());
        function.as_mut().add_instruction(alloca);

        return Ok(PhantomData::default());
    }
}
