use std::collections::VecDeque;
use std::convert::TryFrom;
use std::fmt::Display;
use std::marker::PhantomData;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::alloca;
use crate::bitcode::bitcode;
use crate::bitcode::declare_blocks;
use crate::bitcode::function;
use crate::bitcode::load;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::bitcode::ret;
use crate::bitcode::store;
use crate::codes;
use crate::error;

use super::constant;

#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    DeclareBlocks(declare_blocks::DeclareBlocks),
    Alloca(alloca::Alloca),
    Store(store::Store),
    Load(load::Load),
    Ret(ret::Ret),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::DeclareBlocks(entry) => write!(f, "{}", entry),
            Instruction::Alloca(entry) => write!(f, "{}", entry),
            Instruction::Store(entry) => write!(f, "{}", entry),
            Instruction::Load(entry) => write!(f, "{}", entry),
            Instruction::Ret(entry) => write!(f, "{}", entry),
        }
    }
}

impl ProcessRecord<Instruction> for bitcode::Bitcode {
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Instruction>, error::JitError> {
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
                let _: PhantomData<declare_blocks::DeclareBlocks> =
                    match self.process_abbrev_record(record) {
                        Ok(declare_blocks) => declare_blocks,
                        Err(error) => {
                            log::error!("Unable to process DeclareBlocks instruction: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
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
            codes::opcode::FunctionCode::InstRet => {
                let _: PhantomData<ret::Ret> = match self.process_abbrev_record(record) {
                    Ok(declare_blocks) => declare_blocks,
                    Err(error) => {
                        log::error!("Unable to process ret instruction: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
            }
            codes::opcode::FunctionCode::InstBr => todo!("Implement InstBr for {}", record),
            codes::opcode::FunctionCode::InstSwitch => todo!("Implement InstSwitch for {}", record),
            codes::opcode::FunctionCode::InstInvoke => todo!("Implement InstInvoke for {}", record),
            codes::opcode::FunctionCode::InstUnreachable => {
                todo!("Implement InstUnreachable for {}", record)
            }
            codes::opcode::FunctionCode::InstPhi => todo!("Implement InstPhi for {}", record),
            codes::opcode::FunctionCode::InstAlloca => todo!("Implement InstAlloca for {}", record),
            codes::opcode::FunctionCode::InstLoad => {
                let _: PhantomData<load::Load> = match self.process_abbrev_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process load instruction: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
            }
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

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Instruction>, error::JitError> {
        let code = match codes::opcode::FunctionCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };

        match code {
            codes::opcode::FunctionCode::DeclareBlocks => {
                let _: PhantomData<declare_blocks::DeclareBlocks> =
                    match self.process_unabbrev_record(record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process declare_blocks instruction: {}", error);
                            return Err(error);
                        }
                    };

                return Ok(PhantomData::default());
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
                let _: PhantomData<alloca::Alloca> = match self.process_unabbrev_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process alloca instruction: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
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
                let _: PhantomData<store::Store> = match self.process_unabbrev_record(record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process store instruction: {}", error);
                        return Err(error);
                    }
                };

                return Ok(PhantomData::default());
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

impl bitcode::Bitcode {
    pub fn get_operand(&self, idx: usize) -> Result<operand::Operand, error::JitError> {
        if idx == 0 {
            let error = error::JitError::UnknownOperand;
            log::error!("Unable to get operand: {}", error);
            return Err(error);
        }
        let idx = idx - 1;

        match self.operands.get(idx) {
            Some(operand) => return Ok(operand.clone()),
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!("Unable to get operand: {}", error);
                return Err(error);
            }
        }
    }

    pub fn get_constant(&self, idx: usize) -> Result<operand::Operand, error::JitError> {
        if idx == 0 {
            let error = error::JitError::UnknownOperand;
            log::error!("Unable to get operand: {}", error);
            return Err(error);
        }

        match self.operands.get(self.operands.len() - idx - 1) {
            Some(operand) => return Ok(operand.clone()),
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!("Unable to get operand: {}", error);
                return Err(error);
            }
        }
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
