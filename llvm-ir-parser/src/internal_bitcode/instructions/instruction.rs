//! (Internal) Summary of all Instructions.

use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::instructions::alloca;
use crate::internal_bitcode::instructions::atomicfence;
use crate::internal_bitcode::instructions::atomicload;
use crate::internal_bitcode::instructions::atomicrmw;
use crate::internal_bitcode::instructions::atomicstore;
use crate::internal_bitcode::instructions::bin_op;
use crate::internal_bitcode::instructions::br;
use crate::internal_bitcode::instructions::call;
use crate::internal_bitcode::instructions::cast_op;
use crate::internal_bitcode::instructions::cmpxchg;
use crate::internal_bitcode::instructions::debug_loc::DebugLoc;
use crate::internal_bitcode::instructions::declare_blocks;
use crate::internal_bitcode::instructions::extract_val;
use crate::internal_bitcode::instructions::gep;
use crate::internal_bitcode::instructions::icmp;
use crate::internal_bitcode::instructions::load;
use crate::internal_bitcode::instructions::phi;
use crate::internal_bitcode::instructions::ret;
use crate::internal_bitcode::instructions::select;
use crate::internal_bitcode::instructions::store;
use crate::internal_bitcode::instructions::unreachable;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;
use crate::parser::codes;

use super::switch;

