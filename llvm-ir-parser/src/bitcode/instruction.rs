use std::convert::TryFrom;
use std::fmt::Display;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::alloca;
use crate::bitcode::declare_blocks;
use crate::bitcode::function;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::bitcode::store;
use crate::codes;
use crate::error;

/// (Global) Variable Information
#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    DeclareBlocks(declare_blocks::DeclareBlocks),
    Alloca(alloca::Alloca),
    Store(store::Store),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::DeclareBlocks(entry) => write!(f, "{}", entry),
            Instruction::Alloca(entry) => write!(f, "{}", entry),
            Instruction::Store(entry) => write!(f, "{}", entry),
        }
    }
}

impl
    TryFrom<(
        record::Record,
        function::FunctionRef,
        &Vec<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Instruction
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::Record,
            function::FunctionRef,
            &Vec<operand::Operand>,
            &Vec<ty::TypeRef>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let function = value.1;
        let operands = value.2;
        let types = value.3;

        match record {
            record::Record::AbbreviatedRecord(record) => {
                Instruction::try_from((record, function, operands, types))
            }
            record::Record::UnabbreviatedRecord(record) => {
                Instruction::try_from((record, function, operands, types))
            }
        }
    }
}

impl
    TryFrom<(
        record::AbbreviatedRecord,
        function::FunctionRef,
        &Vec<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Instruction
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::AbbreviatedRecord,
            function::FunctionRef,
            &Vec<operand::Operand>,
            &Vec<ty::TypeRef>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = &value.0;
        let _function = &value.1;
        let _operands = &value.2;
        let _types = value.3;

        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };
        let code = match codes::opcode::FunctionCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::opcode::FunctionCode::DeclareBlocks => {
                let declare_blocks = match declare_blocks::DeclareBlocks::try_from(value) {
                    Ok(declare_blocks) => declare_blocks,
                    Err(error) => {
                        log::error!("Unable to process DeclareBlocks instruction: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::DeclareBlocks(declare_blocks))
            }
            codes::opcode::FunctionCode::InstBinop => todo!("Implement InstBinop for {}", record),
            codes::opcode::FunctionCode::InstCast => todo!("Implement InstCast for {}", record),
            codes::opcode::FunctionCode::InstSelect => todo!("Implement InstSelect for {}", record),
            codes::opcode::FunctionCode::InstExtractElt => {
                todo!("Implement InstExtractElt for {}", record)
            }
            codes::opcode::FunctionCode::InstInsertElt => {
                todo!("Implement InstInsertElt for {}", record)
            }
            codes::opcode::FunctionCode::InstShuffleVec => {
                todo!("Implement InstShuffleVec for {}", record)
            }
            codes::opcode::FunctionCode::InstCmp => todo!("Implement InstCmp for {}", record),
            codes::opcode::FunctionCode::InstRet => todo!("Implement InstRet for {}", record),
            codes::opcode::FunctionCode::InstBr => todo!("Implement InstBr for {}", record),
            codes::opcode::FunctionCode::InstSwitch => todo!("Implement InstSwitch for {}", record),
            codes::opcode::FunctionCode::InstInvoke => todo!("Implement InstInvoke for {}", record),
            codes::opcode::FunctionCode::InstUnreachable => {
                todo!("Implement InstUnreachable for {}", record)
            }
            codes::opcode::FunctionCode::InstPhi => todo!("Implement InstPhi for {}", record),
            codes::opcode::FunctionCode::InstAlloca => todo!("Implement InstAlloca for {}", record),
            codes::opcode::FunctionCode::InstLoad => todo!("Implement InstLoad for {}", record),
            codes::opcode::FunctionCode::InstVaarg => todo!("Implement InstVaarg for {}", record),
            codes::opcode::FunctionCode::InstExtractVal => {
                todo!("Implement InstExtractVal for {}", record)
            }
            codes::opcode::FunctionCode::InstInsertVal => {
                todo!("Implement InstInsertVal for {}", record)
            }
            codes::opcode::FunctionCode::InstCmp2 => todo!("Implement InstCmp2 for {}", record),
            codes::opcode::FunctionCode::InstVselect => {
                todo!("Implement InstVselect for {}", record)
            }
            codes::opcode::FunctionCode::InstIndirectBr => {
                todo!("Implement InstIndirectBr for {}", record)
            }
            codes::opcode::FunctionCode::InstVall => todo!("Implement InstVall for {}", record),
            codes::opcode::FunctionCode::DebugLoc => todo!("Implement DebugLoc for {}", record),
            codes::opcode::FunctionCode::InstFence => todo!("Implement InstFence for {}", record),
            codes::opcode::FunctionCode::InstResume => todo!("Implement InstResume for {}", record),
            codes::opcode::FunctionCode::InstLoadAtomic => {
                todo!("Implement InstLoadAtomic for {}", record)
            }
            codes::opcode::FunctionCode::InstGep => todo!("Implement InstGep for {}", record),
            codes::opcode::FunctionCode::InstStore => todo!("Implement InstStore for {}", record),
            codes::opcode::FunctionCode::InstStoreAtomic => {
                todo!("Implement InstStoreAtomic for {}", record)
            }
            codes::opcode::FunctionCode::InstCmpxchg => {
                todo!("Implement InstCmpxchg for {}", record)
            }
            codes::opcode::FunctionCode::InstLandingPad => {
                todo!("Implement InstLandingPad for {}", record)
            }
            codes::opcode::FunctionCode::InstCleanupRet => {
                todo!("Implement InstCleanupRet for {}", record)
            }
            codes::opcode::FunctionCode::InstCatchRet => {
                todo!("Implement InstCatchRet for {}", record)
            }
            codes::opcode::FunctionCode::InstCatchPad => {
                todo!("Implement InstCatchPad for {}", record)
            }
            codes::opcode::FunctionCode::InstCleanupPad => {
                todo!("Implement InstCleanupPad for {}", record)
            }
            codes::opcode::FunctionCode::InstCatchSwitch => {
                todo!("Implement InstCatchSwitch for {}", record)
            }
            codes::opcode::FunctionCode::OperandBundle => {
                todo!("Implement OperandBundle for {}", record)
            }
            codes::opcode::FunctionCode::InstUnop => todo!("Implement InstUnop for {}", record),
            codes::opcode::FunctionCode::InstCallbr => todo!("Implement InstCallbr for {}", record),
            codes::opcode::FunctionCode::InstFreeze => todo!("Implement InstFreeze for {}", record),
            codes::opcode::FunctionCode::InstAtomicRMW => {
                todo!("Implement InstAtomicRMW for {}", record)
            }
            codes::opcode::FunctionCode::BlockaddrUsers => {
                todo!("Implement BlockaddrUsers for {}", record)
            }
        }
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        function::FunctionRef,
        &Vec<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Instruction
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::UnabbreviatedRecord,
            function::FunctionRef,
            &Vec<operand::Operand>,
            &Vec<ty::TypeRef>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = &value.0;
        let _function = &value.1;
        let _operands = &value.2;
        let _types = &value.3;

        let code = match codes::opcode::FunctionCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::opcode::FunctionCode::DeclareBlocks => {
                let declare_blocks = match declare_blocks::DeclareBlocks::try_from(value) {
                    Ok(declare_blocks) => declare_blocks,
                    Err(error) => {
                        log::error!("Unable to process declare_blocks instruction: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::DeclareBlocks(declare_blocks))
            }
            codes::opcode::FunctionCode::InstBinop => todo!("Implement InstBinop for {}", record),
            codes::opcode::FunctionCode::InstCast => todo!("Implement InstCast for {}", record),
            codes::opcode::FunctionCode::InstSelect => todo!("Implement InstSelect for {}", record),
            codes::opcode::FunctionCode::InstExtractElt => {
                todo!("Implement InstExtractElt for {}", record)
            }
            codes::opcode::FunctionCode::InstInsertElt => {
                todo!("Implement InstInsertElt for {}", record)
            }
            codes::opcode::FunctionCode::InstShuffleVec => {
                todo!("Implement InstShuffleVec for {}", record)
            }
            codes::opcode::FunctionCode::InstCmp => todo!("Implement InstCmp for {}", record),
            codes::opcode::FunctionCode::InstRet => todo!("Implement InstRet for {}", record),
            codes::opcode::FunctionCode::InstBr => todo!("Implement InstBr for {}", record),
            codes::opcode::FunctionCode::InstSwitch => todo!("Implement InstSwitch for {}", record),
            codes::opcode::FunctionCode::InstInvoke => todo!("Implement InstInvoke for {}", record),
            codes::opcode::FunctionCode::InstUnreachable => {
                todo!("Implement InstUnreachable for {}", record)
            }
            codes::opcode::FunctionCode::InstPhi => todo!("Implement InstPhi for {}", record),
            codes::opcode::FunctionCode::InstAlloca => {
                let alloca = match alloca::Alloca::try_from(value) {
                    Ok(alloca) => alloca,
                    Err(error) => {
                        log::error!("Unable to process alloca instruction: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Alloca(alloca))
            }
            codes::opcode::FunctionCode::InstLoad => todo!("Implement InstLoad for {}", record),
            codes::opcode::FunctionCode::InstVaarg => todo!("Implement InstVaarg for {}", record),
            codes::opcode::FunctionCode::InstExtractVal => {
                todo!("Implement InstExtractVal for {}", record)
            }
            codes::opcode::FunctionCode::InstInsertVal => {
                todo!("Implement InstInsertVal for {}", record)
            }
            codes::opcode::FunctionCode::InstCmp2 => todo!("Implement InstCmp2 for {}", record),
            codes::opcode::FunctionCode::InstVselect => {
                todo!("Implement InstVselect for {}", record)
            }
            codes::opcode::FunctionCode::InstIndirectBr => {
                todo!("Implement InstIndirectBr for {}", record)
            }
            codes::opcode::FunctionCode::InstVall => todo!("Implement InstVall for {}", record),
            codes::opcode::FunctionCode::DebugLoc => todo!("Implement DebugLoc for {}", record),
            codes::opcode::FunctionCode::InstFence => todo!("Implement InstFence for {}", record),
            codes::opcode::FunctionCode::InstResume => todo!("Implement InstResume for {}", record),
            codes::opcode::FunctionCode::InstLoadAtomic => {
                todo!("Implement InstLoadAtomic for {}", record)
            }
            codes::opcode::FunctionCode::InstGep => todo!("Implement InstGep for {}", record),
            codes::opcode::FunctionCode::InstStore => {
                let store = match store::Store::try_from(value) {
                    Ok(store) => store,
                    Err(error) => {
                        log::error!("Unable to process store instruction: {}", error);
                        return Err(error);
                    }
                };

                Ok(Self::Store(store))
            }
            codes::opcode::FunctionCode::InstStoreAtomic => {
                todo!("Implement InstStoreAtomic for {}", record)
            }
            codes::opcode::FunctionCode::InstCmpxchg => {
                todo!("Implement InstCmpxchg for {}", record)
            }
            codes::opcode::FunctionCode::InstLandingPad => {
                todo!("Implement InstLandingPad for {}", record)
            }
            codes::opcode::FunctionCode::InstCleanupRet => {
                todo!("Implement InstCleanupRet for {}", record)
            }
            codes::opcode::FunctionCode::InstCatchRet => {
                todo!("Implement InstCatchRet for {}", record)
            }
            codes::opcode::FunctionCode::InstCatchPad => {
                todo!("Implement InstCatchPad for {}", record)
            }
            codes::opcode::FunctionCode::InstCleanupPad => {
                todo!("Implement InstCleanupPad for {}", record)
            }
            codes::opcode::FunctionCode::InstCatchSwitch => {
                todo!("Implement InstCatchSwitch for {}", record)
            }
            codes::opcode::FunctionCode::OperandBundle => {
                todo!("Implement OperandBundle for {}", record)
            }
            codes::opcode::FunctionCode::InstUnop => todo!("Implement InstUnop for {}", record),
            codes::opcode::FunctionCode::InstCallbr => todo!("Implement InstCallbr for {}", record),
            codes::opcode::FunctionCode::InstFreeze => todo!("Implement InstFreeze for {}", record),
            codes::opcode::FunctionCode::InstAtomicRMW => {
                todo!("Implement InstAtomicRMW for {}", record)
            }
            codes::opcode::FunctionCode::BlockaddrUsers => {
                todo!("Implement BlockaddrUsers for {}", record)
            }
        }
    }
}

impl Instruction {
    pub fn get_operand(
        idx: usize,
        function: function::FunctionRef,
        operands: &Vec<operand::Operand>,
    ) -> Result<operand::Operand, error::JitError> {
        /* Search within operands table */
        if idx < operands.len() {
            return Ok(operands[idx].clone());
        }

        /* Search within parameter of function */
        let idx = idx - operands.len();
        let function = function.as_ref().borrow();
        if idx < function.parameters.len() {
            return Ok(operand::Operand::LocalVariable(
                function.parameters[idx].clone(),
            ));
        }

        /* Search within local variables of function */
        let idx = idx - function.parameters.len();
        if idx < function.local_variables.len() {
            return Ok(operand::Operand::LocalVariable(
                function.local_variables[idx].clone(),
            ));
        }

        let error = error::JitError::UnknownOperand;
        log::error!("Unable to read instruction operand: {}", error);
        Err(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionRef(Rc<Instruction>);

impl AsRef<Instruction> for InstructionRef {
    fn as_ref(&self) -> &Instruction {
        self.0.as_ref()
    }
}

impl Deref for InstructionRef {
    type Target = Instruction;

    fn deref(&self) -> &Instruction {
        self.0.deref()
    }
}

impl Display for InstructionRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl InstructionRef {
    pub fn new(ty: Instruction) -> Self {
        Self(Rc::new(ty))
    }
}
