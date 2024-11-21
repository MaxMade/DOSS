//! Transformations of (lowered) intermediate representation to individual assembly instructions.

use core::marker::PhantomData;
use core::sync::atomic;

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::SizedOperand as _;
use crate::jit::JITCompiler;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::position::Position;
use crate::lowered::shift::Direction as LirShiftDirection;
use crate::lowered::shift::Mode as LirShiftMode;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use crate::lowered::atomics::Ordering as LirOrdering;
use crate::lowered::function::FunctionIndex as LirFunctionIndex;
use crate::lowered::label::Label as LirLabel;
use crate::lowered::operand::GlobalVariableID as LirGlobalVariableID;
use crate::lowered::operand::Immediate as LirImmediate;
use crate::lowered::operand::LocalVariable as LirLocalSymbol;
use crate::lowered::operand::Operand as LirOperand;
use crate::lowered::operand::PhysicalRegister as LirPhysRegister;
use crate::lowered::operand::PhysicalRegisterIndirect as LirPhysRegisterIndirect;
use crate::lowered::predicate::Predicate as LirPredicate;

use crate::assembly::add::Add as AsmAdd;
use crate::assembly::and::And as AsmAnd;
use crate::assembly::basic_block::BasicBlock as AsmBasicBlock;
use crate::assembly::call::Call as AsmCall;
use crate::assembly::cmov::CMov as AsmCMov;
use crate::assembly::cmp::Cmp as AsmCmp;
use crate::assembly::cmpxchg::CmpXChg as AsmCmpXChg;
use crate::assembly::condition::Condition as AsmCondition;
use crate::assembly::convert::CDQ as AsmCDQ;
use crate::assembly::convert::CQO as AsmCQO;
use crate::assembly::convert::CWD as AsmCWD;
use crate::assembly::div::Div as AsmDiv;
use crate::assembly::div::IDiv as AsmIDiv;
use crate::assembly::function::Function as AsmFunction;
use crate::assembly::global_variable::GlobalVariable as AsmGlobalVariable;
use crate::assembly::imul::IMul as AsmIMul;
use crate::assembly::instruction::Instruction as AsmInstruction;
use crate::assembly::instruction::Prefix as AsmPrefix;
use crate::assembly::int::Int3 as AsmInt3;
use crate::assembly::jmp::Jmp as AsmJmp;
use crate::assembly::lea::Lea as AsmLea;
use crate::assembly::mfence::MFence as AsmMFence;
use crate::assembly::mov::Mov as AsmMov;
use crate::assembly::mov::MovSB as AsmMovSB;
use crate::assembly::mov::MovSQ as AsmMovSQ;
use crate::assembly::mov::MovSX as AsmMovSX;
use crate::assembly::mov::MovZX as AsmMovZX;
use crate::assembly::mov::StoSB as AsmStoSB;
use crate::assembly::mov::StoSQ as AsmStoSQ;
use crate::assembly::neg::Neg as AsmNeg;
use crate::assembly::operand::Immediate as AsmImmediate;
use crate::assembly::operand::Label as AsmLabel;
use crate::assembly::operand::Memory as AsmMemory;
use crate::assembly::operand::Operand as AsmOperand;
use crate::assembly::operand::Register as AsmRegister;
use crate::assembly::operand::Scale as AsmScale;
use crate::assembly::operand::Symbol as AsmSymbol;
use crate::assembly::operand::SymbolID as AsmSymbolID;
use crate::assembly::or::Or as AsmOr;
use crate::assembly::pop::Pop as AsmPop;
use crate::assembly::push::Push as AsmPush;
use crate::assembly::ret::Ret as AsmRet;
use crate::assembly::setcc::SetCC as AsmSetCC;
use crate::assembly::shift::SAL as AsmSAL;
use crate::assembly::shift::SAR as AsmSAR;
use crate::assembly::shift::SHL as AsmSHL;
use crate::assembly::shift::SHR as AsmSHR;
use crate::assembly::sub::Sub as AsmSub;
use crate::assembly::xadd::XAdd as AsmXAdd;
use crate::assembly::xchg::XChg as AsmXChg;
use crate::assembly::xor::Xor as AsmXor;
use crate::passes::pass::PassTarget;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct CodeGenerationPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    stack_frame: BTreeMap<LirLocalSymbol, u32>,
    spill_slots: BTreeMap<LirPhysRegister, LirLocalSymbol>,
    labels: BTreeMap<LirLabel, AsmLabel>,
    global_var_symbols: BTreeSet<AsmSymbol>,
    function_symbols: BTreeSet<AsmSymbol>,
    functions: BTreeSet<AsmFunction>,
    global_vars: BTreeSet<AsmGlobalVariable>,
    lir_function_index_to_asm_id: BTreeMap<LirFunctionIndex, AsmSymbolID>,
    lir_global_var_id_to_asm_id: BTreeMap<LirGlobalVariableID, AsmSymbolID>,
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> CodeGenerationPass<Alloc, Asm> {
    /// Create a new `CodeGenerationPass` pass.
    pub fn new() -> Self {
        Self {
            stack_frame: BTreeMap::new(),
            spill_slots: BTreeMap::new(),
            labels: BTreeMap::new(),
            global_var_symbols: BTreeSet::new(),
            function_symbols: BTreeSet::new(),
            functions: BTreeSet::new(),
            global_vars: BTreeSet::new(),
            lir_function_index_to_asm_id: BTreeMap::new(),
            lir_global_var_id_to_asm_id: BTreeMap::new(),
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn gen_lir_reg_to_spill_slot(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_reg: &LirPhysRegister,
    ) -> AsmInstruction {
        let lir_reg = lir_reg.resize(arch::WORD_SIZE);
        let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
        let asm_reg = AsmOperand::Register(Self::assemble_static_lir_phys_reg(&lir_reg));
        let asm_spill_slot =
            AsmOperand::Memory(self.assemble_lir_local_symbol(jit, &lir_spill_slot));

        AsmInstruction::Mov(AsmMov::new(asm_reg, asm_spill_slot))
    }

    fn gen_lir_spill_slot_to_reg(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_reg: &LirPhysRegister,
    ) -> AsmInstruction {
        let lir_reg = lir_reg.resize(arch::WORD_SIZE);
        let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
        let asm_reg = AsmOperand::Register(Self::assemble_static_lir_phys_reg(&lir_reg));
        let asm_spill_slot =
            AsmOperand::Memory(self.assemble_lir_local_symbol(jit, &lir_spill_slot));

        AsmInstruction::Mov(AsmMov::new(asm_spill_slot, asm_reg))
    }

    fn try_gen_lir_operand_to_spill_slot(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        match lir_operand {
            LirOperand::PhysicalRegister(lir_reg) => {
                let lir_reg = lir_reg.resize(arch::WORD_SIZE);
                let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
                let asm_reg = AsmOperand::Register(Self::assemble_static_lir_phys_reg(&lir_reg));
                let asm_spill_slot =
                    AsmOperand::Memory(self.assemble_lir_local_symbol(jit, &lir_spill_slot));

                return Some(AsmInstruction::Mov(AsmMov::new(asm_reg, asm_spill_slot)));
            }
            _ => return None,
        }
    }

    fn try_gen_lir_spill_slot_to_operand(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        if let LirOperand::PhysicalRegister(lir_reg) = lir_operand {
            let lir_reg = lir_reg.resize(arch::WORD_SIZE);
            let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
            let asm_reg = AsmOperand::Register(Self::assemble_static_lir_phys_reg(&lir_reg));
            let asm_spill_slot =
                AsmOperand::Memory(self.assemble_lir_local_symbol(jit, &lir_spill_slot));

            return Some(AsmInstruction::Mov(AsmMov::new(asm_spill_slot, asm_reg)));
        }
        None
    }

    fn try_gen_lir_spill_slot_to_other_operand(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_spilled_operand: &LirOperand,
        lir_dst_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        if let LirOperand::PhysicalRegister(lir_spilled_reg) = lir_spilled_operand {
            if let LirOperand::PhysicalRegister(lir_target_operand) = lir_dst_operand {
                let lir_spilled_reg = lir_spilled_reg.resize(arch::WORD_SIZE);
                let lir_spill_slot = self.spill_slots.get(&lir_spilled_reg).unwrap();
                let asm_dst_operand = AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                    &lir_target_operand.resize(arch::WORD_SIZE),
                ));
                let asm_spill_slot =
                    AsmOperand::Memory(self.assemble_lir_local_symbol(jit, &lir_spill_slot));

                return Some(AsmInstruction::Mov(AsmMov::new(
                    asm_spill_slot,
                    asm_dst_operand,
                )));
            };
        }
        None
    }

    fn try_gen_lir_operand_to_other_spill_slot(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_src_operand: &LirOperand,
        lir_spilled_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        if let LirOperand::PhysicalRegister(lir_spilled_reg) = lir_spilled_operand {
            if let LirOperand::PhysicalRegister(lir_src_reg) = lir_src_operand {
                let lir_spilled_reg = lir_spilled_reg.resize(arch::WORD_SIZE);
                let lir_spill_slot = self.spill_slots.get(&lir_spilled_reg).unwrap();
                let asm_src_operand = AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                    &lir_src_reg.resize(arch::WORD_SIZE),
                ));
                let asm_spill_slot =
                    AsmOperand::Memory(self.assemble_lir_local_symbol(jit, lir_spill_slot));

                return Some(AsmInstruction::Mov(AsmMov::new(
                    asm_src_operand,
                    asm_spill_slot,
                )));
            };
        }
        None
    }

    fn gen_move_lir_reg(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_src_reg: &LirPhysRegister,
        lir_dst_reg: &LirPhysRegister,
    ) -> AsmInstruction {
        let _ = jit;

        AsmInstruction::Mov(AsmMov::new(
            AsmOperand::Register(Self::assemble_static_lir_phys_reg(&lir_src_reg)),
            AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                &lir_dst_reg.resize(lir_src_reg.size()),
            )),
        ))
    }

    fn gen_symbol_id(&self) -> AsmSymbolID {
        AsmSymbolID::new((self.global_var_symbols.len() + self.function_symbols.len()) as _)
    }

    fn assemble_lir_global_variable(
        &mut self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_global_variable_id: LirGlobalVariableID,
    ) -> AsmSymbolID {
        match self
            .lir_global_var_id_to_asm_id
            .get(&lir_global_variable_id)
        {
            Some(asm_id) => *asm_id,
            None => {
                // Allocate an unique ID
                let asm_id = self.gen_symbol_id();
                self.lir_global_var_id_to_asm_id
                    .insert(lir_global_variable_id, asm_id);

                // Generate an unique symbol
                let lir_global_symbol = jit
                    .lowered_global_variables
                    .get(&lir_global_variable_id)
                    .unwrap();
                let identifier = lir_global_symbol.identifier().to_string();
                let size = lir_global_symbol.size();
                let alignment = lir_global_symbol.alignment();
                let constant = lir_global_symbol.constant();
                let global = lir_global_symbol.global();
                let external = lir_global_symbol.external();

                let asm_global_symbol = AsmSymbol::new_global_var(
                    identifier.clone(),
                    asm_id,
                    size,
                    alignment,
                    constant,
                    global,
                    external,
                );

                let unique = self.global_var_symbols.insert(asm_global_symbol);
                assert!(unique);

                // Generate global variable
                //
                // XXX: Will be initialized later on ;-) Global symbols may contain references to
                // other symbols which might not be initialized yet. Therefore, its initialization
                // is delayed till all symbols are known.
                let initializer = AsmOperand::Null(0);
                let global_var = AsmGlobalVariable::new(
                    asm_id,
                    identifier,
                    initializer,
                    size,
                    alignment,
                    global,
                    external,
                    constant,
                );
                let unique = self.global_vars.insert(global_var);
                assert!(unique);

                asm_id
            }
        }
    }

    fn assemble_lir_function(
        &mut self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_function_index: LirFunctionIndex,
    ) -> AsmSymbolID {
        match self.lir_function_index_to_asm_id.get(&lir_function_index) {
            Some(asm_id) => *asm_id,
            None => {
                let lir_function = jit.lowered_functions.get(&lir_function_index).unwrap();
                let identifier = lir_function.identifier();

                // Allocate an unique ID
                let asm_id = self.gen_symbol_id();
                self.lir_function_index_to_asm_id
                    .insert(lir_function_index, asm_id);

                // Create an unique symbol
                let asm_symbol = AsmSymbol::new_function(
                    identifier.to_string(),
                    asm_id,
                    16,
                    lir_function.is_global(),
                    lir_function.is_external(),
                );

                let unique = self.function_symbols.insert(asm_symbol);
                assert!(unique);

                asm_id
            }
        }
    }

    fn assemble_lir_operand(
        &mut self,
        jit: &JITCompiler<Alloc, Asm>,
        operand: &LirOperand,
    ) -> AsmOperand {
        match operand {
            LirOperand::GlobalVariable(lir_id) => {
                let asm_id = self.assemble_lir_global_variable(jit, *lir_id);
                let symbol = self.global_var_symbols.get(&asm_id).unwrap();
                AsmOperand::Symbol(symbol.clone())
            }
            LirOperand::Function(lir_index) => {
                let asm_id = self.assemble_lir_function(jit, *lir_index);
                let symbol = self.function_symbols.get(&asm_id).unwrap();
                AsmOperand::Symbol(symbol.clone())
            }
            LirOperand::LocalVariable(lir_local_symbol) => {
                AsmOperand::Memory(self.assemble_lir_local_symbol(jit, &lir_local_symbol))
            }
            LirOperand::Label(lir_label) => {
                AsmOperand::Label(self.assemble_lir_label(jit, lir_label))
            }
            LirOperand::Immediate(lir_immediate) => {
                AsmOperand::Immediate(Self::assemble_static_lir_immediate(lir_immediate))
            }
            LirOperand::Blob(lir_operands) => self.assemble_lir_blob(jit, &lir_operands[..]),
            LirOperand::Null(size) => AsmOperand::Null(*size),
            LirOperand::String(string) => AsmOperand::String(string.clone()),
            LirOperand::PhysicalRegister(lir_phys_reg) => {
                AsmOperand::Register(Self::assemble_static_lir_phys_reg(lir_phys_reg))
            }
            LirOperand::PhysicalRegisterIndirect(lir_phys_reg_indirect) => AsmOperand::Memory(
                Self::assemble_static_lir_phys_reg_indirect(lir_phys_reg_indirect),
            ),
            LirOperand::PhysicalRegisterPair(_, _) => todo!(),
            LirOperand::VirtualRegister(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::VirtualRegisterIndirect(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::VirtualRegisterPair(_, _) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
        }
    }

    fn assemble_lir_local_symbol(
        &self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_local_symbol: &LirLocalSymbol,
    ) -> AsmMemory {
        let _ = jit;

        let offset = *self.stack_frame.get(&lir_local_symbol).unwrap();
        AsmMemory::base_displacement(
            lir_local_symbol.size as usize,
            AsmRegister::RBP,
            AsmImmediate::Immediate64(-i64::try_from(offset).unwrap()),
        )
    }

    fn assemble_lir_label(&self, jit: &JITCompiler<Alloc, Asm>, lir_label: &LirLabel) -> AsmLabel {
        let _ = jit;

        match self.labels.get(&lir_label) {
            Some(asm_label) => *asm_label,
            None => panic!("Unable to find associated label for \"{}\"", lir_label),
        }
    }

    fn assemble_static_lir_immediate(lir_immediate: &LirImmediate) -> AsmImmediate {
        match lir_immediate {
            crate::lowered::operand::Immediate::Imm8(value) => {
                AsmImmediate::Immediate8(*value as _)
            }
            crate::lowered::operand::Immediate::Imm16(value) => {
                AsmImmediate::Immediate16(*value as _)
            }
            crate::lowered::operand::Immediate::Imm32(value) => {
                AsmImmediate::Immediate32(*value as _)
            }
            crate::lowered::operand::Immediate::Imm64(value) => {
                AsmImmediate::Immediate64(*value as _)
            }
        }
    }

    fn assemble_static_lir_phys_reg(lir_phys_reg: &LirPhysRegister) -> AsmRegister {
        match lir_phys_reg {
            crate::lowered::operand::PhysicalRegister::RAX => AsmRegister::RAX,
            crate::lowered::operand::PhysicalRegister::RBX => AsmRegister::RBX,
            crate::lowered::operand::PhysicalRegister::RCX => AsmRegister::RCX,
            crate::lowered::operand::PhysicalRegister::RDX => AsmRegister::RDX,
            crate::lowered::operand::PhysicalRegister::RDI => AsmRegister::RDI,
            crate::lowered::operand::PhysicalRegister::RSI => AsmRegister::RSI,
            crate::lowered::operand::PhysicalRegister::RBP => AsmRegister::RBP,
            crate::lowered::operand::PhysicalRegister::RSP => AsmRegister::RSP,
            crate::lowered::operand::PhysicalRegister::R8 => AsmRegister::R8,
            crate::lowered::operand::PhysicalRegister::R9 => AsmRegister::R9,
            crate::lowered::operand::PhysicalRegister::R10 => AsmRegister::R10,
            crate::lowered::operand::PhysicalRegister::R11 => AsmRegister::R11,
            crate::lowered::operand::PhysicalRegister::R12 => AsmRegister::R12,
            crate::lowered::operand::PhysicalRegister::R13 => AsmRegister::R13,
            crate::lowered::operand::PhysicalRegister::R14 => AsmRegister::R14,
            crate::lowered::operand::PhysicalRegister::R15 => AsmRegister::R15,
            crate::lowered::operand::PhysicalRegister::EAX => AsmRegister::EAX,
            crate::lowered::operand::PhysicalRegister::EBX => AsmRegister::EBX,
            crate::lowered::operand::PhysicalRegister::ECX => AsmRegister::ECX,
            crate::lowered::operand::PhysicalRegister::EDX => AsmRegister::EDX,
            crate::lowered::operand::PhysicalRegister::EDI => AsmRegister::EDI,
            crate::lowered::operand::PhysicalRegister::ESI => AsmRegister::ESI,
            crate::lowered::operand::PhysicalRegister::EBP => AsmRegister::EBP,
            crate::lowered::operand::PhysicalRegister::ESP => AsmRegister::ESP,
            crate::lowered::operand::PhysicalRegister::AX => AsmRegister::AX,
            crate::lowered::operand::PhysicalRegister::BX => AsmRegister::BX,
            crate::lowered::operand::PhysicalRegister::CX => AsmRegister::CX,
            crate::lowered::operand::PhysicalRegister::DX => AsmRegister::DX,
            crate::lowered::operand::PhysicalRegister::DI => AsmRegister::DI,
            crate::lowered::operand::PhysicalRegister::SI => AsmRegister::SI,
            crate::lowered::operand::PhysicalRegister::BP => AsmRegister::BP,
            crate::lowered::operand::PhysicalRegister::SP => AsmRegister::SP,
            crate::lowered::operand::PhysicalRegister::AL => AsmRegister::AL,
            crate::lowered::operand::PhysicalRegister::BL => AsmRegister::BL,
            crate::lowered::operand::PhysicalRegister::CL => AsmRegister::CL,
            crate::lowered::operand::PhysicalRegister::DL => AsmRegister::DL,
            crate::lowered::operand::PhysicalRegister::AH => AsmRegister::AH,
            crate::lowered::operand::PhysicalRegister::BH => AsmRegister::BH,
            crate::lowered::operand::PhysicalRegister::CH => AsmRegister::CH,
            crate::lowered::operand::PhysicalRegister::DH => AsmRegister::DH,
            crate::lowered::operand::PhysicalRegister::R8D => AsmRegister::R8D,
            crate::lowered::operand::PhysicalRegister::R9D => AsmRegister::R9D,
            crate::lowered::operand::PhysicalRegister::R10D => AsmRegister::R10D,
            crate::lowered::operand::PhysicalRegister::R11D => AsmRegister::R11D,
            crate::lowered::operand::PhysicalRegister::R12D => AsmRegister::R12D,
            crate::lowered::operand::PhysicalRegister::R13D => AsmRegister::R13D,
            crate::lowered::operand::PhysicalRegister::R14D => AsmRegister::R14D,
            crate::lowered::operand::PhysicalRegister::R15D => AsmRegister::R15D,
            crate::lowered::operand::PhysicalRegister::R8W => AsmRegister::R8W,
            crate::lowered::operand::PhysicalRegister::R9W => AsmRegister::R9W,
            crate::lowered::operand::PhysicalRegister::R10W => AsmRegister::R10W,
            crate::lowered::operand::PhysicalRegister::R11W => AsmRegister::R11W,
            crate::lowered::operand::PhysicalRegister::R12W => AsmRegister::R12W,
            crate::lowered::operand::PhysicalRegister::R13W => AsmRegister::R13W,
            crate::lowered::operand::PhysicalRegister::R14W => AsmRegister::R14W,
            crate::lowered::operand::PhysicalRegister::R15W => AsmRegister::R15W,
            crate::lowered::operand::PhysicalRegister::SIL => AsmRegister::SIL,
            crate::lowered::operand::PhysicalRegister::DIL => AsmRegister::DIL,
            crate::lowered::operand::PhysicalRegister::BPL => AsmRegister::BPL,
            crate::lowered::operand::PhysicalRegister::SPL => AsmRegister::SPL,
            crate::lowered::operand::PhysicalRegister::R8B => AsmRegister::R8B,
            crate::lowered::operand::PhysicalRegister::R9B => AsmRegister::R9B,
            crate::lowered::operand::PhysicalRegister::R10B => AsmRegister::R10B,
            crate::lowered::operand::PhysicalRegister::R11B => AsmRegister::R11B,
            crate::lowered::operand::PhysicalRegister::R12B => AsmRegister::R12B,
            crate::lowered::operand::PhysicalRegister::R13B => AsmRegister::R13B,
            crate::lowered::operand::PhysicalRegister::R14B => AsmRegister::R14B,
            crate::lowered::operand::PhysicalRegister::R15B => AsmRegister::R15B,
            _ => {
                panic!(
                    "Address the {} directly is currently not supported!",
                    lir_phys_reg
                );
            }
        }
    }

    fn assemble_static_lir_phys_reg_indirect(
        lir_phys_reg_indirect: &LirPhysRegisterIndirect,
    ) -> AsmMemory {
        let asm_phys_reg = Self::assemble_static_lir_phys_reg(&lir_phys_reg_indirect.phys_reg);
        let asm_memory = AsmMemory::base(lir_phys_reg_indirect.size as usize, asm_phys_reg);
        asm_memory
    }

    fn assemble_static_lir_predicate(lir_predicate: LirPredicate) -> AsmCondition {
        match lir_predicate {
            LirPredicate::Eq => AsmCondition::E,
            LirPredicate::Ne => AsmCondition::NE,
            LirPredicate::SGt => AsmCondition::G,
            LirPredicate::SGe => AsmCondition::GE,
            LirPredicate::SLt => AsmCondition::L,
            LirPredicate::SLe => AsmCondition::LE,
            LirPredicate::UGt => AsmCondition::A,
            LirPredicate::UGe => AsmCondition::AE,
            LirPredicate::ULt => AsmCondition::B,
            LirPredicate::ULe => AsmCondition::BE,
            LirPredicate::True => panic!("LirPredicate::True is not supported for resolving"),
            LirPredicate::False => panic!("LirPredicate::False is not supported for resolving"),
        }
    }

    fn assemble_lir_blob(
        &mut self,
        jit: &JITCompiler<Alloc, Asm>,
        lir_blob: &[LirOperand],
    ) -> AsmOperand {
        AsmOperand::Blob(
            lir_blob
                .iter()
                .map(|lir_operand| self.assemble_lir_operand(jit, lir_operand))
                .collect(),
        )
    }

    fn generate_symbols(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        for lir_global_variable in jit.lowered_global_variables.iter() {
            log::debug!(
                "Generate symbol for global variable \"{}\"",
                lir_global_variable.identifier()
            );
            let lir_global_variable_id = lir_global_variable.id();
            self.assemble_lir_global_variable(jit, lir_global_variable_id);
        }

        for lir_function in jit.lowered_functions.iter() {
            log::debug!(
                "Generate symbol for function \"{}\"",
                lir_function.identifier()
            );
            let lir_function_idx = lir_function.get_idx();
            self.assemble_lir_function(jit, lir_function_idx);
        }
    }

    fn assemble_functions(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        static LABEL_COUNT: atomic::AtomicUsize = atomic::AtomicUsize::new(0);
        let mut updated_lir_functions = BTreeSet::new();
        while let Some(mut lir_function) = jit.lowered_functions.pop_first() {
            let identifier = lir_function.identifier();
            let lir_function_idx = lir_function.get_idx();

            if identifier == "llvm.memcpy.p0.p0.i64" {
                self.assemble_intrinsic_memcpy(lir_function_idx);

                // Re-add lowered function
                let unique = updated_lir_functions.insert(lir_function);
                assert!(unique);

                continue;
            } else if identifier == "llvm.memset.p0.i64" {
                self.assemble_intrinsic_memset(lir_function_idx);

                // Re-add lowered function
                let unique = updated_lir_functions.insert(lir_function);
                assert!(unique);

                continue;
            } else if identifier == "llvm.returnaddress" {
                self.assemble_intrinsic_returnaddress(lir_function_idx);

                // Re-add lowered function
                let unique = updated_lir_functions.insert(lir_function);
                assert!(unique);

                continue;
            }

            if lir_function.is_external() {
                updated_lir_functions.insert(lir_function);
                continue;
            }

            log::debug!(
                "Generate assembly for function \"{}\"",
                lir_function.identifier()
            );
            let lifetimes = jit.lifetimes.get(&lir_function.get_idx()).unwrap();

            //
            // Get associated symbol ID
            //
            let asm_symbol_id = *self
                .lir_function_index_to_asm_id
                .get(&lir_function_idx)
                .unwrap();

            //
            // Create empty function (if necessary)
            //
            let mut asm_function = AsmFunction::new(
                asm_symbol_id,
                lir_function.identifier().to_string(),
                lir_function.is_global(),
                lir_function.is_external(),
            );
            asm_function.set_debug_loc(lir_function.get_debug_loc().cloned());

            //
            // Allocate a fresh label per basic block
            //
            self.labels.clear();
            for lir_basic_block in lir_function.basic_blocks() {
                let asm_label = AsmLabel::new(LABEL_COUNT.fetch_add(1, atomic::Ordering::Relaxed));

                // Update map from LIR to Asm labels
                let lir_label = lir_basic_block.label();
                self.labels.insert(lir_label.clone(), asm_label);
            }

            //
            // Allocate spill slots for every operand associated with an instruction that requires
            // special registers.
            //
            self.spill_slots.clear();
            let lir_tmp_registers = [LirPhysRegister::RAX, LirPhysRegister::RCX];
            let mut lir_req_registers = BTreeSet::new();
            for lir_basic_block in lir_function.basic_blocks() {
                for lir_instruction in lir_basic_block.instructions() {
                    match lir_instruction {
                        crate::lowered::instruction::Instruction::UDiv(lir_div) => {
                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_quotient()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_remainder()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_dividend()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_divisor()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            lir_req_registers.insert(LirPhysRegister::RAX);
                            lir_req_registers.insert(LirPhysRegister::RDX);
                        }
                        crate::lowered::instruction::Instruction::SDiv(lir_div) => {
                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_quotient()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_remainder()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_dividend()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_div.get_divisor()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            lir_req_registers.insert(LirPhysRegister::RAX);
                            lir_req_registers.insert(LirPhysRegister::RDX);
                        }
                        crate::lowered::instruction::Instruction::Shift(lir_shift) => {
                            if let LirOperand::PhysicalRegister(lir_phys_reg) = lir_shift.get_src()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) = lir_shift.get_dst()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            lir_req_registers.insert(LirPhysRegister::RCX);
                        }
                        crate::lowered::instruction::Instruction::AtomicCompareExchange(
                            lir_cmpxchg,
                        ) => {
                            if let LirOperand::PhysicalRegisterPair(
                                lir_phys_reg_a,
                                lir_phys_reg_b,
                            ) = lir_cmpxchg.get_dst()
                            {
                                lir_req_registers.insert(lir_phys_reg_a.resize(arch::WORD_SIZE));
                                lir_req_registers.insert(lir_phys_reg_b.resize(arch::WORD_SIZE));
                            }

                            if let LirOperand::PhysicalRegisterIndirect(LirPhysRegisterIndirect {
                                phys_reg: lir_phys_reg,
                                ..
                            }) = lir_cmpxchg.get_src()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_cmpxchg.get_expected()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            if let LirOperand::PhysicalRegister(lir_phys_reg) =
                                lir_cmpxchg.get_desired()
                            {
                                let lir_phys_reg = lir_phys_reg.resize(arch::WORD_SIZE);
                                lir_req_registers.insert(lir_phys_reg);
                            }

                            lir_req_registers.insert(LirPhysRegister::RAX);
                            lir_req_registers.insert(LirPhysRegister::RCX);
                            lir_req_registers.insert(LirPhysRegister::RDX);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                }
            }
            let mut lir_spillable_registers = lir_req_registers;
            lir_spillable_registers.extend(lir_tmp_registers);
            for lir_spillable_register in lir_spillable_registers {
                let lir_spill_slot =
                    lir_function.allocate_symbol(arch::WORD_SIZE as u32, arch::WORD_SIZE as u32);
                self.spill_slots
                    .insert(lir_spillable_register, lir_spill_slot);
            }

            //
            // Check for variadic functions and prepare necessary structs
            //
            let is_variadic = lir_function.is_variadic();
            let lir_va_reg_save_area = match is_variadic {
                true => Some(lir_function.allocate_symbol(48, 8)),
                false => None,
            };

            //
            // Sort local variables by alignment
            //
            let mut local_symbols: Vec<_> = lir_function.local_symbols().cloned().collect();
            local_symbols.sort_by(|x, y| y.alignment.cmp(&x.alignment));
            if let Some(local_symbol) = local_symbols.first() {
                if local_symbol.alignment as usize > arch::STACK_ALIGNMENT {
                    todo!("Unnatural alignment of local variables is currently unsupported");
                }
            }

            //
            // Calculate stack layout based on required alignment/size
            //
            self.stack_frame.clear();
            let mut stack_frame_size = 0;
            for local_symbol in local_symbols.iter().cloned() {
                let alignment = local_symbol.alignment;
                let size = local_symbol.size;

                // Allocate memory
                stack_frame_size += size;

                // Meet required alignment
                stack_frame_size = (stack_frame_size + alignment - 1) & !(alignment - 1);

                log::trace!(
                    "Local Symbol \"{}\" (size: {}, alignment: {}) at -{}(%rbp)",
                    local_symbol,
                    size,
                    alignment,
                    stack_frame_size
                );

                let prior = self.stack_frame.insert(local_symbol, stack_frame_size);
                if let Some(local_symbol) = prior {
                    panic!("Found duplicate local symbol: {}", local_symbol);
                }
            }
            stack_frame_size = (stack_frame_size + arch::STACK_ALIGNMENT as u32 - 1)
                & !(arch::STACK_ALIGNMENT as u32 - 1);

            //
            // Generate function prologue:
            //
            let mut asm_basic_block = AsmBasicBlock::new();

            // push %rbp
            asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(
                AsmOperand::Register(AsmRegister::RBP),
            )));
            // mov %rsp, %rbp
            asm_basic_block.append_instruction(AsmInstruction::Mov(AsmMov::new(
                AsmOperand::Register(AsmRegister::RSP),
                AsmOperand::Register(AsmRegister::RBP),
            )));
            // sub %rsp, $x
            asm_basic_block.append_instruction(AsmInstruction::Sub(AsmSub::new(
                AsmOperand::Immediate(AsmImmediate::Immediate32(
                    i32::try_from(stack_frame_size).unwrap(),
                )),
                AsmOperand::Register(AsmRegister::RSP),
            )));
            // XXX: Inline first part of llvm.va_start
            if is_variadic {
                let lir_va_reg_save_area = lir_va_reg_save_area.as_ref().unwrap();

                // Store parameter, that are passed in registers, in register save area
                let asm_reg_save = self.assemble_lir_local_symbol(jit, &lir_va_reg_save_area);
                let asm_registers = &[
                    AsmOperand::Register(AsmRegister::RDI),
                    AsmOperand::Register(AsmRegister::RSI),
                    AsmOperand::Register(AsmRegister::RDX),
                    AsmOperand::Register(AsmRegister::RCX),
                    AsmOperand::Register(AsmRegister::R8),
                    AsmOperand::Register(AsmRegister::R9),
                ];

                for (i, asm_src) in asm_registers.into_iter().enumerate() {
                    let asm_dst = match asm_reg_save {
                        AsmMemory {
                            size,
                            base: Some(base),
                            symbol: None,
                            index: None,
                            scale: _,
                            displacement: Some(displacement),
                        } => {
                            let displacement = match displacement {
                                AsmImmediate::Immediate8(immediate) => {
                                    AsmImmediate::Immediate8(immediate + 8 * i as i8)
                                }
                                AsmImmediate::Immediate16(immediate) => {
                                    AsmImmediate::Immediate16(immediate + 8 * i as i16)
                                }
                                AsmImmediate::Immediate32(immediate) => {
                                    AsmImmediate::Immediate32(immediate + 8 * i as i32)
                                }
                                AsmImmediate::Immediate64(immediate) => {
                                    AsmImmediate::Immediate64(immediate + 8 * i as i64)
                                }
                            };
                            AsmOperand::Memory(AsmMemory::base_displacement(
                                size,
                                base,
                                displacement,
                            ))
                        }
                        _ => panic!(),
                    };

                    let asm_mov = AsmInstruction::Mov(AsmMov::new(asm_src.clone(), asm_dst));
                    asm_basic_block.append_instruction(asm_mov);
                }
            }

            // Move instruction for receiving stack parameter (starting at seventh parameter)
            let mut i = 0;
            let mut lir_virt_reg_iter = lir_function
                .virt_parameter_iter()
                .skip(arch::NUM_PARAM_REGS);
            let mut lir_phys_reg_iter = lir_function
                .phys_parameter_iter()
                .skip(arch::NUM_PARAM_REGS);
            while let (Some(_), Some(lir_phys_reg)) =
                (lir_virt_reg_iter.next(), lir_phys_reg_iter.next())
            {
                if let Some(lir_phys_reg) = lir_phys_reg {
                    let asm_src = AsmOperand::Memory(AsmMemory::base_displacement(
                        8,
                        AsmRegister::RSP,
                        AsmImmediate::Immediate64(stack_frame_size as i64 + 16 + i * 8),
                    ));
                    let asm_dst = self
                        .assemble_lir_operand(jit, &LirOperand::PhysicalRegister(*lir_phys_reg));
                    let asm_mov = AsmInstruction::Mov(AsmMov::new(asm_src, asm_dst));
                    asm_basic_block.append_instruction(asm_mov);
                }

                i += 1;
            }
            asm_function.append_basic_block(asm_basic_block);

            //
            // Update instructions
            //
            for lir_basic_block in lir_function.regular_basic_blocks_mut() {
                let mut asm_basic_block = AsmBasicBlock::new();
                let lir_basic_block_id = lir_basic_block.get_id();

                // Insert assembly label
                asm_basic_block.append_instruction(AsmInstruction::Label(
                    *self.labels.get(lir_basic_block.label()).unwrap(),
                ));

                // Generate assemly sequence for each instruction
                for lir_instruction in lir_basic_block.instructions_mut() {
                    log::trace!("Processing: {}", lir_instruction);
                    let lir_instruction_idx = lir_instruction.get_idx();
                    let lir_position =
                        Position::new(lir_function_idx, lir_basic_block_id, lir_instruction_idx);
                    match lir_instruction {
                        crate::lowered::instruction::Instruction::Add(lir_add) => {
                            let src = self.assemble_lir_operand(jit, lir_add.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_add.get_dst());
                            let mut asm_add = AsmInstruction::Add(AsmAdd::new(src, dst));
                            asm_add.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_add);
                        }
                        crate::lowered::instruction::Instruction::And(lir_and) => {
                            let src = self.assemble_lir_operand(jit, lir_and.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_and.get_dst());
                            let mut asm_and = AsmInstruction::And(AsmAnd::new(src, dst));
                            asm_and.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_and);
                        }
                        crate::lowered::instruction::Instruction::Call(lir_call) => {
                            if let LirOperand::Function(lir_function_idx) = lir_call.get_target() {
                                if let Some(lir_function) =
                                    jit.lowered_functions.get(&lir_function_idx)
                                {
                                    let identifier = lir_function.identifier();
                                    if identifier == "llvm.va_start" {
                                        let lir_va_reg_save_area =
                                            lir_va_reg_save_area.as_ref().unwrap();

                                        // XXX: Inline second part of llvm.va_start
                                        let (
                                            asm_dst_gp_offset,
                                            asm_dst_fp_offset,
                                            asm_dst_overflow_arg_area,
                                            asm_dst_reg_save_area,
                                        ) = match lir_call.get_parameters().next().unwrap() {
                                            LirOperand::PhysicalRegister(lir_base) => {
                                                let asm_base =
                                                    Self::assemble_static_lir_phys_reg(lir_base);
                                                let asm_dst_gp_offset = AsmOperand::Memory(
                                                    AsmMemory::base_displacement(
                                                        4,
                                                        asm_base,
                                                        AsmImmediate::Immediate8(0),
                                                    ),
                                                );
                                                let asm_dst_fp_offset = AsmOperand::Memory(
                                                    AsmMemory::base_displacement(
                                                        4,
                                                        asm_base,
                                                        AsmImmediate::Immediate8(4),
                                                    ),
                                                );
                                                let asm_dst_overflow_arg_area = AsmOperand::Memory(
                                                    AsmMemory::base_displacement(
                                                        8,
                                                        asm_base,
                                                        AsmImmediate::Immediate8(8),
                                                    ),
                                                );
                                                let asm_dst_reg_save_area = AsmOperand::Memory(
                                                    AsmMemory::base_displacement(
                                                        8,
                                                        asm_base,
                                                        AsmImmediate::Immediate8(16),
                                                    ),
                                                );
                                                (
                                                    asm_dst_gp_offset,
                                                    asm_dst_fp_offset,
                                                    asm_dst_overflow_arg_area,
                                                    asm_dst_reg_save_area,
                                                )
                                            }
                                            _ => panic!(),
                                        };

                                        let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                            AsmOperand::Immediate(AsmImmediate::Immediate32(8)),
                                            asm_dst_gp_offset,
                                        ));
                                        asm_basic_block.append_instruction(asm_mov);

                                        let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                            AsmOperand::Immediate(AsmImmediate::Immediate32(0)),
                                            asm_dst_fp_offset,
                                        ));
                                        asm_basic_block.append_instruction(asm_mov);

                                        let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                            AsmOperand::Register(AsmRegister::RBP),
                                            asm_dst_overflow_arg_area.clone(),
                                        ));
                                        asm_basic_block.append_instruction(asm_mov);

                                        let asm_sub = AsmInstruction::Add(AsmAdd::new(
                                            AsmOperand::Immediate(AsmImmediate::Immediate32(16)),
                                            asm_dst_overflow_arg_area,
                                        ));
                                        asm_basic_block.append_instruction(asm_sub);

                                        let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                            AsmOperand::Register(AsmRegister::RBP),
                                            asm_dst_reg_save_area.clone(),
                                        ));
                                        asm_basic_block.append_instruction(asm_mov);

                                        let asm_sub = AsmInstruction::Sub(AsmSub::new(
                                            AsmOperand::Immediate(AsmImmediate::Immediate32(
                                                *self
                                                    .stack_frame
                                                    .get(&lir_va_reg_save_area)
                                                    .unwrap()
                                                    as i32,
                                            )),
                                            asm_dst_reg_save_area,
                                        ));
                                        asm_basic_block.append_instruction(asm_sub);
                                        continue;
                                    } else if identifier == "llvm.va_end" {
                                        // Nothing to do here!
                                        continue;
                                    }
                                }
                            }

                            let target = self.assemble_lir_operand(jit, &lir_call.get_target());
                            let mut asm_call = AsmInstruction::Call(AsmCall::new(target));
                            asm_call.set_debug_loc(lir_call.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_call);
                        }
                        crate::lowered::instruction::Instruction::Cmp(lir_cmp) => {
                            let left_src = self.assemble_lir_operand(jit, lir_cmp.get_left_src());
                            let right_src = self.assemble_lir_operand(jit, lir_cmp.get_right_src());
                            let condition =
                                Self::assemble_static_lir_predicate(*lir_cmp.get_predicate());

                            let mut asm_cmp = AsmInstruction::Cmp(AsmCmp::new(left_src, right_src));
                            asm_cmp.set_debug_loc(lir_cmp.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_cmp);

                            if let Some(dst) = lir_cmp.get_dst() {
                                let mut dst = self.assemble_lir_operand(jit, dst);
                                if let AsmOperand::Register(dst) = &mut dst {
                                    *dst = dst.resize(1);
                                };
                                let asm_setcc =
                                    AsmInstruction::SetCC(AsmSetCC::new(condition, dst));
                                asm_basic_block.append_instruction(asm_setcc);
                            }
                        }
                        crate::lowered::instruction::Instruction::Jmp(lir_jmp) => {
                            let target = self.assemble_lir_operand(jit, &lir_jmp.get_target());
                            match lir_jmp.get_predicate() {
                                Some(LirPredicate::True) => {
                                    let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                    let condition = self.assemble_lir_operand(
                                        jit,
                                        lir_jmp.get_condition().as_ref().unwrap(),
                                    );
                                    let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                    asm_basic_block.append_instruction(asm_cmp);

                                    let mut asm_jmp = AsmInstruction::Jmp(AsmJmp::new(
                                        target,
                                        Some(AsmCondition::E),
                                    ));
                                    asm_jmp.set_debug_loc(lir_jmp.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                                Some(LirPredicate::False) => {
                                    let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                    let condition = self.assemble_lir_operand(
                                        jit,
                                        lir_jmp.get_condition().as_ref().unwrap(),
                                    );
                                    let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                    asm_basic_block.append_instruction(asm_cmp);

                                    let mut asm_jmp = AsmInstruction::Jmp(AsmJmp::new(
                                        target,
                                        Some(AsmCondition::NE),
                                    ));
                                    asm_jmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                                Some(lir_predicate) => {
                                    let condition =
                                        Self::assemble_static_lir_predicate(*lir_predicate);
                                    let mut asm_jmp =
                                        AsmInstruction::Jmp(AsmJmp::new(target, Some(condition)));
                                    asm_jmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                                None => {
                                    let mut asm_jmp =
                                        AsmInstruction::Jmp(AsmJmp::new(target, None));
                                    asm_jmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                            }
                        }
                        crate::lowered::instruction::Instruction::Lea(lir_lea) => {
                            let src = self.assemble_lir_operand(jit, lir_lea.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_lea.get_dst());
                            let index = lir_lea
                                .get_index()
                                .map(|index| self.assemble_lir_operand(jit, &index));
                            let scale = lir_lea
                                .get_scale()
                                .map(|scale| Self::assemble_static_lir_immediate(&scale));
                            let displacement = lir_lea.get_displacement().map(|displacement| {
                                Self::assemble_static_lir_immediate(&displacement)
                            });

                            let (displacement, overflow_displacement) = match displacement {
                                Some(displacement) => {
                                    let value: i64 = displacement.try_into().unwrap();
                                    let (min, max) =
                                        match arch::SUPPORTED_DISPLACEMENT_SIZE_INSTRUCTIONS {
                                            1 => (i8::MIN as i64, i8::MAX as i64),
                                            2 => (i16::MIN as i64, i16::MAX as i64),
                                            3 => (i32::MIN as i64, i32::MAX as i64),
                                            4 => (i64::MIN as i64, i64::MAX as i64),
                                            _ => panic!(),
                                        };

                                    if value < min {
                                        (
                                            Some(AsmImmediate::Immediate64(min)),
                                            Some(AsmImmediate::Immediate64(value - min)),
                                        )
                                    } else if value > max {
                                        (
                                            Some(AsmImmediate::Immediate64(max)),
                                            Some(AsmImmediate::Immediate64(value - max)),
                                        )
                                    } else {
                                        (Some(displacement), None)
                                    }
                                }
                                None => (None, None),
                            };

                            let mut asm_lea = match (&src, &index, scale, displacement) {
                                (AsmOperand::Memory(src), None, None, None) => AsmInstruction::Lea(AsmLea::new(AsmOperand::Memory(src.clone()), dst.clone())),
                                (AsmOperand::Memory(AsmMemory { size, base: Some(mem_base), index: None, scale: _, displacement: mem_displacement, symbol: None}), Some(AsmOperand::Immediate(lea_index)), Some(lea_scale), lea_displacement) => {
                                    let mem_displacement: i64 = match mem_displacement {
                                        Some(mem_displacement) => (*mem_displacement).try_into().unwrap(),
                                        None => 0,
                                    };
                                    let lea_index: i64 = (*lea_index).try_into().unwrap();
                                    let lea_scale: i64 = lea_scale.try_into().unwrap();
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = mem_displacement + lea_displacement + lea_index * lea_scale;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_displacement(*size, *mem_base, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                (AsmOperand::Memory(AsmMemory { size, base: Some(mem_base), index: None, scale: _, displacement: mem_displacement, symbol: None}), None, _, lea_displacement) => {
                                    let mem_displacement: i64 = match mem_displacement {
                                        Some(mem_displacement) => (*mem_displacement).try_into().unwrap(),
                                        None => 0,
                                    };
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = mem_displacement + lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_displacement(*size, *mem_base, displacement));

                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                (AsmOperand::Register(reg), None, _, lea_displacement) => {
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_displacement(8, *reg, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                (AsmOperand::Memory(AsmMemory { size, base: Some(mem_base), index: None, scale: _, displacement: mem_displacement, symbol: None}), Some(AsmOperand::Register(lea_index)), Some(lea_scale), lea_displacement) => {
                                    let mem_displacement: i64 = match mem_displacement {
                                        Some(mem_displacement) => (*mem_displacement).try_into().unwrap(),
                                        None => 0,
                                    };
                                    let lea_scale: i64 = lea_scale.try_into().unwrap();
                                    let lea_scale = AsmScale::try_from(lea_scale).expect("Unable to convert");
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = mem_displacement + lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_index_scale_displacement(*size, *mem_base, *lea_index, lea_scale, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                (AsmOperand::Register(reg), Some(AsmOperand::Register(lea_index)), Some(lea_scale), lea_displacement) => {
                                    let lea_scale: i64 = lea_scale.try_into().unwrap();
                                    let lea_scale = AsmScale::try_from(lea_scale).expect("Unable to convert");
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let lea_index = match lea_index.size() == 8 {
                                        true => *lea_index,
                                        false => {
                                            let new_reg = lea_index.resize(arch::WORD_SIZE);
                                            let asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(AsmOperand::Register(*lea_index), AsmOperand::Register(new_reg)));
                                            asm_basic_block.append_instruction(asm_movsx);
                                            new_reg
                                        }
                                    };
                                    let displacement = lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_index_scale_displacement(8, *reg, lea_index, lea_scale, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                (AsmOperand::Register(reg), Some(AsmOperand::Immediate(lea_index)), Some(lea_scale), lea_displacement) => {
                                    let lea_index: i64 = lea_index.clone().try_into().unwrap();
                                    let lea_scale: i64 = lea_scale.try_into().unwrap();
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = lea_displacement + lea_index * lea_scale;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_displacement(8, *reg, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                (AsmOperand::Symbol(symbol_id) , None, None, None) => {
                                    let symbol = match self.function_symbols.get(symbol_id) {
                                        Some(sybmol) => sybmol,
                                        None => {
                                            self.global_var_symbols.get(symbol_id).unwrap()
                                        }
                                    };
                                    let src = AsmOperand::Memory(AsmMemory::symbol(symbol.size(), symbol_id.clone()));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                _ => todo!("Did not expect following as valid combination for LEA instruction: src: {:?}, dst: {:?}, index: {:?}, scale: {:?}, displacement: {:?}", src, dst, index, scale, displacement),
                            };
                            asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_lea);

                            if let Some(displacement) = overflow_displacement {
                                let asm_add = AsmInstruction::Add(AsmAdd::new(
                                    AsmOperand::Immediate(displacement),
                                    dst,
                                ));
                                asm_basic_block.append_instruction(asm_add);
                            }
                        }
                        crate::lowered::instruction::Instruction::Mov(lir_mov) => {
                            let src = self.assemble_lir_operand(jit, lir_mov.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_mov.get_dst());

                            match (src, dst) {
                                (AsmOperand::Immediate(src), AsmOperand::Register(dst)) => {
                                    let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Immediate(src),
                                        AsmOperand::Register(dst),
                                    ));
                                    asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_mov);
                                }
                                (AsmOperand::Immediate(src), AsmOperand::Memory(dst)) => {
                                    let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Immediate(src),
                                        AsmOperand::Memory(dst),
                                    ));
                                    asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_mov);
                                }
                                (AsmOperand::Register(src), AsmOperand::Register(dst)) => {
                                    let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Register(src),
                                        AsmOperand::Register(dst),
                                    ));
                                    asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_mov);
                                }
                                (AsmOperand::Register(src), AsmOperand::Memory(dst)) => {
                                    let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Register(src),
                                        AsmOperand::Memory(dst),
                                    ));
                                    asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_mov);
                                }
                                (AsmOperand::Memory(src), AsmOperand::Register(dst)) => {
                                    let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Memory(src),
                                        AsmOperand::Register(dst),
                                    ));
                                    asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_mov);
                                }
                                // XXX: Handle following code
                                //   %1 = alloca i64, align 8
                                //   %2 = alloca ptr, align 8
                                //   Store ptr %1, ptr %s, align 8
                                (
                                    AsmOperand::Memory(AsmMemory {
                                        size: _,
                                        base: Some(base),
                                        symbol: None,
                                        index: None,
                                        scale: _,
                                        displacement: Some(displacement),
                                    }),
                                    AsmOperand::Memory(dst),
                                ) => {
                                    log::warn!("Assume storing address of local variable to other local variable!");

                                    let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                        AsmOperand::Register(base),
                                        AsmOperand::Memory(dst.clone()),
                                    ));
                                    asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_mov);

                                    let asm_add = AsmInstruction::Add(AsmAdd::new(
                                        AsmOperand::Immediate(displacement.resize(arch::WORD_SIZE)),
                                        AsmOperand::Memory(dst),
                                    ));
                                    asm_basic_block.append_instruction(asm_add);
                                }
                                (AsmOperand::Symbol(src), AsmOperand::Register(dst)) => {
                                    let mut asm_lea = AsmInstruction::Lea(AsmLea::new(
                                        AsmOperand::Symbol(src),
                                        AsmOperand::Register(dst),
                                    ));
                                    asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_lea);
                                }
                                (AsmOperand::Symbol(src), AsmOperand::Memory(dst)) => {
                                    let mut asm_lea = AsmInstruction::Lea(AsmLea::new(
                                        AsmOperand::Symbol(src),
                                        AsmOperand::Memory(dst),
                                    ));
                                    asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                    asm_basic_block.append_instruction(asm_lea);
                                }
                                (src, dst) => panic!(
                                    "Unexpected source/destination combination for MOV: {}/{}",
                                    src, dst
                                ),
                            }
                        }
                        crate::lowered::instruction::Instruction::MovSx(lir_movsx) => {
                            let src = self.assemble_lir_operand(jit, lir_movsx.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_movsx.get_dst());

                            let mut asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(src, dst));
                            asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_movsx);
                        }
                        crate::lowered::instruction::Instruction::MovZx(lir_movzx) => {
                            let src = self.assemble_lir_operand(jit, lir_movzx.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_movzx.get_dst());

                            let mut asm_movsx = AsmInstruction::MovZX(AsmMovZX::new(src, dst));
                            asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_movsx);
                        }
                        crate::lowered::instruction::Instruction::Mul(lir_mul) => {
                            let src = self.assemble_lir_operand(jit, lir_mul.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_mul.get_dst());

                            let mut asm_imul = AsmInstruction::IMul(AsmIMul::new(src, dst));
                            asm_imul.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_imul);
                        }
                        crate::lowered::instruction::Instruction::CMov(lir_cmov) => {
                            let src = match self.assemble_lir_operand(jit, lir_cmov.get_src()) {
                                AsmOperand::Register(asm_reg) if asm_reg.size() == 1 => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                operand => operand,
                            };
                            let dst = match self.assemble_lir_operand(jit, lir_cmov.get_dst()) {
                                AsmOperand::Register(asm_reg) if asm_reg.size() == 1 => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                operand => operand,
                            };

                            let condition =
                                self.assemble_lir_operand(jit, &lir_cmov.get_condition());
                            let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                            let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                            asm_basic_block.append_instruction(asm_cmp);

                            let condition = match lir_cmov.get_predicate() {
                                LirPredicate::True => AsmCondition::E,
                                LirPredicate::False => AsmCondition::NE,
                                _ => panic!(
                                    "Did not expectd {:?} as condition of (LIR) CMOV instruction",
                                    lir_cmov.get_predicate()
                                ),
                            };
                            let mut asm_mov =
                                AsmInstruction::CMov(AsmCMov::new(src, dst, condition));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);
                        }
                        crate::lowered::instruction::Instruction::Push(lir_push) => {
                            let lir_src = lir_push.get_src();
                            let asm_src = match self.assemble_lir_operand(jit, lir_src) {
                                AsmOperand::Register(asm_reg) => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                AsmOperand::Immediate(asm_immediate) => {
                                    AsmOperand::Immediate(asm_immediate.resize(arch::WORD_SIZE))
                                }
                                _ => panic!(),
                            };

                            let mut asm_push = AsmInstruction::Push(AsmPush::new(asm_src));
                            asm_push.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_push);
                        }
                        crate::lowered::instruction::Instruction::Pop(lir_pop) => {
                            let lir_dst = lir_pop.get_dst();
                            let asm_dst = match self.assemble_lir_operand(jit, lir_dst) {
                                AsmOperand::Register(asm_reg) => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                _ => panic!(),
                            };
                            let mut asm_pop = AsmInstruction::Pop(AsmPop::new(asm_dst));
                            asm_pop.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_pop);
                        }
                        crate::lowered::instruction::Instruction::Unreachable(lir_unreachable) => {
                            // Generate trapping instruction
                            let mut asm_int3 = AsmInstruction::Int3(AsmInt3::new());
                            asm_int3.set_debug_loc(lir_unreachable.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_int3);
                        }
                        crate::lowered::instruction::Instruction::Ret(_) => {
                            // mov %rbp, %rsp
                            let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                AsmOperand::Register(AsmRegister::RBP),
                                AsmOperand::Register(AsmRegister::RSP),
                            ));
                            asm_basic_block.append_instruction(asm_mov);

                            // pop %rbp
                            let asm_pop = AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(
                                AsmRegister::RBP,
                            )));
                            asm_basic_block.append_instruction(asm_pop);

                            // ret
                            let mut asm_ret = AsmInstruction::Ret(AsmRet::new());
                            asm_ret.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_ret);
                        }
                        crate::lowered::instruction::Instruction::Sub(lir_sub) => {
                            let src = self.assemble_lir_operand(jit, lir_sub.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_sub.get_dst());
                            let mut asm_sub = AsmInstruction::Sub(AsmSub::new(src, dst));
                            asm_sub.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_sub);
                        }
                        crate::lowered::instruction::Instruction::Shift(lir_shift) => {
                            let lir_dst_operand = lir_shift.get_dst();
                            let lir_dst_reg = match lir_dst_operand {
                                LirOperand::PhysicalRegister(lir_phys_reg) => lir_phys_reg,
                                _ => panic!(),
                            };
                            let lir_src_operand = lir_shift.get_src();

                            let lir_tmp_src_reg =
                                LirPhysRegister::RCX.resize(lir_src_operand.try_size().unwrap());
                            let lir_tmp_dst_reg = LirPhysRegister::RAX.resize(lir_dst_reg.size());

                            // Step 1: Save all input registers
                            if let Some(asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(jit, lir_src_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            match self.try_gen_lir_operand_to_spill_slot(jit, lir_dst_operand) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => panic!(),
                            };
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_src_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_dst_reg),
                            );

                            // Step 2: Overwrite input registers
                            match self.try_gen_lir_spill_slot_to_other_operand(
                                jit,
                                lir_src_operand,
                                &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => {
                                    asm_basic_block.append_instruction(AsmInstruction::Mov(
                                        AsmMov::new(
                                            self.assemble_lir_operand(jit, lir_src_operand),
                                            AsmOperand::Register(
                                                Self::assemble_static_lir_phys_reg(
                                                    &lir_tmp_src_reg,
                                                ),
                                            ),
                                        ),
                                    ));
                                }
                            };
                            match self.try_gen_lir_spill_slot_to_other_operand(
                                jit,
                                lir_dst_operand,
                                &LirOperand::PhysicalRegister(lir_tmp_dst_reg),
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => panic!(),
                            };

                            // Step 3: Execute actual instruction
                            let asm_src = AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                                &lir_tmp_src_reg,
                            ));
                            let asm_dst = AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                                &lir_tmp_dst_reg,
                            ));
                            let mut asm_instruction =
                                match (lir_shift.get_mode(), lir_shift.get_direction()) {
                                    (LirShiftMode::Arithmtic, LirShiftDirection::Left) => {
                                        AsmInstruction::SAL(AsmSAL::new(asm_src, asm_dst))
                                    }
                                    (LirShiftMode::Arithmtic, LirShiftDirection::Right) => {
                                        AsmInstruction::SAR(AsmSAR::new(asm_src, asm_dst))
                                    }
                                    (LirShiftMode::Logical, LirShiftDirection::Left) => {
                                        AsmInstruction::SHL(AsmSHL::new(asm_src, asm_dst))
                                    }
                                    (LirShiftMode::Logical, LirShiftDirection::Right) => {
                                        AsmInstruction::SHR(AsmSHR::new(asm_src, asm_dst))
                                    }
                                };
                            asm_instruction.set_debug_loc(lir_shift.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_instruction);

                            // Step 4: Move tmp dst to dst
                            asm_basic_block.append_instruction(self.gen_move_lir_reg(
                                jit,
                                &lir_tmp_dst_reg,
                                &lir_dst_reg,
                            ));

                            // Step 5: Restore all input registers
                            if let LirOperand::PhysicalRegister(lir_src_reg) = lir_src_operand {
                                if !LirPhysRegister::in_group(*lir_src_reg, *lir_dst_reg) {
                                    asm_basic_block.append_instruction(
                                        self.gen_lir_spill_slot_to_reg(jit, &lir_src_reg),
                                    );
                                }
                            }
                            if !LirPhysRegister::in_group(lir_tmp_dst_reg, *lir_dst_reg)
                                && lifetimes.is_alive(
                                    &LirOperand::PhysicalRegister(lir_tmp_dst_reg),
                                    &lir_position,
                                )
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(jit, &lir_tmp_dst_reg),
                                );
                            }
                            if !LirPhysRegister::in_group(lir_tmp_src_reg, *lir_dst_reg)
                                && lifetimes.is_alive(
                                    &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                                    &lir_position,
                                )
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(jit, &lir_tmp_src_reg),
                                );
                            }
                        }
                        crate::lowered::instruction::Instruction::Or(lir_or) => {
                            let src = self.assemble_lir_operand(jit, lir_or.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_or.get_dst());
                            let mut asm_or = AsmInstruction::Or(AsmOr::new(src, dst));
                            asm_or.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_or);
                        }
                        crate::lowered::instruction::Instruction::Xor(lir_xor) => {
                            let src = self.assemble_lir_operand(jit, lir_xor.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_xor.get_dst());
                            let mut asm_and = AsmInstruction::Xor(AsmXor::new(src, dst));
                            asm_and.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_and);
                        }
                        crate::lowered::instruction::Instruction::UDiv(lir_udiv) => {
                            let lir_src_dividend_operand = lir_udiv.get_dividend();
                            let asm_src_dividend_operand =
                                self.assemble_lir_operand(jit, lir_src_dividend_operand);

                            let lir_src_divisor_operand = lir_udiv.get_divisor();
                            let asm_src_divisor_operand =
                                self.assemble_lir_operand(jit, lir_src_divisor_operand);

                            let lir_dst_quotient_operand = lir_udiv.get_quotient();
                            let lir_dst_quotient_reg = match &lir_dst_quotient_operand {
                                LirOperand::PhysicalRegister(lir_phys_reg) => *lir_phys_reg,
                                _ => panic!(),
                            };

                            let lir_dst_remainder_operand = lir_udiv.get_remainder();
                            let lir_dst_remainder_reg = match &lir_dst_remainder_operand {
                                LirOperand::PhysicalRegister(lir_phys_reg) => *lir_phys_reg,
                                _ => panic!(),
                            };

                            let lir_tmp_upper_dividend_remainder_reg =
                                LirPhysRegister::RDX.resize(lir_dst_remainder_reg.size());
                            let lir_tmp_upper_dividend_remainder_operand =
                                LirOperand::PhysicalRegister(lir_tmp_upper_dividend_remainder_reg);

                            let lir_tmp_lower_dividend_quotient_reg =
                                LirPhysRegister::RAX.resize(lir_dst_quotient_reg.size());
                            let lir_tmp_lower_dividend_quotient_operand =
                                LirOperand::PhysicalRegister(lir_tmp_lower_dividend_quotient_reg);
                            let asm_tmp_lower_dividend_quotient_reg =
                                Self::assemble_static_lir_phys_reg(
                                    &lir_tmp_lower_dividend_quotient_reg,
                                );
                            let asm_tmp_lower_dividend_quotient_operand =
                                AsmOperand::Register(asm_tmp_lower_dividend_quotient_reg.clone());

                            let lir_tmp_divisor_reg = LirPhysRegister::RCX
                                .resize(lir_src_divisor_operand.try_size().unwrap());
                            let lir_tmp_divisor_operand =
                                LirOperand::PhysicalRegister(lir_tmp_divisor_reg);
                            let asm_tmp_divisor_reg =
                                Self::assemble_static_lir_phys_reg(&lir_tmp_divisor_reg);
                            let asm_tmp_divisor_operand = AsmOperand::Register(asm_tmp_divisor_reg);

                            // Step 1: Save all input registers
                            if let Some(asm_instruction) = self
                                .try_gen_lir_operand_to_spill_slot(jit, &lir_src_dividend_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(asm_instruction) = self
                                .try_gen_lir_operand_to_spill_slot(jit, &lir_src_divisor_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                jit,
                                &lir_tmp_upper_dividend_remainder_reg,
                            ));
                            asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                jit,
                                &lir_tmp_lower_dividend_quotient_reg,
                            ));
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_divisor_reg),
                            );

                            // Step 2: Overwrite input registers
                            match self.try_gen_lir_spill_slot_to_other_operand(
                                jit,
                                lir_src_dividend_operand,
                                &lir_tmp_lower_dividend_quotient_operand,
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => {
                                    asm_basic_block.append_instruction(AsmInstruction::Mov(
                                        AsmMov::new(
                                            asm_src_dividend_operand,
                                            asm_tmp_lower_dividend_quotient_operand,
                                        ),
                                    ));
                                }
                            }

                            match self.try_gen_lir_spill_slot_to_other_operand(
                                jit,
                                lir_src_divisor_operand,
                                &lir_tmp_divisor_operand,
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => {
                                    asm_basic_block.append_instruction(AsmInstruction::Mov(
                                        AsmMov::new(
                                            asm_src_divisor_operand,
                                            asm_tmp_divisor_operand.clone(),
                                        ),
                                    ));
                                }
                            }

                            // Step 3: Append actual instruction
                            match lir_dst_quotient_reg.size() {
                                2 => asm_basic_block.append_instruction(AsmInstruction::Xor(
                                    AsmXor::new(
                                        AsmOperand::Register(AsmRegister::DX),
                                        AsmOperand::Register(AsmRegister::DX),
                                    ),
                                )),
                                4 => asm_basic_block.append_instruction(AsmInstruction::Xor(
                                    AsmXor::new(
                                        AsmOperand::Register(AsmRegister::EDX),
                                        AsmOperand::Register(AsmRegister::EDX),
                                    ),
                                )),
                                8 => asm_basic_block.append_instruction(AsmInstruction::Xor(
                                    AsmXor::new(
                                        AsmOperand::Register(AsmRegister::RDX),
                                        AsmOperand::Register(AsmRegister::RDX),
                                    ),
                                )),
                                size => panic!("Unexpected quotient size: {size:#x}"),
                            };
                            let mut asm_div =
                                AsmInstruction::Div(AsmDiv::new(asm_tmp_divisor_operand));
                            asm_div.set_debug_loc(lir_udiv.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_div);

                            // Step 4: Move tmp dst to dst
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    jit,
                                    &lir_tmp_upper_dividend_remainder_operand,
                                    lir_dst_remainder_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(jit, &lir_dst_remainder_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    jit,
                                    &lir_tmp_lower_dividend_quotient_operand,
                                    lir_dst_quotient_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(jit, &lir_dst_quotient_reg),
                            );

                            // Step 5: Restore all input registers
                            if let LirOperand::PhysicalRegister(lir_src_dividend_reg) =
                                lir_src_dividend_operand
                            {
                                if !LirPhysRegister::in_group(
                                    *lir_src_dividend_reg,
                                    lir_dst_quotient_reg,
                                ) && !LirPhysRegister::in_group(
                                    *lir_src_dividend_reg,
                                    lir_dst_remainder_reg,
                                ) {
                                    if let Some(asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(
                                            jit,
                                            lir_src_dividend_operand,
                                        )
                                    {
                                        asm_basic_block.append_instruction(asm_instruction);
                                    }
                                }
                            }
                            if let LirOperand::PhysicalRegister(lir_src_divisor_reg) =
                                lir_src_divisor_operand
                            {
                                if !LirPhysRegister::in_group(
                                    *lir_src_divisor_reg,
                                    lir_dst_quotient_reg,
                                ) && !LirPhysRegister::in_group(
                                    *lir_src_divisor_reg,
                                    lir_tmp_upper_dividend_remainder_reg,
                                ) {
                                    if let Some(asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(
                                            jit,
                                            lir_src_divisor_operand,
                                        )
                                    {
                                        asm_basic_block.append_instruction(asm_instruction);
                                    }
                                }
                            }
                            if !LirPhysRegister::in_group(
                                lir_tmp_upper_dividend_remainder_reg,
                                lir_dst_quotient_reg,
                            ) && !LirPhysRegister::in_group(
                                lir_tmp_upper_dividend_remainder_reg,
                                lir_dst_remainder_reg,
                            ) && lifetimes
                                .is_alive(&lir_tmp_upper_dividend_remainder_operand, &lir_position)
                            {
                                asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                    jit,
                                    &lir_tmp_upper_dividend_remainder_reg,
                                ));
                            }
                            if !LirPhysRegister::in_group(
                                lir_tmp_lower_dividend_quotient_reg,
                                lir_dst_quotient_reg,
                            ) && !LirPhysRegister::in_group(
                                lir_tmp_lower_dividend_quotient_reg,
                                lir_dst_remainder_reg,
                            ) && lifetimes
                                .is_alive(&lir_tmp_lower_dividend_quotient_operand, &lir_position)
                            {
                                asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                    jit,
                                    &lir_tmp_lower_dividend_quotient_reg,
                                ));
                            }
                            if !LirPhysRegister::in_group(lir_tmp_divisor_reg, lir_dst_quotient_reg)
                                && !LirPhysRegister::in_group(
                                    lir_tmp_divisor_reg,
                                    lir_dst_remainder_reg,
                                )
                                && lifetimes.is_alive(&lir_tmp_divisor_operand, &lir_position)
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_divisor_reg),
                                );
                            }
                        }
                        crate::lowered::instruction::Instruction::SDiv(lir_sdiv) => {
                            let lir_src_dividend_operand = lir_sdiv.get_dividend();
                            let asm_src_dividend_operand =
                                self.assemble_lir_operand(jit, lir_src_dividend_operand);

                            let lir_src_divisor_operand = lir_sdiv.get_divisor();
                            let asm_src_divisor_operand =
                                self.assemble_lir_operand(jit, lir_src_divisor_operand);

                            let lir_dst_quotient_operand = lir_sdiv.get_quotient().clone();
                            let lir_dst_quotient_reg = match &lir_dst_quotient_operand {
                                LirOperand::PhysicalRegister(lir_phys_reg) => *lir_phys_reg,
                                _ => panic!(),
                            };

                            let lir_dst_remainder_operand = lir_sdiv.get_remainder().clone();
                            let lir_dst_remainder_reg = match &lir_dst_remainder_operand {
                                LirOperand::PhysicalRegister(lir_phys_reg) => *lir_phys_reg,
                                _ => panic!(),
                            };

                            let lir_tmp_upper_dividend_remainder_reg =
                                LirPhysRegister::RDX.resize(lir_dst_remainder_reg.size());
                            let lir_tmp_upper_dividend_remainder_operand =
                                LirOperand::PhysicalRegister(lir_tmp_upper_dividend_remainder_reg);

                            let lir_tmp_lower_dividend_quotient_reg =
                                LirPhysRegister::RAX.resize(lir_dst_quotient_reg.size());
                            let lir_tmp_lower_dividend_quotient_operand =
                                LirOperand::PhysicalRegister(lir_tmp_lower_dividend_quotient_reg);
                            let asm_tmp_lower_dividend_quotient_reg =
                                Self::assemble_static_lir_phys_reg(
                                    &lir_tmp_lower_dividend_quotient_reg,
                                );
                            let asm_tmp_lower_dividend_quotient_operand =
                                AsmOperand::Register(asm_tmp_lower_dividend_quotient_reg.clone());

                            let lir_tmp_divisor_reg = LirPhysRegister::RCX
                                .resize(lir_src_divisor_operand.try_size().unwrap());
                            let lir_tmp_divisor_operand =
                                LirOperand::PhysicalRegister(lir_tmp_divisor_reg);
                            let asm_tmp_divisor_reg =
                                Self::assemble_static_lir_phys_reg(&lir_tmp_divisor_reg);
                            let asm_tmp_divisor_operand = AsmOperand::Register(asm_tmp_divisor_reg);

                            // Step 1: Save all input registers
                            if let Some(asm_instruction) = self
                                .try_gen_lir_operand_to_spill_slot(jit, lir_src_dividend_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(jit, lir_src_divisor_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                jit,
                                &lir_tmp_upper_dividend_remainder_reg,
                            ));
                            asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                jit,
                                &lir_tmp_lower_dividend_quotient_reg,
                            ));
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_divisor_reg),
                            );

                            // Step 2: Overwrite input registers
                            match self.try_gen_lir_spill_slot_to_other_operand(
                                jit,
                                lir_src_dividend_operand,
                                &lir_tmp_lower_dividend_quotient_operand,
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => {
                                    asm_basic_block.append_instruction(AsmInstruction::Mov(
                                        AsmMov::new(
                                            asm_src_dividend_operand,
                                            asm_tmp_lower_dividend_quotient_operand,
                                        ),
                                    ));
                                }
                            }

                            match self.try_gen_lir_spill_slot_to_other_operand(
                                jit,
                                lir_src_divisor_operand,
                                &lir_tmp_divisor_operand,
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => {
                                    asm_basic_block.append_instruction(AsmInstruction::Mov(
                                        AsmMov::new(
                                            asm_src_divisor_operand,
                                            asm_tmp_divisor_operand.clone(),
                                        ),
                                    ));
                                }
                            }

                            // Step 3: Append actual instruction
                            match lir_dst_quotient_reg.size() {
                                2 => asm_basic_block
                                    .append_instruction(AsmInstruction::CWD(AsmCWD::new())),
                                4 => asm_basic_block
                                    .append_instruction(AsmInstruction::CDQ(AsmCDQ::new())),
                                8 => asm_basic_block
                                    .append_instruction(AsmInstruction::CQO(AsmCQO::new())),
                                size => panic!("Unexpected quotient size: {size:#x}"),
                            };
                            let mut asm_div =
                                AsmInstruction::IDiv(AsmIDiv::new(asm_tmp_divisor_operand));
                            asm_div.set_debug_loc(lir_sdiv.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_div);

                            // Step 4: Move tmp dst to dst
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    jit,
                                    &lir_tmp_upper_dividend_remainder_operand,
                                    &lir_dst_remainder_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(jit, &lir_dst_remainder_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    jit,
                                    &lir_tmp_lower_dividend_quotient_operand,
                                    &lir_dst_quotient_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(jit, &lir_dst_quotient_reg),
                            );

                            // Step 5: Restore all input registers
                            if let LirOperand::PhysicalRegister(lir_src_dividend_reg) =
                                lir_src_dividend_operand
                            {
                                if !LirPhysRegister::in_group(
                                    *lir_src_dividend_reg,
                                    lir_dst_quotient_reg,
                                ) && !LirPhysRegister::in_group(
                                    *lir_src_dividend_reg,
                                    lir_dst_remainder_reg,
                                ) {
                                    if let Some(asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(
                                            jit,
                                            &lir_src_dividend_operand,
                                        )
                                    {
                                        asm_basic_block.append_instruction(asm_instruction);
                                    }
                                }
                            }
                            if let LirOperand::PhysicalRegister(lir_src_divisor_reg) =
                                lir_src_divisor_operand
                            {
                                if !LirPhysRegister::in_group(
                                    *lir_src_divisor_reg,
                                    lir_dst_quotient_reg,
                                ) && !LirPhysRegister::in_group(
                                    *lir_src_divisor_reg,
                                    lir_tmp_upper_dividend_remainder_reg,
                                ) {
                                    if let Some(asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(
                                            jit,
                                            lir_src_divisor_operand,
                                        )
                                    {
                                        asm_basic_block.append_instruction(asm_instruction);
                                    }
                                }
                            }
                            if !LirPhysRegister::in_group(
                                lir_tmp_upper_dividend_remainder_reg,
                                lir_dst_quotient_reg,
                            ) && !LirPhysRegister::in_group(
                                lir_tmp_upper_dividend_remainder_reg,
                                lir_dst_remainder_reg,
                            ) && lifetimes
                                .is_alive(&lir_tmp_upper_dividend_remainder_operand, &lir_position)
                            {
                                asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                    jit,
                                    &lir_tmp_upper_dividend_remainder_reg,
                                ));
                            }
                            if !LirPhysRegister::in_group(
                                lir_tmp_lower_dividend_quotient_reg,
                                lir_dst_quotient_reg,
                            ) && !LirPhysRegister::in_group(
                                lir_tmp_lower_dividend_quotient_reg,
                                lir_dst_remainder_reg,
                            ) && lifetimes
                                .is_alive(&lir_tmp_lower_dividend_quotient_operand, &lir_position)
                            {
                                asm_basic_block.append_instruction(self.gen_lir_reg_to_spill_slot(
                                    jit,
                                    &lir_tmp_lower_dividend_quotient_reg,
                                ));
                            }
                            if !LirPhysRegister::in_group(lir_tmp_divisor_reg, lir_dst_quotient_reg)
                                && !LirPhysRegister::in_group(
                                    lir_tmp_divisor_reg,
                                    lir_dst_remainder_reg,
                                )
                                && lifetimes.is_alive(&lir_tmp_divisor_operand, &lir_position)
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_divisor_reg),
                                );
                            }
                        }
                        crate::lowered::instruction::Instruction::AtomicExchange(lir_exchange) => {
                            let src = self.assemble_lir_operand(jit, lir_exchange.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_exchange.get_dst());

                            let mut asm_xchg = AsmInstruction::XChg(AsmXChg::new(src, dst));
                            asm_xchg.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_xchg);
                        }
                        crate::lowered::instruction::Instruction::AtomicExchangeAdd(
                            lir_exchange,
                        ) => {
                            let src = self.assemble_lir_operand(jit, lir_exchange.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_exchange.get_dst());

                            let mut asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                                src,
                                dst,
                                AsmPrefix::Lock,
                            ));
                            asm_xadd.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_xadd);
                        }
                        crate::lowered::instruction::Instruction::AtomicExchangeSub(
                            lir_exchange,
                        ) => {
                            let src = self.assemble_lir_operand(jit, lir_exchange.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_exchange.get_dst());

                            let asm_neg = AsmInstruction::Neg(AsmNeg::new(dst.clone()));
                            asm_basic_block.append_instruction(asm_neg);

                            let mut asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                                src.clone(),
                                dst.clone(),
                                AsmPrefix::Lock,
                            ));
                            asm_xadd.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_xadd);
                        }
                        crate::lowered::instruction::Instruction::AtomicLoad(lir_load) => {
                            let src = self.assemble_lir_operand(jit, lir_load.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_load.get_dst());

                            let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);

                            // XXX: No fence instruction is required here! x86_64 only allows
                            // Store-Load reodering, which are already addressed by
                            // `store`/`mfence` combination.
                        }
                        crate::lowered::instruction::Instruction::AtomicStore(lir_store) => {
                            let src = self.assemble_lir_operand(jit, lir_store.get_src());
                            let dst = self.assemble_lir_operand(jit, lir_store.get_dst());

                            let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_mov.set_debug_loc(lir_store.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);

                            if *lir_store.get_ordering() == LirOrdering::SeqentialConsistency {
                                // XXX: For more details, see:
                                // https://makemeengr.com/why-does-a-stdatomic-store-with-sequential-consistency-use-xchg/
                                let asm_mfence = AsmInstruction::MFence(AsmMFence::new());
                                asm_basic_block.append_instruction(asm_mfence);
                            }
                        }
                        crate::lowered::instruction::Instruction::AtomicCompareExchange(
                            lir_cmpxchg,
                        ) => {
                            let operand_size = lir_cmpxchg.get_desired().try_size().unwrap();
                            let (lir_dst_old_reg, lir_dst_success_reg) = match lir_cmpxchg.get_dst()
                            {
                                LirOperand::PhysicalRegisterPair(
                                    lir_dst_old_reg,
                                    lir_dst_success_reg,
                                ) => (lir_dst_old_reg, lir_dst_success_reg),
                                _ => panic!(),
                            };

                            let lir_src_reg = match lir_cmpxchg.get_src() {
                                LirOperand::PhysicalRegisterIndirect(LirPhysRegisterIndirect {
                                    phys_reg: lir_src_reg,
                                    ..
                                }) => lir_src_reg,
                                _ => panic!(),
                            };

                            let lir_src_expected_operand = lir_cmpxchg.get_expected();
                            let lir_src_desired_operand = lir_cmpxchg.get_desired();
                            let lir_tmp_src_reg = LirPhysRegister::RCX;
                            let lir_tmp_dst_expected_reg =
                                LirPhysRegister::RAX.resize(operand_size);
                            let lir_tmp_desired_reg = LirPhysRegister::RDX.resize(operand_size);

                            // Step 1: Save all input registers
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, lir_src_reg),
                            );
                            if let Some(asm_instruction) = self
                                .try_gen_lir_operand_to_spill_slot(jit, lir_src_expected_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(jit, lir_src_desired_operand)
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_src_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_dst_expected_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(jit, &lir_tmp_desired_reg),
                            );

                            // Step 2: Overwrite input registers
                            if let Some(asm_instruction) = self
                                .try_gen_lir_spill_slot_to_other_operand(
                                    jit,
                                    &LirOperand::PhysicalRegister(*lir_src_reg),
                                    &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                                )
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(asm_instruction) = self
                                .try_gen_lir_spill_slot_to_other_operand(
                                    jit,
                                    lir_src_expected_operand,
                                    &LirOperand::PhysicalRegister(lir_tmp_dst_expected_reg),
                                )
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            } else {
                                let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    self.assemble_lir_operand(jit, lir_src_expected_operand),
                                    AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                                        &lir_tmp_dst_expected_reg,
                                    )),
                                ));
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            if let Some(asm_instruction) = self
                                .try_gen_lir_spill_slot_to_other_operand(
                                    jit,
                                    lir_src_desired_operand,
                                    &LirOperand::PhysicalRegister(lir_tmp_desired_reg),
                                )
                            {
                                asm_basic_block.append_instruction(asm_instruction);
                            } else {
                                let asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    self.assemble_lir_operand(jit, lir_src_desired_operand),
                                    AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                                        &lir_tmp_desired_reg,
                                    )),
                                ));
                                asm_basic_block.append_instruction(asm_mov);
                            }

                            // Step 3: Execute actual instruction
                            let asm_tmp_src_operand = AsmOperand::Memory(AsmMemory::base(
                                operand_size,
                                Self::assemble_static_lir_phys_reg(&lir_tmp_src_reg),
                            ));
                            let asm_tmp_desired_operand = AsmOperand::Register(
                                Self::assemble_static_lir_phys_reg(&lir_tmp_desired_reg),
                            );
                            let mut asm_instruction =
                                AsmInstruction::CmpXChg(AsmCmpXChg::new_with_prefix(
                                    asm_tmp_src_operand,
                                    asm_tmp_desired_operand,
                                    AsmPrefix::Lock,
                                ));
                            asm_instruction.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_instruction);

                            // Step 4: Move tmp dst to dst
                            asm_basic_block.append_instruction(self.gen_move_lir_reg(
                                jit,
                                &lir_tmp_dst_expected_reg,
                                &lir_dst_old_reg,
                            ));
                            let asm_setcc = AsmInstruction::SetCC(AsmSetCC::new(
                                AsmCondition::E,
                                AsmOperand::Register(Self::assemble_static_lir_phys_reg(
                                    lir_dst_success_reg,
                                )),
                            ));
                            asm_basic_block.append_instruction(asm_setcc);

                            // Step 5:  Restore all input registers
                            if !LirPhysRegister::in_group(*lir_src_reg, *lir_dst_success_reg)
                                && !LirPhysRegister::in_group(*lir_src_reg, *lir_dst_old_reg)
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(jit, lir_src_reg),
                                );
                            }

                            if let LirOperand::PhysicalRegister(lir_src_desired_reg) =
                                lir_src_desired_operand
                            {
                                if !LirPhysRegister::in_group(
                                    *lir_src_desired_reg,
                                    *lir_dst_success_reg,
                                ) && !LirPhysRegister::in_group(
                                    *lir_src_desired_reg,
                                    *lir_dst_old_reg,
                                ) {
                                    asm_basic_block.append_instruction(
                                        self.gen_lir_spill_slot_to_reg(jit, lir_src_desired_reg),
                                    );
                                }
                            }

                            if !LirPhysRegister::in_group(lir_tmp_src_reg, *lir_dst_success_reg)
                                && !LirPhysRegister::in_group(lir_tmp_src_reg, *lir_dst_old_reg)
                                && lifetimes.is_alive(
                                    &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                                    &lir_position,
                                )
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(jit, &lir_tmp_src_reg),
                                );
                            }

                            if !LirPhysRegister::in_group(
                                lir_tmp_dst_expected_reg,
                                *lir_dst_success_reg,
                            ) && !LirPhysRegister::in_group(
                                lir_tmp_dst_expected_reg,
                                *lir_dst_old_reg,
                            ) && lifetimes.is_alive(
                                &LirOperand::PhysicalRegister(lir_tmp_dst_expected_reg),
                                &lir_position,
                            ) {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(jit, &lir_tmp_dst_expected_reg),
                                );
                            }

                            if !LirPhysRegister::in_group(lir_tmp_desired_reg, *lir_dst_success_reg)
                                && !LirPhysRegister::in_group(lir_tmp_desired_reg, *lir_dst_old_reg)
                                && lifetimes.is_alive(
                                    &LirOperand::PhysicalRegister(lir_tmp_desired_reg),
                                    &lir_position,
                                )
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(jit, &lir_tmp_desired_reg),
                                );
                            }
                        }
                    }
                }

                asm_function.append_basic_block(asm_basic_block);
            }

            // Re-add lowered function
            let unique = updated_lir_functions.insert(lir_function);
            assert!(unique);

            // Add new assembly function
            let unique = self.functions.insert(asm_function);
            assert!(unique);
        }
        jit.lowered_functions = updated_lir_functions;
    }

    fn finialize(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        for lir_global_symbol in jit.lowered_global_variables.iter() {
            let identifier = lir_global_symbol.identifier();
            log::debug!("Generate assembly for global symbol \"{}\"", identifier);

            let lir_id = lir_global_symbol.id();
            if let Some(asm_id) = self.lir_global_var_id_to_asm_id.get(&lir_id) {
                let mut symbol = self.global_vars.take(asm_id).unwrap();
                *symbol.initializer_mut() =
                    self.assemble_lir_operand(jit, lir_global_symbol.initializer());

                let unique = self.global_vars.insert(symbol);
                assert!(unique);
            }
        }

        while let Some(asm_global_var_symbols) = self.global_var_symbols.pop_first() {
            let unique = jit.assembly_symbols.insert(asm_global_var_symbols);
            assert!(unique);
        }

        while let Some(asm_function_symbol) = self.function_symbols.pop_first() {
            let unique = jit.assembly_symbols.insert(asm_function_symbol);
            assert!(unique);
        }

        while let Some(asm_global_var) = self.global_vars.pop_first() {
            let unique = jit.assembly_gloabl_variables.insert(asm_global_var);
            assert!(unique);
        }

        while let Some(asm_function) = self.functions.pop_first() {
            let unique = jit.assembly_functions.insert(asm_function);
            assert!(unique);
        }
    }

    fn assemble_intrinsic_returnaddress(&mut self, lir_function_idx: LirFunctionIndex) {
        // Create returnaddress function
        //
        // returnaddress:
        //  push %rbp
        //  mov %rsp, %rbp
        //
        //  xor %rax, %rax
        //  cmp $0, %rdi
        //  cmove 8(%rbp), %rax
        //
        //  mov %rbp, %rsp
        //  pop %rbp
        //  ret

        let identifier = "llvm.returnaddress".to_string();
        log::debug!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let asm_symbol_id = *self
            .lir_function_index_to_asm_id
            .get(&lir_function_idx)
            .unwrap();
        let mut asm_function = AsmFunction::new(asm_symbol_id, identifier, true, false);

        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let imm_0 = AsmOperand::Immediate(AsmImmediate::Immediate64(0));
        let ret = AsmOperand::Memory(AsmMemory::base_displacement(
            8,
            AsmRegister::RBP,
            AsmImmediate::Immediate8(8),
        ));

        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Xor(AsmXor::new(rax.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Cmp(AsmCmp::new(rdi.clone(), imm_0.clone())));
        asm_basic_block.append_instruction(AsmInstruction::CMov(AsmCMov::new(
            ret.clone(),
            rax.clone(),
            AsmCondition::E,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        // Add new assembly function
        let unique = self.functions.insert(asm_function);
        assert!(unique);
    }

    fn assemble_intrinsic_memcpy(&mut self, lir_function_idx: LirFunctionIndex) {
        // Create memcpy function
        //
        // memcpy:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  movq %rdi, %rax
        //
        //  movq %rdx, %rcx
        //  shr %rcx, $3
        //  rep movsq
        //
        //  movq %rdx, %rcx
        //  and %rcx, $7
        //  rep movsb
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = "llvm.memcpy.p0.p0.i64".to_string();
        log::debug!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let asm_symbol_id = *self
            .lir_function_index_to_asm_id
            .get(&lir_function_idx)
            .unwrap();
        let mut asm_function = AsmFunction::new(asm_symbol_id, identifier, true, false);

        let imm_3 = AsmOperand::Immediate(AsmImmediate::Immediate8(3));
        let imm_7 = AsmOperand::Immediate(AsmImmediate::Immediate64(7));
        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rcx = AsmOperand::Register(AsmRegister::RCX);
        let rdx = AsmOperand::Register(AsmRegister::RDX);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdi.clone(), rax.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHR(AsmSHR::new(imm_3, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::MovSQ(AsmMovSQ::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::And(AsmAnd::new(imm_7, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::MovSB(AsmMovSB::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        // Add new assembly function
        let unique = self.functions.insert(asm_function);
        assert!(unique);
    }

    fn assemble_intrinsic_memset(&mut self, lir_function_idx: LirFunctionIndex) {
        // Create memset function
        //
        // memset:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  andq %rsi, $7
        //  movq %rdi, %r8
        //
        //  movq %rsi, %rax
        //  shlq %rax, $8
        //  orq %rsi, %rax
        //  movq %rax, %rsi
        //  shlq %rax, $16
        //  orq %rsi, %rax
        //  movq %rax, %rsi
        //  shlq %rax, $32
        //  orq %rsi, %rax
        //  movq %rdx, %rcx
        //  shr %rcx, $3
        //  rep stosq
        //
        //  movq %rdx, %rcx
        //  andq %rcx, $7
        //  rep stosb
        //
        //  movq %r8, %rax
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret

        let identifier = "llvm.memset.p0.i64".to_string();
        log::debug!("Generate assembly for function \"{}\"", identifier);

        // Create function
        let asm_symbol_id = *self
            .lir_function_index_to_asm_id
            .get(&lir_function_idx)
            .unwrap();
        let mut asm_function = AsmFunction::new(asm_symbol_id, identifier, true, false);

        let imm_3 = AsmOperand::Immediate(AsmImmediate::Immediate8(3));
        let imm_7 = AsmOperand::Immediate(AsmImmediate::Immediate64(7));
        let imm_8 = AsmOperand::Immediate(AsmImmediate::Immediate64(8));
        let imm_16 = AsmOperand::Immediate(AsmImmediate::Immediate64(16));
        let imm_32 = AsmOperand::Immediate(AsmImmediate::Immediate64(32));
        let rbp = AsmOperand::Register(AsmRegister::RBP);
        let rsp = AsmOperand::Register(AsmRegister::RSP);
        let rdi = AsmOperand::Register(AsmRegister::RDI);
        let rsi = AsmOperand::Register(AsmRegister::RSI);
        let rcx = AsmOperand::Register(AsmRegister::RCX);
        let rdx = AsmOperand::Register(AsmRegister::RDX);
        let rax = AsmOperand::Register(AsmRegister::RAX);
        let r8 = AsmOperand::Register(AsmRegister::R8);
        let mut asm_basic_block = AsmBasicBlock::new();
        asm_basic_block.append_instruction(AsmInstruction::Push(AsmPush::new(rbp.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsp.clone(), rbp.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::And(AsmAnd::new(imm_7.clone(), rsi.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdi.clone(), r8.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rsi.clone(), rax.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHL(AsmSHL::new(imm_8, rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Or(AsmOr::new(rsi.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rax.clone(), rsi.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHL(AsmSHL::new(imm_16, rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Or(AsmOr::new(rsi.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rax.clone(), rsi.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHL(AsmSHL::new(imm_32, rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Or(AsmOr::new(rsi.clone(), rax.clone())));
        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::SHR(AsmSHR::new(imm_3, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::StoSQ(AsmStoSQ::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rdx.clone(), rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::And(AsmAnd::new(imm_7, rcx.clone())));
        asm_basic_block.append_instruction(AsmInstruction::StoSB(AsmStoSB::new_with_prefix(
            AsmPrefix::Rep,
        )));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(r8.clone(), rax.clone())));

        asm_basic_block
            .append_instruction(AsmInstruction::Mov(AsmMov::new(rbp.clone(), rsp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(rbp.clone())));
        asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
        asm_function.append_basic_block(asm_basic_block);

        // Add new assembly function
        let unique = self.functions.insert(asm_function);
        assert!(unique);
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for CodeGenerationPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::CodeGeneration]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::PreSimplification,
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
            PassIdentifier::CallingConvention,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        let _ = target;

        // Step 0: Generate required symbols
        log::info!("Generate required assembly symbols");
        self.generate_symbols(jit);

        // Step 1: Generate assembly for functions
        log::info!("Generate assembly for global functions");
        self.assemble_functions(jit);

        // Step 2: Finalize assembly generation
        log::info!("Finialize assembly generation");
        self.finialize(jit);

        Ok(target)
    }
}