/// Instruction abstraction.
///
/// The `Instruction` enum contains an entry for each LLVM IR instruction.
///
/// For further information, see [Instruction Reference](https://llvm.org/docs/LangRef.html#instruction-reference).
#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    /// The `alloca` instruction allocates memory on the stack frame of the current function, which will be automatically released when this function returns to its caller.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// <result> = alloca [inalloca] <type> [, <ty> <NumElements>] [, align <alignment>] [, addrspace(<num>)] ; yields type addrspace(num)*:result
    /// ```
    ///
    /// See [`alloca` Instruction](https://llvm.org/docs/LangRef.html#alloca-instruction).
    Alloca(alloca::Alloca),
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
    Store(store::Store),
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
    Load(load::Load),
    /// The `ret` instruction is used to return control flow (with an optionally value) to the caller.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// ret <type> <value>       ; Return a value from a non-void function
    /// ret void                 ; Return from void function
    /// ```
    /// See [`ret` Instruction](https://llvm.org/docs/LangRef.html#ret-instruction).
    Ret(ret::Ret),
    /// The `call` instruction represents a simple function call.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// <result> = [tail | musttail | notail ] call [fast-math flags] [cconv] [ret attrs] [addrspace(<num>)]
    ///            <ty>|<fnty> <fnptrval>(<function args>) [fn attrs] [ operand bundles ]
    /// ```
    /// See [`call` Instruction](https://llvm.org/docs/LangRef.html#call-instruction).
    Call(call::Call),
    /// ICmp instruction.
    ///
    /// The ‘icmp’ instruction returns a boolean value or a vector of boolean values based on comparison of its two integer, integer vector, pointer, or pointer vector operands.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// <result> = icmp <cond> <ty> <op1>, <op2>
    /// ```
    ///
    /// See [`icmp` Instruction](https://llvm.org/docs/LangRef.html#icmp-instruction).
    ICmp(icmp::ICmp),
    /// Br instruction.
    ///
    /// The `br` instruction is used to cause control flow to transfer to a different basic block in
    /// the current function. There are two forms of this instruction, corresponding to a conditional
    /// branch and an unconditional branch.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// br i1 <cond>, label <iftrue>, label <iffalse>
    /// br label <dest>
    /// ```
    ///
    /// See [`br` Instruction](https://llvm.org/docs/LangRef.html#br-instruction).
    Br(br::Br),
    /// BinOp instruction.
    ///
    /// Binary operators are used to do most of the computation in a program.
    /// They require two operands of the same type, execute an operation on them, and produce a single value.
    ///
    /// See [Binary Operations](https://llvm.org/docs/LangRef.html#binary-operations).
    BinOp(bin_op::BinOp),
    /// Cast instruction.
    ///
    /// # `trunc` instruction.
    ///
    /// The `trunc` instruction truncates its operand to the type ty2.
    ///
    /// ## Syntax
    ///
    /// ```llvm
    /// <result> = trunc <ty> <value> to <ty2>
    /// ```
    ///
    /// # `zext` instruction.
    ///
    /// The `zext` instruction zero extends its operand to type ty2.
    ///
    /// ## Syntax
    ///
    /// ```llvm
    /// <result> = zext <ty> <value> to <ty2>
    /// ```
    ///
    /// # `sext` instruction.
    ///
    /// The `sext` instruction sign extends its operand to type ty2.
    ///
    /// ## Syntax
    ///
    /// ```llvm
    /// <result> = sext <ty> <value> to <ty2>
    /// ```
    ///
    /// # `ptrtoint` instruction.
    ///
    /// The `ptrtoint` instruction converts the pointer or a vector of pointers value to the integer (or vector of integers) type ty2.
    ///
    /// ## Syntax
    ///
    /// ```llvm
    /// <result> = ptrtoint <ty> <value> to <ty2>
    /// ```
    ///
    /// # `inttoptr` instruction.
    ///
    /// The `inttoptr` instruction converts an integer value to a pointer type, ty2.
    ///
    /// ## Syntax
    ///
    /// ```llvm
    /// <result> = inttoptr <ty> <value> to <ty2>
    /// ```
    ///
    /// # `bitcast` instruction.
    ///
    /// The `bitcast` instruction converts value to type ty2 without changing any bits.
    ///
    /// ## Syntax
    ///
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
    CastOp(cast_op::CastOp),
    /// Gep instruction.
    ///
    /// The `getelementptr` instruction is used to get the address of a subelement of an aggregate data structure.
    /// It performs address calculation only and does not access memory.
    /// The instruction can also be used to calculate a vector of such addresses.
    ///
    /// # Syntax
    /// ```llvm
    /// <result> = getelementptr <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
    /// <result> = getelementptr inbounds <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
    /// <result> = getelementptr <ty>, <N x ptr> <ptrval>, [inrange] <vector index type> <idx>
    /// ```
    ///
    /// See [`getelementptr` Instruction](https://llvm.org/docs/LangRef.html#getelementptr-instruction).
    Gep(gep::Gep),
    /// Phi instruction
    ///
    /// The `phi` instruction is used to implement the φ node in the SSA graph representing the function.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// <result> = phi [fast-math-flags] <ty> [ <val0>, <label0>], ...
    /// ```
    ///
    /// See [`phi` Instruction](https://llvm.org/docs/LangRef.html#phi-instruction).
    Phi(phi::Phi),
    /// Switch instruction
    ///
    /// The 'switch' instruction uses three parameters: an integer comparison value 'value', a default
    /// 'label' destination, and an array of pairs of comparison value constants and 'label's. The
    /// table is not allowed to contain duplicate constant entries.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// switch <intty> <value>, label <defaultdest> [ <intty> <val>, label <dest> ... ]
    /// ```
    ///
    /// See [`switch` Instruction](https://llvm.org/docs/LangRef.html#switch-instruction).
    Switch(switch::Switch),
    /// Switch instruction
    ///
    /// The 'switch' instruction uses three parameters: an integer comparison value 'value', a default
    /// 'label' destination, and an array of pairs of comparison value constants and 'label's. The
    /// table is not allowed to contain duplicate constant entries.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// switch <intty> <value>, label <defaultdest> [ <intty> <val>, label <dest> ... ]
    /// ```
    ///
    /// See [`switch` Instruction](https://llvm.org/docs/LangRef.html#switch-instruction).
    Unreachable(unreachable::Unreachable),
    /// (V)Select instruction
    ///
    /// The 'select' instruction is used to choose one value based on a condition, without IR-level branching.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// <result> = select [fast-math flags] selty <cond>, <ty> <val1>, <ty> <val2>
    /// ```
    ///
    /// See [`select` Instruction](https://llvm.org/docs/LangRef.html#select-instruction).
    Select(select::Select),
    /// ExtractValue instruction.
    ///
    /// The `extractvalue` instruction extracts the value of a member field from an aggregate value.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// <result> = extractvalue <aggregate type> <val>, <idx>{, <idx>}*
    /// ```
    ///
    /// See [`extractvalue` Instruction](https://llvm.org/docs/LangRef.html#extractvalue-instruction).
    ExtractValue(extract_val::ExtractValue),
    /// CompareExchange instruction.
    ///
    /// The `cmpxchg` instruction is used to atomically modify memory. It loads a value in memory and compares it to a given value. If they are equal, it tries to store a new value into the memory.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// cmpxchg [weak] [volatile] ptr <pointer>, <ty> <cmp>, <ty> <new> [syncscope("<target-scope>")] <success ordering> <failure ordering>[, align <alignment>] ; yields  { ty, i1 }
    /// ```
    ///
    /// See [`cmpxchg` Instruction](https://llvm.org/docs/LangRef.html#cmpxchg-instruction).
    CompareExchange(cmpxchg::CompareExchange),
    /// Atomic Fence Instruction.
    ///
    /// The ‘fence’ instruction is used to introduce happens-before edges between operations.
    ///
    /// # Syntax
    /// ```llvm
    /// fence [syncscope("<target-scope>")] <ordering>  ; yields void
    /// ```
    ///
    /// See [`fence` Instruction](https://llvm.org/docs/LangRef.html#fence-instruction).
    AtomicFence(atomicfence::AtomicFence),
    /// Atomic Read-Modify-Write instruction.
    ///
    /// The `atomicrmw` instruction is used to atomically modify memory.
    ///
    /// # Syntax
    ///
    /// ```llvm
    /// atomicrmw [volatile] <operation> ptr <pointer>, <ty> <value> [syncscope("<target-scope>")] <ordering>[, align <alignment>]
    /// ```
    ///
    /// See [`atomicrmw` Instruction](https://llvm.org/docs/LangRef.html#cmpxchg-instruction).
    AtomicRMW(atomicrmw::AtomicRMW),
    /// Atomic Load Instruction.
    ///
    /// The `store atomic` instruction is used to atomically write memory.
    ///
    /// # Syntax
    /// ```llvm
    /// store atomic [volatile] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>] ; yields void
    /// ```
    ///
    /// See [`load` Instruction](https://llvm.org/docs/LangRef.html#load-instruction).
    AtomicLoad(atomicload::AtomicLoad),
    /// Atomic Store Instruction.
    ///
    /// The `store atomic` instruction is used to atomically write memory.
    ///
    /// # Syntax
    /// ```llvm
    /// store atomic [volatile] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>] ; yields void
    /// ```
    ///
    /// See [`store` Instruction](https://llvm.org/docs/LangRef.html#store-instruction).
    AtomicStore(atomicstore::AtomicStore),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Alloca(entry) => write!(f, "{}", entry),
            Instruction::Store(entry) => write!(f, "{}", entry),
            Instruction::Load(entry) => write!(f, "{}", entry),
            Instruction::Ret(entry) => write!(f, "{}", entry),
            Instruction::Call(entry) => write!(f, "{}", entry),
            Instruction::ICmp(entry) => write!(f, "{}", entry),
            Instruction::Br(entry) => write!(f, "{}", entry),
            Instruction::BinOp(entry) => write!(f, "{}", entry),
            Instruction::CastOp(entry) => write!(f, "{}", entry),
            Instruction::Gep(entry) => write!(f, "{}", entry),
            Instruction::Phi(entry) => write!(f, "{}", entry),
            Instruction::Switch(entry) => write!(f, "{}", entry),
            Instruction::Unreachable(entry) => write!(f, "{}", entry),
            Instruction::Select(entry) => write!(f, "{}", entry),
            Instruction::ExtractValue(entry) => write!(f, "{}", entry),
            Instruction::CompareExchange(entry) => write!(f, "{}", entry),
            Instruction::AtomicFence(entry) => write!(f, "{}", entry),
            Instruction::AtomicRMW(entry) => write!(f, "{}", entry),
            Instruction::AtomicLoad(entry) => write!(f, "{}", entry),
            Instruction::AtomicStore(entry) => write!(f, "{}", entry),
        }
    }
}

impl<'a> ProcessRecord<Instruction> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated record within `FUNCTION` block
    ///
    /// Each record of the `FUNCTION` represents an single instruction. Depending on the found
    /// code, the appropriate `process_abbrev_record` or `process_unabbrev_record` (e.g.
    /// `ProcessRecord<Alloca>`) will be invoked.
    ///
    /// * `record`: Abbreviated record.
    fn process_abbrev_record(
        &mut self,
        bitcode: &mut Bitcode,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Instruction>, error::ParserError> {
        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of constant entry: {}", error);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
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
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(declare_blocks) => declare_blocks,
                        Err(error) => {
                            log::error!("Unable to process DeclareBlocks instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstBinop => {
                let _: PhantomData<bin_op::BinOp> =
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process load instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstCast => {
                let _: PhantomData<cast_op::CastOp> =
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process cast instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstSelect => todo!("Implement InstSelect for {}", record),
            codes::opcode::FunctionCode::InstExtractElt => {
                todo!("Implement InstExtractElt for {}", record);
            }
            codes::opcode::FunctionCode::InstInsertElt => {
                todo!("Implement InstInsertElt for {}", record);
            }
            codes::opcode::FunctionCode::InstShuffleVec => {
                todo!("Implement InstShuffleVec for {}", record);
            }
            codes::opcode::FunctionCode::InstCmp => todo!("Implement InstCmp for {}", record),
            codes::opcode::FunctionCode::InstRet => {
                let _: PhantomData<ret::Ret> = match self.process_abbrev_record(bitcode, record) {
                    Ok(declare_blocks) => declare_blocks,
                    Err(error) => {
                        log::error!("Unable to process ret instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::InstBr => todo!("Implement InstBr for {}", record),
            codes::opcode::FunctionCode::InstSwitch => todo!("Implement InstSwitch for {}", record),
            codes::opcode::FunctionCode::InstInvoke => todo!("Implement InstInvoke for {}", record),
            codes::opcode::FunctionCode::InstUnreachable => {
                let _: PhantomData<unreachable::Unreachable> =
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(unreachable) => unreachable,
                        Err(error) => {
                            log::error!("Unable to process unreachable instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstPhi => todo!("Implement InstPhi for {}", record),
            codes::opcode::FunctionCode::InstAlloca => todo!("Implement InstAlloca for {}", record),
            codes::opcode::FunctionCode::InstLoad => {
                let _: PhantomData<load::Load> = match self.process_abbrev_record(bitcode, record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process load instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::InstVaarg => todo!("Implement InstVaarg for {}", record),
            codes::opcode::FunctionCode::InstExtractVal => {
                todo!("Implement InstExtractVal for {}", record);
            }
            codes::opcode::FunctionCode::InstInsertVal => {
                todo!("Implement InstInsertVal for {}", record);
            }
            codes::opcode::FunctionCode::InstCmp2 => todo!("Implement InstCmp2 for {}", record),
            codes::opcode::FunctionCode::InstVselect => {
                todo!("Implement InstVselect for {}", record);
            }
            codes::opcode::FunctionCode::InstIndirectBr => {
                todo!("Implement InstIndirectBr for {}", record);
            }
            codes::opcode::FunctionCode::InstCall => todo!("Implement InstCall for {}", record),
            codes::opcode::FunctionCode::DebugLocAgain | codes::opcode::FunctionCode::DebugLoc => {
                if !self.ignore_metadata {
                    todo!("Implement DebugLoc for {}", record);
                }
            }
            codes::opcode::FunctionCode::InstFence => {
                let _: PhantomData<atomicfence::AtomicFence> =
                    match self.process_abbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process getelementptr instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstResume => todo!("Implement InstResume for {}", record),
            codes::opcode::FunctionCode::InstLoadAtomic => {
                todo!("Implement InstLoadAtomic for {}", record);
            }
            codes::opcode::FunctionCode::InstGep => {
                let _: PhantomData<gep::Gep> = match self.process_abbrev_record(bitcode, record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process getelementptr instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::InstStore => todo!("Implement InstStore for {}", record),
            codes::opcode::FunctionCode::InstStoreAtomic => {
                todo!("Implement InstStoreAtomic for {}", record);
            }
            codes::opcode::FunctionCode::InstCmpxchg => {
                todo!("Implement InstCmpxchg for {}", record);
            }
            codes::opcode::FunctionCode::InstLandingPad => {
                todo!("Implement InstLandingPad for {}", record);
            }
            codes::opcode::FunctionCode::InstCleanupRet => {
                todo!("Implement InstCleanupRet for {}", record);
            }
            codes::opcode::FunctionCode::InstCatchRet => {
                todo!("Implement InstCatchRet for {}", record);
            }
            codes::opcode::FunctionCode::InstCatchPad => {
                todo!("Implement InstCatchPad for {}", record);
            }
            codes::opcode::FunctionCode::InstCleanupPad => {
                todo!("Implement InstCleanupPad for {}", record);
            }
            codes::opcode::FunctionCode::InstCatchSwitch => {
                todo!("Implement InstCatchSwitch for {}", record);
            }
            codes::opcode::FunctionCode::OperandBundle => {
                todo!("Implement OperandBundle for {}", record);
            }
            codes::opcode::FunctionCode::InstUnop => todo!("Implement InstUnop for {}", record),
            codes::opcode::FunctionCode::InstCallbr => todo!("Implement InstCallbr for {}", record),
            codes::opcode::FunctionCode::InstFreeze => todo!("Implement InstFreeze for {}", record),
            codes::opcode::FunctionCode::InstAtomicRMW => {
                todo!("Implement InstAtomicRMW for {}", record);
            }
            codes::opcode::FunctionCode::BlockaddrUsers => {
                todo!("Implement BlockaddrUsers for {}", record);
            }
        }

        return Ok(PhantomData::default());
    }

    /// Process unabbreviated record within `FUNCTION` block
    ///
    /// Each record of the `FUNCTION` represents an single instruction. Depending on the found
    /// code, the appropriate `process_abbrev_record` or `process_unabbrev_record` (e.g.
    /// `ProcessRecord<Alloca>`) will be invoked.
    ///
    /// * `record`: Unabbreviated record.
    fn process_unabbrev_record(
        &mut self,
        bitcode: &mut Bitcode,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Instruction>, error::ParserError> {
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
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process declare_blocks instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstBinop => todo!("Implement InstBinop for {}", record),
            codes::opcode::FunctionCode::InstCast => todo!("Implement InstCast for {}", record),
            codes::opcode::FunctionCode::InstSelect => todo!("Implement InstSelect for {}", record),
            codes::opcode::FunctionCode::InstExtractElt => {
                todo!("Implement InstExtractElt for {}", record);
            }
            codes::opcode::FunctionCode::InstInsertElt => {
                todo!("Implement InstInsertElt for {}", record);
            }
            codes::opcode::FunctionCode::InstShuffleVec => {
                todo!("Implement InstShuffleVec for {}", record);
            }
            codes::opcode::FunctionCode::InstCmp => todo!("Implement InstCmp for {}", record),
            codes::opcode::FunctionCode::InstRet => todo!("Implement InstRet for {}", record),
            codes::opcode::FunctionCode::InstBr => {
                let _: PhantomData<br::Br> = match self.process_unabbrev_record(bitcode, record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process br instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::InstSwitch => {
                let _: PhantomData<switch::Switch> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process ret instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstInvoke => todo!("Implement InstInvoke for {}", record),
            codes::opcode::FunctionCode::InstUnreachable => {
                todo!("Implement InstUnreachable for {}", record);
            }
            codes::opcode::FunctionCode::InstPhi => {
                let _: PhantomData<phi::Phi> = match self.process_unabbrev_record(bitcode, record) {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process phi instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::InstAlloca => {
                let _: PhantomData<alloca::Alloca> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process alloca instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstLoad => todo!("Implement InstLoad for {}", record),
            codes::opcode::FunctionCode::InstVaarg => todo!("Implement InstVaarg for {}", record),
            codes::opcode::FunctionCode::InstExtractVal => {
                let _: PhantomData<extract_val::ExtractValue> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process extractvalue instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstInsertVal => {
                todo!("Implement InstInsertVal for {}", record);
            }
            codes::opcode::FunctionCode::InstCmp2 => {
                let _: PhantomData<icmp::ICmp> = match self.process_unabbrev_record(bitcode, record)
                {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process imcp instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::InstVselect => {
                let _: PhantomData<select::Select> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process select instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstIndirectBr => {
                todo!("Implement InstIndirectBr for {}", record);
            }
            codes::opcode::FunctionCode::InstCall => {
                let _: PhantomData<call::Call> = match self.process_unabbrev_record(bitcode, record)
                {
                    Ok(marker) => marker,
                    Err(error) => {
                        log::error!("Unable to process call instruction: {}", error);
                        return Err(error);
                    }
                };
            }
            codes::opcode::FunctionCode::DebugLocAgain | codes::opcode::FunctionCode::DebugLoc => {
                if !self.ignore_metadata {
                    let _: PhantomData<DebugLoc> =
                        match self.process_unabbrev_record(bitcode, record) {
                            Ok(marker) => marker,
                            Err(error) => {
                                log::error!("Unable to process DebugLoc instruction: {}", error);
                                return Err(error);
                            }
                        };
                }
            }
            codes::opcode::FunctionCode::InstFence => {
                let _: PhantomData<atomicfence::AtomicFence> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process atomic load instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstResume => todo!("Implement InstResume for {}", record),
            codes::opcode::FunctionCode::InstLoadAtomic => {
                let _: PhantomData<atomicload::AtomicLoad> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process atomic load instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstGep => todo!("Implement InstGep for {}", record),
            codes::opcode::FunctionCode::InstStore => {
                let _: PhantomData<store::Store> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process store instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstStoreAtomic => {
                let _: PhantomData<atomicstore::AtomicStore> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process atomic store instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstCmpxchg => {
                let _: PhantomData<cmpxchg::CompareExchange> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process cmpxchg instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::InstLandingPad => {
                todo!("Implement InstLandingPad for {}", record);
            }
            codes::opcode::FunctionCode::InstCleanupRet => {
                todo!("Implement InstCleanupRet for {}", record);
            }
            codes::opcode::FunctionCode::InstCatchRet => {
                todo!("Implement InstCatchRet for {}", record);
            }
            codes::opcode::FunctionCode::InstCatchPad => {
                todo!("Implement InstCatchPad for {}", record);
            }
            codes::opcode::FunctionCode::InstCleanupPad => {
                todo!("Implement InstCleanupPad for {}", record);
            }
            codes::opcode::FunctionCode::InstCatchSwitch => {
                todo!("Implement InstCatchSwitch for {}", record);
            }
            codes::opcode::FunctionCode::OperandBundle => {
                todo!("Implement OperandBundle for {}", record);
            }
            codes::opcode::FunctionCode::InstUnop => todo!("Implement InstUnop for {}", record),
            codes::opcode::FunctionCode::InstCallbr => todo!("Implement InstCallbr for {}", record),
            codes::opcode::FunctionCode::InstFreeze => todo!("Implement InstFreeze for {}", record),
            codes::opcode::FunctionCode::InstAtomicRMW => {
                let _: PhantomData<atomicrmw::AtomicRMW> =
                    match self.process_unabbrev_record(bitcode, record) {
                        Ok(marker) => marker,
                        Err(error) => {
                            log::error!("Unable to process atomicrmw instruction: {}", error);
                            return Err(error);
                        }
                    };
            }
            codes::opcode::FunctionCode::BlockaddrUsers => {
                todo!("Implement BlockaddrUsers for {}", record);
            }
        }

        return Ok(PhantomData::default());
    }
}

/// Trait to identify terminator instructions.
pub trait TerminatorInstruction {
    /// Check if instruction is terminator instruction.
    fn is_terminator(&self) -> bool;
}

/// Trait to identify atomic instructions.
pub trait AtomicInstruction {
    /// Check if instruction is atomic instruction.
    fn is_atomic(&self) -> bool;
}

/// Trait to identify binary instructions.
pub trait BinaryInstruction {
    /// Check if instruction is binary instruction.
    fn is_binary(&self) -> bool;

    /// Get left source operand.
    ///
    /// # Panics
    /// If the provided instruction is a non-binary operation, `get_left_operand` will panic.
    fn get_left_operand(&self) -> operand::OperandInternalRef;

    /// Get right source operand.
    ///
    /// # Panics
    /// If the provided instruction is a non-binary operation, `get_right_operand` will panic.
    fn get_right_operand(&self) -> operand::OperandInternalRef;
}

/// Trait to identify unary instructions.
pub trait UnaryInstruction {
    /// Check if instruction is unary instruction.
    fn is_unary(&self) -> bool;

    /// Get source operand.
    ///
    /// # Panics
    /// If the provided instruction is a non-unary operation, `get_src_operand` will panic.
    fn get_src_operand(&self) -> operand::OperandInternalRef;
}

/// Trait to identify instructions with destination operand.
pub trait HasDestinationOperand {
    /// Check if instruction has a destination operand.
    fn has_result(&self) -> bool;

    /// Get destination operand.
    ///
    /// # Panics
    /// If the provided instruction has no result, `get_destination_operand` will panic.
    fn get_destination_operand(&self) -> operand::OperandInternalRef;
}

impl ProgramCounter for Instruction {
    fn get_pc(&self) -> program_counter::PC {
        match self {
            Instruction::Alloca(instr) => instr.get_pc(),
            Instruction::Store(instr) => instr.get_pc(),
            Instruction::Load(instr) => instr.get_pc(),
            Instruction::Ret(instr) => instr.get_pc(),
            Instruction::Call(instr) => instr.get_pc(),
            Instruction::ICmp(instr) => instr.get_pc(),
            Instruction::Br(instr) => instr.get_pc(),
            Instruction::BinOp(instr) => instr.get_pc(),
            Instruction::CastOp(instr) => instr.get_pc(),
            Instruction::Gep(instr) => instr.get_pc(),
            Instruction::Phi(instr) => instr.get_pc(),
            Instruction::Switch(instr) => instr.get_pc(),
            Instruction::Unreachable(instr) => instr.get_pc(),
            Instruction::Select(instr) => instr.get_pc(),
            Instruction::ExtractValue(instr) => instr.get_pc(),
            Instruction::CompareExchange(instr) => instr.get_pc(),
            Instruction::AtomicFence(instr) => instr.get_pc(),
            Instruction::AtomicRMW(instr) => instr.get_pc(),
            Instruction::AtomicLoad(instr) => instr.get_pc(),
            Instruction::AtomicStore(instr) => instr.get_pc(),
        }
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        match self {
            Instruction::Alloca(instr) => instr.set_pc(pc),
            Instruction::Store(instr) => instr.set_pc(pc),
            Instruction::Load(instr) => instr.set_pc(pc),
            Instruction::Ret(instr) => instr.set_pc(pc),
            Instruction::Call(instr) => instr.set_pc(pc),
            Instruction::ICmp(instr) => instr.set_pc(pc),
            Instruction::Br(instr) => instr.set_pc(pc),
            Instruction::BinOp(instr) => instr.set_pc(pc),
            Instruction::CastOp(instr) => instr.set_pc(pc),
            Instruction::Gep(instr) => instr.set_pc(pc),
            Instruction::Phi(instr) => instr.set_pc(pc),
            Instruction::Switch(instr) => instr.set_pc(pc),
            Instruction::Unreachable(instr) => instr.set_pc(pc),
            Instruction::Select(instr) => instr.set_pc(pc),
            Instruction::ExtractValue(instr) => instr.set_pc(pc),
            Instruction::CompareExchange(instr) => instr.set_pc(pc),
            Instruction::AtomicFence(instr) => instr.set_pc(pc),
            Instruction::AtomicRMW(instr) => instr.set_pc(pc),
            Instruction::AtomicLoad(instr) => instr.set_pc(pc),
            Instruction::AtomicStore(instr) => instr.set_pc(pc),
        };
    }
}

impl TerminatorInstruction for Instruction {
    fn is_terminator(&self) -> bool {
        match self {
            Instruction::Alloca(instr) => instr.is_terminator(),
            Instruction::Store(instr) => instr.is_terminator(),
            Instruction::Load(instr) => instr.is_terminator(),
            Instruction::Ret(instr) => instr.is_terminator(),
            Instruction::Call(instr) => instr.is_terminator(),
            Instruction::ICmp(instr) => instr.is_terminator(),
            Instruction::Br(instr) => instr.is_terminator(),
            Instruction::BinOp(instr) => instr.is_terminator(),
            Instruction::CastOp(instr) => instr.is_terminator(),
            Instruction::Gep(instr) => instr.is_terminator(),
            Instruction::Phi(instr) => instr.is_terminator(),
            Instruction::Switch(instr) => instr.is_terminator(),
            Instruction::Unreachable(instr) => instr.is_terminator(),
            Instruction::Select(instr) => instr.is_terminator(),
            Instruction::ExtractValue(instr) => instr.is_terminator(),
            Instruction::AtomicFence(instr) => instr.is_terminator(),
            Instruction::CompareExchange(instr) => instr.is_terminator(),
            Instruction::AtomicRMW(instr) => instr.is_terminator(),
            Instruction::AtomicLoad(instr) => instr.is_terminator(),
            Instruction::AtomicStore(instr) => instr.is_terminator(),
        }
    }
}

impl AtomicInstruction for Instruction {
    fn is_atomic(&self) -> bool {
        match self {
            Instruction::Alloca(instr) => instr.is_atomic(),
            Instruction::Store(instr) => instr.is_atomic(),
            Instruction::Load(instr) => instr.is_atomic(),
            Instruction::Ret(instr) => instr.is_atomic(),
            Instruction::Call(instr) => instr.is_atomic(),
            Instruction::ICmp(instr) => instr.is_atomic(),
            Instruction::Br(instr) => instr.is_atomic(),
            Instruction::BinOp(instr) => instr.is_atomic(),
            Instruction::CastOp(instr) => instr.is_atomic(),
            Instruction::Gep(instr) => instr.is_atomic(),
            Instruction::Phi(instr) => instr.is_atomic(),
            Instruction::Switch(instr) => instr.is_atomic(),
            Instruction::Unreachable(instr) => instr.is_terminator(),
            Instruction::Select(instr) => instr.is_terminator(),
            Instruction::ExtractValue(instr) => instr.is_terminator(),
            Instruction::CompareExchange(instr) => instr.is_terminator(),
            Instruction::AtomicFence(instr) => instr.is_terminator(),
            Instruction::AtomicRMW(instr) => instr.is_terminator(),
            Instruction::AtomicLoad(instr) => instr.is_terminator(),
            Instruction::AtomicStore(instr) => instr.is_terminator(),
        }
    }
}

impl UnaryInstruction for Instruction {
    fn is_unary(&self) -> bool {
        match self {
            Instruction::Alloca(instr) => instr.is_unary(),
            Instruction::Store(instr) => instr.is_unary(),
            Instruction::Load(instr) => instr.is_unary(),
            Instruction::Ret(instr) => instr.is_unary(),
            Instruction::Call(instr) => instr.is_unary(),
            Instruction::ICmp(instr) => instr.is_unary(),
            Instruction::Br(instr) => instr.is_unary(),
            Instruction::BinOp(instr) => instr.is_unary(),
            Instruction::CastOp(instr) => instr.is_unary(),
            Instruction::Gep(instr) => instr.is_unary(),
            Instruction::Phi(instr) => instr.is_unary(),
            Instruction::Switch(instr) => instr.is_unary(),
            Instruction::Unreachable(instr) => instr.is_unary(),
            Instruction::Select(instr) => instr.is_unary(),
            Instruction::ExtractValue(instr) => instr.is_unary(),
            Instruction::CompareExchange(instr) => instr.is_unary(),
            Instruction::AtomicFence(instr) => instr.is_unary(),
            Instruction::AtomicRMW(instr) => instr.is_unary(),
            Instruction::AtomicLoad(instr) => instr.is_unary(),
            Instruction::AtomicStore(instr) => instr.is_unary(),
        }
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        match self {
            Instruction::Alloca(instr) => instr.get_src_operand(),
            Instruction::Store(instr) => instr.get_src_operand(),
            Instruction::Load(instr) => instr.get_src_operand(),
            Instruction::Ret(instr) => instr.get_src_operand(),
            Instruction::Call(instr) => instr.get_src_operand(),
            Instruction::ICmp(instr) => instr.get_src_operand(),
            Instruction::Br(instr) => instr.get_src_operand(),
            Instruction::BinOp(instr) => instr.get_src_operand(),
            Instruction::CastOp(instr) => instr.get_src_operand(),
            Instruction::Gep(instr) => instr.get_src_operand(),
            Instruction::Phi(instr) => instr.get_src_operand(),
            Instruction::Switch(instr) => instr.get_src_operand(),
            Instruction::Unreachable(instr) => instr.get_src_operand(),
            Instruction::Select(instr) => instr.get_src_operand(),
            Instruction::ExtractValue(instr) => instr.get_src_operand(),
            Instruction::CompareExchange(instr) => instr.get_src_operand(),
            Instruction::AtomicFence(instr) => instr.get_src_operand(),
            Instruction::AtomicRMW(instr) => instr.get_src_operand(),
            Instruction::AtomicLoad(instr) => instr.get_src_operand(),
            Instruction::AtomicStore(instr) => instr.get_src_operand(),
        }
    }
}

impl BinaryInstruction for Instruction {
    fn is_binary(&self) -> bool {
        match self {
            Instruction::Alloca(instr) => instr.is_binary(),
            Instruction::Store(instr) => instr.is_binary(),
            Instruction::Load(instr) => instr.is_binary(),
            Instruction::Ret(instr) => instr.is_binary(),
            Instruction::Call(instr) => instr.is_binary(),
            Instruction::ICmp(instr) => instr.is_binary(),
            Instruction::Br(instr) => instr.is_binary(),
            Instruction::BinOp(instr) => instr.is_binary(),
            Instruction::CastOp(instr) => instr.is_binary(),
            Instruction::Gep(instr) => instr.is_binary(),
            Instruction::Phi(instr) => instr.is_binary(),
            Instruction::Switch(instr) => instr.is_binary(),
            Instruction::Unreachable(instr) => instr.is_binary(),
            Instruction::Select(instr) => instr.is_binary(),
            Instruction::ExtractValue(instr) => instr.is_binary(),
            Instruction::CompareExchange(instr) => instr.is_binary(),
            Instruction::AtomicFence(instr) => instr.is_binary(),
            Instruction::AtomicRMW(instr) => instr.is_binary(),
            Instruction::AtomicLoad(instr) => instr.is_binary(),
            Instruction::AtomicStore(instr) => instr.is_binary(),
        }
    }

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        match self {
            Instruction::Alloca(instr) => instr.get_left_operand(),
            Instruction::Store(instr) => instr.get_left_operand(),
            Instruction::Load(instr) => instr.get_left_operand(),
            Instruction::Ret(instr) => instr.get_left_operand(),
            Instruction::Call(instr) => instr.get_left_operand(),
            Instruction::ICmp(instr) => instr.get_left_operand(),
            Instruction::Br(instr) => instr.get_left_operand(),
            Instruction::BinOp(instr) => instr.get_left_operand(),
            Instruction::CastOp(instr) => instr.get_left_operand(),
            Instruction::Gep(instr) => instr.get_left_operand(),
            Instruction::Phi(instr) => instr.get_left_operand(),
            Instruction::Switch(instr) => instr.get_left_operand(),
            Instruction::Unreachable(instr) => instr.get_left_operand(),
            Instruction::Select(instr) => instr.get_left_operand(),
            Instruction::ExtractValue(instr) => instr.get_left_operand(),
            Instruction::CompareExchange(instr) => instr.get_left_operand(),
            Instruction::AtomicFence(instr) => instr.get_left_operand(),
            Instruction::AtomicRMW(instr) => instr.get_left_operand(),
            Instruction::AtomicLoad(instr) => instr.get_left_operand(),
            Instruction::AtomicStore(instr) => instr.get_left_operand(),
        }
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
        match self {
            Instruction::Alloca(instr) => instr.get_right_operand(),
            Instruction::Store(instr) => instr.get_right_operand(),
            Instruction::Load(instr) => instr.get_right_operand(),
            Instruction::Ret(instr) => instr.get_right_operand(),
            Instruction::Call(instr) => instr.get_right_operand(),
            Instruction::ICmp(instr) => instr.get_right_operand(),
            Instruction::Br(instr) => instr.get_right_operand(),
            Instruction::BinOp(instr) => instr.get_right_operand(),
            Instruction::CastOp(instr) => instr.get_right_operand(),
            Instruction::Gep(instr) => instr.get_right_operand(),
            Instruction::Phi(instr) => instr.get_right_operand(),
            Instruction::Switch(instr) => instr.get_right_operand(),
            Instruction::Unreachable(instr) => instr.get_right_operand(),
            Instruction::Select(instr) => instr.get_right_operand(),
            Instruction::ExtractValue(instr) => instr.get_right_operand(),
            Instruction::CompareExchange(instr) => instr.get_right_operand(),
            Instruction::AtomicFence(instr) => instr.get_right_operand(),
            Instruction::AtomicRMW(instr) => instr.get_right_operand(),
            Instruction::AtomicLoad(instr) => instr.get_right_operand(),
            Instruction::AtomicStore(instr) => instr.get_right_operand(),
        }
    }
}

impl HasDestinationOperand for Instruction {
    fn has_result(&self) -> bool {
        match self {
            Instruction::Alloca(instr) => instr.has_result(),
            Instruction::Store(instr) => instr.has_result(),
            Instruction::Load(instr) => instr.has_result(),
            Instruction::Ret(instr) => instr.has_result(),
            Instruction::Call(instr) => instr.has_result(),
            Instruction::ICmp(instr) => instr.has_result(),
            Instruction::Br(instr) => instr.has_result(),
            Instruction::BinOp(instr) => instr.has_result(),
            Instruction::CastOp(instr) => instr.has_result(),
            Instruction::Gep(instr) => instr.has_result(),
            Instruction::Phi(instr) => instr.has_result(),
            Instruction::Switch(instr) => instr.has_result(),
            Instruction::Unreachable(instr) => instr.has_result(),
            Instruction::Select(instr) => instr.has_result(),
            Instruction::ExtractValue(instr) => instr.has_result(),
            Instruction::CompareExchange(instr) => instr.has_result(),
            Instruction::AtomicFence(instr) => instr.has_result(),
            Instruction::AtomicRMW(instr) => instr.has_result(),
            Instruction::AtomicLoad(instr) => instr.has_result(),
            Instruction::AtomicStore(instr) => instr.has_result(),
        }
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        match self {
            Instruction::Alloca(instr) => instr.get_destination_operand(),
            Instruction::Store(instr) => instr.get_destination_operand(),
            Instruction::Load(instr) => instr.get_destination_operand(),
            Instruction::Ret(instr) => instr.get_destination_operand(),
            Instruction::Call(instr) => instr.get_destination_operand(),
            Instruction::ICmp(instr) => instr.get_destination_operand(),
            Instruction::Br(instr) => instr.get_destination_operand(),
            Instruction::BinOp(instr) => instr.get_destination_operand(),
            Instruction::CastOp(instr) => instr.get_destination_operand(),
            Instruction::Gep(instr) => instr.get_destination_operand(),
            Instruction::Phi(instr) => instr.get_destination_operand(),
            Instruction::Switch(instr) => instr.get_destination_operand(),
            Instruction::Unreachable(instr) => instr.get_destination_operand(),
            Instruction::Select(instr) => instr.get_destination_operand(),
            Instruction::ExtractValue(instr) => instr.get_destination_operand(),
            Instruction::CompareExchange(instr) => instr.get_destination_operand(),
            Instruction::AtomicFence(instr) => instr.get_destination_operand(),
            Instruction::AtomicRMW(instr) => instr.get_destination_operand(),
            Instruction::AtomicLoad(instr) => instr.get_destination_operand(),
            Instruction::AtomicStore(instr) => instr.get_destination_operand(),
        }
    }
}

impl DebugInformation for Instruction {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        match self {
            Instruction::Alloca(instruction) => instruction.get_debug_info(),
            Instruction::Store(instruction) => instruction.get_debug_info(),
            Instruction::Load(instruction) => instruction.get_debug_info(),
            Instruction::Ret(instruction) => instruction.get_debug_info(),
            Instruction::Call(instruction) => instruction.get_debug_info(),
            Instruction::ICmp(instruction) => instruction.get_debug_info(),
            Instruction::Br(instruction) => instruction.get_debug_info(),
            Instruction::BinOp(instruction) => instruction.get_debug_info(),
            Instruction::CastOp(instruction) => instruction.get_debug_info(),
            Instruction::Gep(instruction) => instruction.get_debug_info(),
            Instruction::Phi(instruction) => instruction.get_debug_info(),
            Instruction::Switch(instruction) => instruction.get_debug_info(),
            Instruction::Unreachable(instruction) => instruction.get_debug_info(),
            Instruction::Select(instruction) => instruction.get_debug_info(),
            Instruction::ExtractValue(instruction) => instruction.get_debug_info(),
            Instruction::CompareExchange(instruction) => instruction.get_debug_info(),
            Instruction::AtomicFence(instruction) => instruction.get_debug_info(),
            Instruction::AtomicRMW(instruction) => instruction.get_debug_info(),
            Instruction::AtomicLoad(instruction) => instruction.get_debug_info(),
            Instruction::AtomicStore(instruction) => instruction.get_debug_info(),
        }
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        match self {
            Instruction::Alloca(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Store(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Load(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Ret(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Call(instruction) => instruction.set_debug_info(debug_info),
            Instruction::ICmp(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Br(instruction) => instruction.set_debug_info(debug_info),
            Instruction::BinOp(instruction) => instruction.set_debug_info(debug_info),
            Instruction::CastOp(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Gep(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Phi(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Switch(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Unreachable(instruction) => instruction.set_debug_info(debug_info),
            Instruction::Select(instruction) => instruction.set_debug_info(debug_info),
            Instruction::ExtractValue(instruction) => instruction.set_debug_info(debug_info),
            Instruction::CompareExchange(instruction) => instruction.set_debug_info(debug_info),
            Instruction::AtomicFence(instruction) => instruction.set_debug_info(debug_info),
            Instruction::AtomicRMW(instruction) => instruction.set_debug_info(debug_info),
            Instruction::AtomicLoad(instruction) => instruction.set_debug_info(debug_info),
            Instruction::AtomicStore(instruction) => instruction.set_debug_info(debug_info),
        }
    }
}

/// Mutable (shared) instruction reference.
pub type InstructionInternalRef = reference::InternalReference<Instruction>;

impl ProgramCounter for InstructionInternalRef {
    fn get_pc(&self) -> usize {
        self.as_ref().get_pc()
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.as_mut().set_pc(pc)
    }
}
