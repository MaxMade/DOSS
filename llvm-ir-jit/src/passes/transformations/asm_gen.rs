//! Transformations of (lowered) intermediate representation to individual assembly instructions.

use core::marker::PhantomData;

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operand as _;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::position::Position;
use crate::instructions::shift::Direction as LirShiftDirection;
use crate::instructions::shift::Mode as LirShiftMode;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use crate::instructions::atomics::Ordering as LirOrdering;
use crate::instructions::label::Label as LirLabel;
use crate::instructions::operand::FunctionSymbol as LirFunctionSymbol;
use crate::instructions::operand::Immediate as LirImmediate;
use crate::instructions::operand::LocalSymbol as LirLocalSymbol;
use crate::instructions::operand::Operand as LirOperand;
use crate::instructions::operand::PhysicalRegister as LirPhysRegister;
use crate::instructions::operand::PhysicalRegisterIndirect as LirPhysRegisterIndirect;
use crate::instructions::predicate::Predicate as LirPredicate;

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
use crate::assembly::imul::IMul as AsmIMul;
use crate::assembly::instruction::Instruction as AsmInstruction;
use crate::assembly::instruction::Prefix as AsmPrefix;
use crate::assembly::int::Int3 as AsmInt3;
use crate::assembly::jmp::Jmp as AsmJmp;
use crate::assembly::lea::Lea as AsmLea;
use crate::assembly::mfence::MFence as AsmMFence;
use crate::assembly::mov::Mov as AsmMov;
use crate::assembly::mov::MovSX as AsmMovSX;
use crate::assembly::mov::MovZX as AsmMovZX;
use crate::assembly::neg::Neg as AsmNeg;
use crate::assembly::operand::Immediate as AsmImmediate;
use crate::assembly::operand::Label as AsmLabel;
use crate::assembly::operand::Memory as AsmMemory;
use crate::assembly::operand::Operands as AsmOperand;
use crate::assembly::operand::Register as AsmRegister;
use crate::assembly::operand::Scale as AsmScale;
use crate::assembly::operand::Symbol as AsmSymbol;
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

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct AsmGenPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    stack_frame: BTreeMap<LirLocalSymbol, u32>,
    spill_slots: BTreeMap<LirPhysRegister, LirLocalSymbol>,
    labels: BTreeMap<LirLabel, AsmLabel>,
    global_symbols: BTreeSet<AsmSymbol>,
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> AsmGenPass<Alloc, Asm> {
    /// Create a new `AsmGenPass` pass.
    pub fn new() -> Self {
        Self {
            stack_frame: BTreeMap::new(),
            spill_slots: BTreeMap::new(),
            labels: BTreeMap::new(),
            global_symbols: BTreeSet::new(),
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn gen_lir_reg_to_spill_slot(&self, lir_reg: &LirPhysRegister) -> AsmInstruction {
        let lir_reg = lir_reg.resize(arch::WORD_SIZE);
        let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
        let asm_reg = AsmOperand::Register(Self::resolve_static_lir_phys_reg(&lir_reg));
        let asm_spill_slot = AsmOperand::Memory(self.resolve_lir_local_symbol(&lir_spill_slot));

        AsmInstruction::Mov(AsmMov::new(asm_reg, asm_spill_slot))
    }

    fn gen_lir_spill_slot_to_reg(&self, lir_reg: &LirPhysRegister) -> AsmInstruction {
        let lir_reg = lir_reg.resize(arch::WORD_SIZE);
        let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
        let asm_reg = AsmOperand::Register(Self::resolve_static_lir_phys_reg(&lir_reg));
        let asm_spill_slot = AsmOperand::Memory(self.resolve_lir_local_symbol(&lir_spill_slot));

        AsmInstruction::Mov(AsmMov::new(asm_spill_slot, asm_reg))
    }

    fn try_gen_lir_operand_to_spill_slot(
        &self,
        lir_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        match lir_operand {
            LirOperand::PhysicalRegister(lir_reg) => {
                let lir_reg = lir_reg.resize(arch::WORD_SIZE);
                let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
                let asm_reg = AsmOperand::Register(Self::resolve_static_lir_phys_reg(&lir_reg));
                let asm_spill_slot =
                    AsmOperand::Memory(self.resolve_lir_local_symbol(&lir_spill_slot));

                return Some(AsmInstruction::Mov(AsmMov::new(asm_reg, asm_spill_slot)));
            }
            _ => return None,
        }
    }

    fn try_gen_lir_spill_slot_to_operand(
        &self,
        lir_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        if let LirOperand::PhysicalRegister(lir_reg) = lir_operand {
            let lir_reg = lir_reg.resize(arch::WORD_SIZE);
            let lir_spill_slot = self.spill_slots.get(&lir_reg).unwrap();
            let asm_reg = AsmOperand::Register(Self::resolve_static_lir_phys_reg(&lir_reg));
            let asm_spill_slot = AsmOperand::Memory(self.resolve_lir_local_symbol(&lir_spill_slot));

            return Some(AsmInstruction::Mov(AsmMov::new(asm_spill_slot, asm_reg)));
        }
        None
    }

    fn try_gen_lir_spill_slot_to_other_operand(
        &self,
        lir_spilled_operand: &LirOperand,
        lir_dst_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        if let LirOperand::PhysicalRegister(lir_spilled_reg) = lir_spilled_operand {
            if let LirOperand::PhysicalRegister(lir_target_operand) = lir_dst_operand {
                let lir_spilled_reg = lir_spilled_reg.resize(arch::WORD_SIZE);
                let lir_spill_slot = self.spill_slots.get(&lir_spilled_reg).unwrap();
                let asm_dst_operand = AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                    &lir_target_operand.resize(arch::WORD_SIZE),
                ));
                let asm_spill_slot =
                    AsmOperand::Memory(self.resolve_lir_local_symbol(&lir_spill_slot));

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
        lir_src_operand: &LirOperand,
        lir_spilled_operand: &LirOperand,
    ) -> Option<AsmInstruction> {
        if let LirOperand::PhysicalRegister(lir_spilled_reg) = lir_spilled_operand {
            if let LirOperand::PhysicalRegister(lir_src_reg) = lir_src_operand {
                let lir_spilled_reg = lir_spilled_reg.resize(arch::WORD_SIZE);
                let lir_spill_slot = self.spill_slots.get(&lir_spilled_reg).unwrap();
                let asm_src_operand = AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                    &lir_src_reg.resize(arch::WORD_SIZE),
                ));
                let asm_spill_slot =
                    AsmOperand::Memory(self.resolve_lir_local_symbol(lir_spill_slot));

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
        lir_src_reg: &LirPhysRegister,
        lir_dst_reg: &LirPhysRegister,
    ) -> AsmInstruction {
        AsmInstruction::Mov(AsmMov::new(
            AsmOperand::Register(Self::resolve_static_lir_phys_reg(&lir_src_reg)),
            AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                &lir_dst_reg.resize(lir_src_reg.size()),
            )),
        ))
    }

    fn resolve_lir_operand(&mut self, operand: &LirOperand) -> AsmOperand {
        match operand {
            LirOperand::GlobalSymbol(lir_global_symbol) => {
                let identifier = lir_global_symbol.identifier();
                let asm_symbol = match self.global_symbols.get(identifier) {
                    Some(asm_global_symbol) => asm_global_symbol.clone(),
                    None => {
                        let size = lir_global_symbol.size();
                        let alignment = lir_global_symbol.alignment();
                        let initializer = AsmOperand::Null(0); // XXX: Resolve initializer later on ;-)
                        let global_symbol = AsmSymbol::new_global_var(
                            identifier.to_string(),
                            size,
                            alignment,
                            initializer,
                            lir_global_symbol.global(),
                            lir_global_symbol.external(),
                        );

                        self.global_symbols.insert(global_symbol);
                        self.global_symbols.get(identifier).unwrap().clone()
                    }
                };
                AsmOperand::Symbol(asm_symbol)
            }
            LirOperand::FunctionSymbol(lir_function_symbol) => {
                let identifier = lir_function_symbol.identifier.as_str();
                let asm_symbol = match self.global_symbols.get(identifier) {
                    Some(asm_global_symbol) => asm_global_symbol.clone(),
                    None => {
                        let global_symbol =
                            AsmSymbol::new_function(identifier.to_string(), 16, false, true);

                        self.global_symbols.insert(global_symbol);
                        self.global_symbols.get(identifier).unwrap().clone()
                    }
                };
                AsmOperand::Symbol(asm_symbol)
            }
            LirOperand::LocalSymbol(lir_local_symbol) => {
                AsmOperand::Memory(self.resolve_lir_local_symbol(&lir_local_symbol))
            }
            LirOperand::Label(lir_label) => AsmOperand::Label(self.resolve_lir_label(lir_label)),
            LirOperand::Immediate(lir_immediate) => {
                AsmOperand::Immediate(Self::resolve_static_lir_immediate(lir_immediate))
            }
            LirOperand::Blob(lir_operands) => self.resolve_lir_blob(&lir_operands[..]),
            LirOperand::Null(size) => AsmOperand::Null(*size),
            LirOperand::String(string) => AsmOperand::String(string.clone()),
            LirOperand::PhysicalRegister(lir_phys_reg) => {
                AsmOperand::Register(Self::resolve_static_lir_phys_reg(lir_phys_reg))
            }
            LirOperand::PhysicalRegisterIndirect(lir_phys_reg_indirect) => AsmOperand::Memory(
                Self::resolve_static_lir_phys_reg_indirect(lir_phys_reg_indirect),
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

    fn resolve_lir_local_symbol(&self, lir_local_symbol: &LirLocalSymbol) -> AsmMemory {
        let offset = *self.stack_frame.get(&lir_local_symbol).unwrap();
        AsmMemory::base_displacement(
            lir_local_symbol.size as usize,
            AsmRegister::RBP,
            AsmImmediate::Immediate64(-i64::try_from(offset).unwrap()),
        )
    }

    fn resolve_lir_label(&self, lir_label: &LirLabel) -> AsmLabel {
        match self.labels.get(&lir_label) {
            Some(asm_label) => *asm_label,
            None => panic!("Unable to find associated label for \"{}\"", lir_label),
        }
    }

    fn resolve_static_lir_immediate(lir_immediate: &LirImmediate) -> AsmImmediate {
        match lir_immediate {
            crate::instructions::operand::Immediate::Imm8(value) => {
                AsmImmediate::Immediate8(*value as _)
            }
            crate::instructions::operand::Immediate::Imm16(value) => {
                AsmImmediate::Immediate16(*value as _)
            }
            crate::instructions::operand::Immediate::Imm32(value) => {
                AsmImmediate::Immediate32(*value as _)
            }
            crate::instructions::operand::Immediate::Imm64(value) => {
                AsmImmediate::Immediate64(*value as _)
            }
        }
    }

    fn resolve_static_lir_phys_reg(lir_phys_reg: &LirPhysRegister) -> AsmRegister {
        match lir_phys_reg {
            crate::instructions::operand::PhysicalRegister::RAX => AsmRegister::RAX,
            crate::instructions::operand::PhysicalRegister::RBX => AsmRegister::RBX,
            crate::instructions::operand::PhysicalRegister::RCX => AsmRegister::RCX,
            crate::instructions::operand::PhysicalRegister::RDX => AsmRegister::RDX,
            crate::instructions::operand::PhysicalRegister::RDI => AsmRegister::RDI,
            crate::instructions::operand::PhysicalRegister::RSI => AsmRegister::RSI,
            crate::instructions::operand::PhysicalRegister::RBP => AsmRegister::RBP,
            crate::instructions::operand::PhysicalRegister::RSP => AsmRegister::RSP,
            crate::instructions::operand::PhysicalRegister::R8 => AsmRegister::R8,
            crate::instructions::operand::PhysicalRegister::R9 => AsmRegister::R9,
            crate::instructions::operand::PhysicalRegister::R10 => AsmRegister::R10,
            crate::instructions::operand::PhysicalRegister::R11 => AsmRegister::R11,
            crate::instructions::operand::PhysicalRegister::R12 => AsmRegister::R12,
            crate::instructions::operand::PhysicalRegister::R13 => AsmRegister::R13,
            crate::instructions::operand::PhysicalRegister::R14 => AsmRegister::R14,
            crate::instructions::operand::PhysicalRegister::R15 => AsmRegister::R15,
            crate::instructions::operand::PhysicalRegister::EAX => AsmRegister::EAX,
            crate::instructions::operand::PhysicalRegister::EBX => AsmRegister::EBX,
            crate::instructions::operand::PhysicalRegister::ECX => AsmRegister::ECX,
            crate::instructions::operand::PhysicalRegister::EDX => AsmRegister::EDX,
            crate::instructions::operand::PhysicalRegister::EDI => AsmRegister::EDI,
            crate::instructions::operand::PhysicalRegister::ESI => AsmRegister::ESI,
            crate::instructions::operand::PhysicalRegister::EBP => AsmRegister::EBP,
            crate::instructions::operand::PhysicalRegister::ESP => AsmRegister::ESP,
            crate::instructions::operand::PhysicalRegister::AX => AsmRegister::AX,
            crate::instructions::operand::PhysicalRegister::BX => AsmRegister::BX,
            crate::instructions::operand::PhysicalRegister::CX => AsmRegister::CX,
            crate::instructions::operand::PhysicalRegister::DX => AsmRegister::DX,
            crate::instructions::operand::PhysicalRegister::DI => AsmRegister::DI,
            crate::instructions::operand::PhysicalRegister::SI => AsmRegister::SI,
            crate::instructions::operand::PhysicalRegister::BP => AsmRegister::BP,
            crate::instructions::operand::PhysicalRegister::SP => AsmRegister::SP,
            crate::instructions::operand::PhysicalRegister::AL => AsmRegister::AL,
            crate::instructions::operand::PhysicalRegister::BL => AsmRegister::BL,
            crate::instructions::operand::PhysicalRegister::CL => AsmRegister::CL,
            crate::instructions::operand::PhysicalRegister::DL => AsmRegister::DL,
            crate::instructions::operand::PhysicalRegister::AH => AsmRegister::AH,
            crate::instructions::operand::PhysicalRegister::BH => AsmRegister::BH,
            crate::instructions::operand::PhysicalRegister::CH => AsmRegister::CH,
            crate::instructions::operand::PhysicalRegister::DH => AsmRegister::DH,
            crate::instructions::operand::PhysicalRegister::R8D => AsmRegister::R8D,
            crate::instructions::operand::PhysicalRegister::R9D => AsmRegister::R9D,
            crate::instructions::operand::PhysicalRegister::R10D => AsmRegister::R10D,
            crate::instructions::operand::PhysicalRegister::R11D => AsmRegister::R11D,
            crate::instructions::operand::PhysicalRegister::R12D => AsmRegister::R12D,
            crate::instructions::operand::PhysicalRegister::R13D => AsmRegister::R13D,
            crate::instructions::operand::PhysicalRegister::R14D => AsmRegister::R14D,
            crate::instructions::operand::PhysicalRegister::R15D => AsmRegister::R15D,
            crate::instructions::operand::PhysicalRegister::R8W => AsmRegister::R8W,
            crate::instructions::operand::PhysicalRegister::R9W => AsmRegister::R9W,
            crate::instructions::operand::PhysicalRegister::R10W => AsmRegister::R10W,
            crate::instructions::operand::PhysicalRegister::R11W => AsmRegister::R11W,
            crate::instructions::operand::PhysicalRegister::R12W => AsmRegister::R12W,
            crate::instructions::operand::PhysicalRegister::R13W => AsmRegister::R13W,
            crate::instructions::operand::PhysicalRegister::R14W => AsmRegister::R14W,
            crate::instructions::operand::PhysicalRegister::R15W => AsmRegister::R15W,
            crate::instructions::operand::PhysicalRegister::SIL => AsmRegister::SIL,
            crate::instructions::operand::PhysicalRegister::DIL => AsmRegister::DIL,
            crate::instructions::operand::PhysicalRegister::BPL => AsmRegister::BPL,
            crate::instructions::operand::PhysicalRegister::SPL => AsmRegister::SPL,
            crate::instructions::operand::PhysicalRegister::R8B => AsmRegister::R8B,
            crate::instructions::operand::PhysicalRegister::R9B => AsmRegister::R9B,
            crate::instructions::operand::PhysicalRegister::R10B => AsmRegister::R10B,
            crate::instructions::operand::PhysicalRegister::R11B => AsmRegister::R11B,
            crate::instructions::operand::PhysicalRegister::R12B => AsmRegister::R12B,
            crate::instructions::operand::PhysicalRegister::R13B => AsmRegister::R13B,
            crate::instructions::operand::PhysicalRegister::R14B => AsmRegister::R14B,
            crate::instructions::operand::PhysicalRegister::R15B => AsmRegister::R15B,
            _ => {
                panic!(
                    "Address the {} directly is currently not supported!",
                    lir_phys_reg
                );
            }
        }
    }

    fn resolve_static_lir_phys_reg_indirect(
        lir_phys_reg_indirect: &LirPhysRegisterIndirect,
    ) -> AsmMemory {
        let asm_phys_reg = Self::resolve_static_lir_phys_reg(&lir_phys_reg_indirect.phys_reg);
        let asm_memory = AsmMemory::base(lir_phys_reg_indirect.size as usize, asm_phys_reg);
        asm_memory
    }

    fn resolve_static_lir_predicate(lir_predicate: LirPredicate) -> AsmCondition {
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

    fn resolve_lir_blob(&mut self, lir_blob: &[LirOperand]) -> AsmOperand {
        AsmOperand::Blob(
            lir_blob
                .iter()
                .map(|lir_operand| self.resolve_lir_operand(lir_operand))
                .collect(),
        )
    }

    fn generate_asm_global_symbols(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        for lir_global_symbol in jit.lowered_global_symbols.iter() {
            let identifier = lir_global_symbol.identifier();
            log::debug!("Generate assembly for global symbol \"{}\"", identifier);

            //
            // Try to find symbol associated with function (otherwise: create a new one)
            //
            let asm_global_symbol = match self.global_symbols.get(identifier) {
                Some(asm_global_symbol) => asm_global_symbol.clone(),
                None => {
                    let size = lir_global_symbol.size();
                    let alignment = lir_global_symbol.alignment();
                    let initializer = AsmOperand::Null(0); // XXX: Resolve initializer later on ;-)
                    let global_symbol = AsmSymbol::new_global_var(
                        identifier.to_string(),
                        size,
                        alignment,
                        initializer,
                        lir_global_symbol.global(),
                        lir_global_symbol.external(),
                    );

                    self.global_symbols.insert(global_symbol);
                    self.global_symbols.get(identifier).unwrap().clone()
                }
            };
            jit.assembly_global_symbols.insert(asm_global_symbol);
        }
    }

    fn generate_asm_global_functions(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        let mut assembly = BTreeSet::new();
        let mut label_count = 0;
        for lir_function in jit.lowered_functions.iter_mut() {
            log::debug!(
                "Generate assembly symbol for function \"{}\"",
                lir_function.identifier()
            );

            //
            // Try to find symbol associated with function (otherwise: create a new one)
            //
            match self.global_symbols.get(lir_function.identifier()) {
                Some(_) => { /* Nothing to do here! */ }
                None => {
                    let global_symbol = AsmSymbol::new_function(
                        lir_function.identifier().to_string(),
                        16,
                        lir_function.is_global(),
                        lir_function.is_external(),
                    );

                    self.global_symbols.insert(global_symbol);
                }
            };
        }

        for lir_function in jit.lowered_functions.iter_mut() {
            log::debug!(
                "Generate assembly for function \"{}\"",
                lir_function.identifier()
            );

            //
            // Create empty function
            //
            let lir_function_idx = lir_function.get_idx();
            let lifetimes = jit.lifetimes.get(lir_function.identifier()).unwrap();
            let symbol = self.global_symbols.get(lir_function.identifier()).unwrap();
            let mut asm_function = AsmFunction::new(
                symbol.id(),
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
                let asm_label = AsmLabel::new(label_count);
                label_count += 1;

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
                        crate::instructions::instruction::Instruction::UDiv(lir_div) => {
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
                        crate::instructions::instruction::Instruction::SDiv(lir_div) => {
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
                        crate::instructions::instruction::Instruction::Shift(lir_shift) => {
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
                        crate::instructions::instruction::Instruction::AtomicCompareExchange(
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
                let asm_reg_save = self.resolve_lir_local_symbol(&lir_va_reg_save_area);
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
                    let asm_dst =
                        self.resolve_lir_operand(&LirOperand::PhysicalRegister(*lir_phys_reg));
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
                        crate::instructions::instruction::Instruction::Add(lir_add) => {
                            let src = self.resolve_lir_operand(lir_add.get_src());
                            let dst = self.resolve_lir_operand(lir_add.get_dst());
                            let mut asm_add = AsmInstruction::Add(AsmAdd::new(src, dst));
                            asm_add.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_add);
                        }
                        crate::instructions::instruction::Instruction::And(lir_and) => {
                            let src = self.resolve_lir_operand(lir_and.get_src());
                            let dst = self.resolve_lir_operand(lir_and.get_dst());
                            let mut asm_and = AsmInstruction::And(AsmAnd::new(src, dst));
                            asm_and.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_and);
                        }
                        crate::instructions::instruction::Instruction::Call(lir_call) => {
                            if matches!(lir_call.get_target(), LirOperand::FunctionSymbol(LirFunctionSymbol { identifier, .. }) if identifier == "llvm.va_start" )
                            {
                                let lir_va_reg_save_area = lir_va_reg_save_area.as_ref().unwrap();

                                // XXX: Inline second part of llvm.va_start
                                let (
                                    asm_dst_gp_offset,
                                    asm_dst_fp_offset,
                                    asm_dst_overflow_arg_area,
                                    asm_dst_reg_save_area,
                                ) = match lir_call.get_parameters().next().unwrap() {
                                    LirOperand::PhysicalRegister(lir_base) => {
                                        let asm_base = Self::resolve_static_lir_phys_reg(lir_base);
                                        let asm_dst_gp_offset =
                                            AsmOperand::Memory(AsmMemory::base_displacement(
                                                4,
                                                asm_base,
                                                AsmImmediate::Immediate8(0),
                                            ));
                                        let asm_dst_fp_offset =
                                            AsmOperand::Memory(AsmMemory::base_displacement(
                                                4,
                                                asm_base,
                                                AsmImmediate::Immediate8(4),
                                            ));
                                        let asm_dst_overflow_arg_area =
                                            AsmOperand::Memory(AsmMemory::base_displacement(
                                                8,
                                                asm_base,
                                                AsmImmediate::Immediate8(8),
                                            ));
                                        let asm_dst_reg_save_area =
                                            AsmOperand::Memory(AsmMemory::base_displacement(
                                                8,
                                                asm_base,
                                                AsmImmediate::Immediate8(16),
                                            ));
                                        (
                                            asm_dst_gp_offset,
                                            asm_dst_fp_offset,
                                            asm_dst_overflow_arg_area,
                                            asm_dst_reg_save_area,
                                        )
                                    }
                                    _ => panic!(),
                                };

                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Immediate(AsmImmediate::Immediate32(8)),
                                    asm_dst_gp_offset,
                                ));
                                asm_mov.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);

                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Immediate(AsmImmediate::Immediate32(0)),
                                    asm_dst_fp_offset,
                                ));
                                asm_mov.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);

                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Register(AsmRegister::RBP),
                                    asm_dst_overflow_arg_area.clone(),
                                ));
                                asm_mov.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);

                                let mut asm_sub = AsmInstruction::Add(AsmAdd::new(
                                    AsmOperand::Immediate(AsmImmediate::Immediate32(16)),
                                    asm_dst_overflow_arg_area,
                                ));
                                asm_sub.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_sub);

                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    AsmOperand::Register(AsmRegister::RBP),
                                    asm_dst_reg_save_area.clone(),
                                ));
                                asm_mov.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);

                                let mut asm_sub = AsmInstruction::Sub(AsmSub::new(
                                    AsmOperand::Immediate(AsmImmediate::Immediate32(
                                        *self.stack_frame.get(&lir_va_reg_save_area).unwrap()
                                            as i32,
                                    )),
                                    asm_dst_reg_save_area,
                                ));
                                asm_sub.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_sub);

                                continue;
                            } else if matches!(lir_call.get_target(), LirOperand::FunctionSymbol(LirFunctionSymbol { identifier, .. }) if identifier == "llvm.va_end" )
                            {
                                // Nothing to do here!
                            } else {
                                let target = self.resolve_lir_operand(&lir_call.get_target());
                                let mut asm_call = AsmInstruction::Call(AsmCall::new(target));
                                asm_call.set_debug_loc(lir_call.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_call);
                            }
                        }
                        crate::instructions::instruction::Instruction::Cmp(lir_cmp) => {
                            let (condition, left_src, right_src) =
                                if matches!(lir_cmp.get_left_src(), LirOperand::Immediate(_)) {
                                    let left_src = self.resolve_lir_operand(lir_cmp.get_left_src());
                                    let right_src =
                                        self.resolve_lir_operand(lir_cmp.get_right_src());
                                    let condition = match Self::resolve_static_lir_predicate(
                                        *lir_cmp.get_predicate(),
                                    ) {
                                        AsmCondition::A => AsmCondition::B,
                                        AsmCondition::AE => AsmCondition::BE,
                                        AsmCondition::B => AsmCondition::A,
                                        AsmCondition::BE => AsmCondition::AE,
                                        AsmCondition::E => AsmCondition::E,
                                        AsmCondition::NE => AsmCondition::NE,
                                        AsmCondition::G => AsmCondition::L,
                                        AsmCondition::GE => AsmCondition::LE,
                                        AsmCondition::L => AsmCondition::G,
                                        AsmCondition::LE => AsmCondition::GE,
                                        AsmCondition::NG => todo!(),
                                        AsmCondition::NGE => todo!(),
                                        AsmCondition::NL => todo!(),
                                        AsmCondition::NLE => todo!(),
                                        AsmCondition::C => todo!(),
                                        AsmCondition::NC => todo!(),
                                        AsmCondition::ECXZ => todo!(),
                                        AsmCondition::RCXZ => todo!(),
                                        AsmCondition::NO => todo!(),
                                        AsmCondition::NP => todo!(),
                                        AsmCondition::NS => todo!(),
                                        AsmCondition::NZ => todo!(),
                                        AsmCondition::O => todo!(),
                                        AsmCondition::PE => todo!(),
                                        AsmCondition::PO => todo!(),
                                        AsmCondition::S => todo!(),
                                        AsmCondition::Z => todo!(),
                                    };
                                    (condition, right_src, left_src)
                                } else {
                                    let left_src = self.resolve_lir_operand(lir_cmp.get_left_src());
                                    let right_src =
                                        self.resolve_lir_operand(lir_cmp.get_right_src());
                                    let condition = Self::resolve_static_lir_predicate(
                                        *lir_cmp.get_predicate(),
                                    );
                                    (condition, left_src, right_src)
                                };

                            let mut asm_cmp = AsmInstruction::Cmp(AsmCmp::new(left_src, right_src));
                            asm_cmp.set_debug_loc(lir_cmp.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_cmp);

                            let mut dst = self.resolve_lir_operand(lir_cmp.get_dst());
                            if let AsmOperand::Register(dst) = &mut dst {
                                *dst = dst.resize(1);
                            };
                            let mut asm_setcc =
                                AsmInstruction::SetCC(AsmSetCC::new(condition, dst));
                            asm_setcc.set_debug_loc(lir_cmp.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_setcc);
                        }
                        crate::instructions::instruction::Instruction::Jmp(lir_jmp) => {
                            let target = self.resolve_lir_operand(&lir_jmp.get_target());
                            match lir_jmp.get_predicate() {
                                Some(LirPredicate::True) => {
                                    let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                    let condition = self.resolve_lir_operand(
                                        lir_jmp.get_condition().as_ref().unwrap(),
                                    );
                                    let mut asm_cmp =
                                        AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                    asm_cmp.set_debug_loc(lir_jmp.get_debug_loc().cloned());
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
                                    let condition = self.resolve_lir_operand(
                                        lir_jmp.get_condition().as_ref().unwrap(),
                                    );
                                    let mut asm_cmp =
                                        AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                    asm_cmp.set_debug_loc(lir_instruction.get_debug_loc().cloned());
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
                                        Self::resolve_static_lir_predicate(*lir_predicate);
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
                        crate::instructions::instruction::Instruction::Lea(lir_lea) => {
                            let src = self.resolve_lir_operand(lir_lea.get_src());
                            let dst = self.resolve_lir_operand(lir_lea.get_dst());
                            let index = lir_lea
                                .get_index()
                                .map(|index| self.resolve_lir_operand(&index));
                            let scale = lir_lea
                                .get_scale()
                                .map(|scale| Self::resolve_static_lir_immediate(&scale));
                            let displacement = lir_lea.get_displacement().map(|displacement| {
                                Self::resolve_static_lir_immediate(&displacement)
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
                                            let mut asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(AsmOperand::Register(*lea_index), AsmOperand::Register(new_reg)));
                                            asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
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
                                (AsmOperand::Symbol(symbol) , None, None, None) => {
                                    let src = AsmOperand::Memory(AsmMemory::symbol(symbol.size(), symbol.clone()));
                                    AsmInstruction::Lea(AsmLea::new(src, dst.clone()))
                                }
                                _ => todo!("Did not expect following as valid combination for LEA instruction: src: {:?}, dst: {:?}, index: {:?}, scale: {:?}, displacement: {:?}", src, dst, index, scale, displacement),
                            };
                            asm_lea.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_lea);

                            if let Some(displacement) = overflow_displacement {
                                let mut asm_add = AsmInstruction::Add(AsmAdd::new(
                                    AsmOperand::Immediate(displacement),
                                    dst,
                                ));
                                asm_add.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_add);
                            }
                        }
                        crate::instructions::instruction::Instruction::Mov(lir_mov) => {
                            let src = self.resolve_lir_operand(lir_mov.get_src());
                            let dst = self.resolve_lir_operand(lir_mov.get_dst());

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

                                    let mut asm_add = AsmInstruction::Add(AsmAdd::new(
                                        AsmOperand::Immediate(displacement.resize(arch::WORD_SIZE)),
                                        AsmOperand::Memory(dst),
                                    ));
                                    asm_add.set_debug_loc(lir_instruction.get_debug_loc().cloned());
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
                        crate::instructions::instruction::Instruction::MovSx(lir_movsx) => {
                            let src = self.resolve_lir_operand(lir_movsx.get_src());
                            let dst = self.resolve_lir_operand(lir_movsx.get_dst());

                            let mut asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(src, dst));
                            asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_movsx);
                        }
                        crate::instructions::instruction::Instruction::MovZx(lir_movzx) => {
                            let src = self.resolve_lir_operand(lir_movzx.get_src());
                            let dst = self.resolve_lir_operand(lir_movzx.get_dst());

                            let mut asm_movsx = AsmInstruction::MovZX(AsmMovZX::new(src, dst));
                            asm_movsx.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_movsx);
                        }
                        crate::instructions::instruction::Instruction::Mul(lir_mul) => {
                            let src = self.resolve_lir_operand(lir_mul.get_src());
                            let dst = self.resolve_lir_operand(lir_mul.get_dst());

                            let mut asm_imul = AsmInstruction::IMul(AsmIMul::new(src, dst));
                            asm_imul.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_imul);
                        }
                        crate::instructions::instruction::Instruction::CMov(lir_cmov) => {
                            let src = match self.resolve_lir_operand(lir_cmov.get_src()) {
                                AsmOperand::Register(asm_reg) if asm_reg.size() == 1 => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                operand => operand,
                            };
                            let dst = match self.resolve_lir_operand(lir_cmov.get_dst()) {
                                AsmOperand::Register(asm_reg) if asm_reg.size() == 1 => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                operand => operand,
                            };

                            let condition = self.resolve_lir_operand(&lir_cmov.get_condition());
                            let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                            let mut asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                            asm_cmp.set_debug_loc(lir_cmov.get_debug_loc().cloned());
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
                        crate::instructions::instruction::Instruction::Push(lir_push) => {
                            let lir_src = lir_push.get_src();
                            let asm_src = match self.resolve_lir_operand(lir_src) {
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
                        crate::instructions::instruction::Instruction::Pop(lir_pop) => {
                            let lir_dst = lir_pop.get_dst();
                            let asm_dst = match self.resolve_lir_operand(lir_dst) {
                                AsmOperand::Register(asm_reg) => {
                                    AsmOperand::Register(asm_reg.resize(arch::WORD_SIZE))
                                }
                                _ => panic!(),
                            };
                            let mut asm_pop = AsmInstruction::Pop(AsmPop::new(asm_dst));
                            asm_pop.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_pop);
                        }
                        crate::instructions::instruction::Instruction::Unreachable(
                            lir_unreachable,
                        ) => {
                            // Generate trapping instruction
                            let mut asm_int3 = AsmInstruction::Int3(AsmInt3::new());
                            asm_int3.set_debug_loc(lir_unreachable.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_int3);
                        }
                        crate::instructions::instruction::Instruction::Ret(lir_ret) => {
                            // mov %rbp, %rsp
                            let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                AsmOperand::Register(AsmRegister::RBP),
                                AsmOperand::Register(AsmRegister::RSP),
                            ));
                            asm_mov.set_debug_loc(lir_ret.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);

                            // pop %rbp
                            let mut asm_pop = AsmInstruction::Pop(AsmPop::new(
                                AsmOperand::Register(AsmRegister::RBP),
                            ));
                            asm_pop.set_debug_loc(lir_ret.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_pop);

                            // ret
                            let mut asm_ret = AsmInstruction::Ret(AsmRet::new());
                            asm_ret.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_ret);
                        }
                        crate::instructions::instruction::Instruction::Sub(lir_sub) => {
                            let src = self.resolve_lir_operand(lir_sub.get_src());
                            let dst = self.resolve_lir_operand(lir_sub.get_dst());
                            let mut asm_sub = AsmInstruction::Sub(AsmSub::new(src, dst));
                            asm_sub.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_sub);
                        }
                        crate::instructions::instruction::Instruction::Shift(lir_shift) => {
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
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(lir_src_operand)
                            {
                                asm_instruction.set_debug_loc(lir_shift.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            match self.try_gen_lir_operand_to_spill_slot(lir_dst_operand) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => panic!(),
                            };
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_src_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_dst_reg),
                            );

                            // Step 2: Overwrite input registers
                            match self.try_gen_lir_spill_slot_to_other_operand(
                                lir_src_operand,
                                &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => {
                                    asm_basic_block.append_instruction(AsmInstruction::Mov(
                                        AsmMov::new(
                                            self.resolve_lir_operand(lir_src_operand),
                                            AsmOperand::Register(
                                                Self::resolve_static_lir_phys_reg(&lir_tmp_src_reg),
                                            ),
                                        ),
                                    ));
                                }
                            };
                            match self.try_gen_lir_spill_slot_to_other_operand(
                                lir_dst_operand,
                                &LirOperand::PhysicalRegister(lir_tmp_dst_reg),
                            ) {
                                Some(asm_instruction) => {
                                    asm_basic_block.append_instruction(asm_instruction)
                                }
                                None => panic!(),
                            };

                            // Step 3: Execute actual instruction
                            let asm_src = AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                                &lir_tmp_src_reg,
                            ));
                            let asm_dst = AsmOperand::Register(Self::resolve_static_lir_phys_reg(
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
                            asm_basic_block.append_instruction(
                                self.gen_move_lir_reg(&lir_tmp_dst_reg, &lir_dst_reg),
                            );

                            // Step 5: Restore all input registers
                            if let LirOperand::PhysicalRegister(lir_src_reg) = lir_src_operand {
                                if !LirPhysRegister::in_group(*lir_src_reg, *lir_dst_reg) {
                                    asm_basic_block.append_instruction(
                                        self.gen_lir_spill_slot_to_reg(&lir_src_reg),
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
                                    self.gen_lir_spill_slot_to_reg(&lir_tmp_dst_reg),
                                );
                            }
                            if !LirPhysRegister::in_group(lir_tmp_src_reg, *lir_dst_reg)
                                && lifetimes.is_alive(
                                    &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                                    &lir_position,
                                )
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(&lir_tmp_src_reg),
                                );
                            }
                        }
                        crate::instructions::instruction::Instruction::Or(lir_or) => {
                            let src = self.resolve_lir_operand(lir_or.get_src());
                            let dst = self.resolve_lir_operand(lir_or.get_dst());
                            let mut asm_or = AsmInstruction::Or(AsmOr::new(src, dst));
                            asm_or.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_or);
                        }
                        crate::instructions::instruction::Instruction::Xor(lir_xor) => {
                            let src = self.resolve_lir_operand(lir_xor.get_src());
                            let dst = self.resolve_lir_operand(lir_xor.get_dst());
                            let mut asm_and = AsmInstruction::Xor(AsmXor::new(src, dst));
                            asm_and.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_and);
                        }
                        crate::instructions::instruction::Instruction::UDiv(lir_udiv) => {
                            let lir_src_dividend_operand = lir_udiv.get_dividend();
                            let asm_src_dividend_operand =
                                self.resolve_lir_operand(lir_src_dividend_operand);

                            let lir_src_divisor_operand = lir_udiv.get_divisor();
                            let asm_src_divisor_operand =
                                self.resolve_lir_operand(lir_src_divisor_operand);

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
                                Self::resolve_static_lir_phys_reg(
                                    &lir_tmp_lower_dividend_quotient_reg,
                                );
                            let asm_tmp_lower_dividend_quotient_operand =
                                AsmOperand::Register(asm_tmp_lower_dividend_quotient_reg.clone());

                            let lir_tmp_divisor_reg = LirPhysRegister::RCX
                                .resize(lir_src_divisor_operand.try_size().unwrap());
                            let lir_tmp_divisor_operand =
                                LirOperand::PhysicalRegister(lir_tmp_divisor_reg);
                            let asm_tmp_divisor_reg =
                                Self::resolve_static_lir_phys_reg(&lir_tmp_divisor_reg);
                            let asm_tmp_divisor_operand = AsmOperand::Register(asm_tmp_divisor_reg);

                            // Step 1: Save all input registers
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(&lir_src_dividend_operand)
                            {
                                asm_instruction.set_debug_loc(lir_udiv.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(&lir_src_divisor_operand)
                            {
                                asm_instruction.set_debug_loc(lir_udiv.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(
                                    &lir_tmp_upper_dividend_remainder_reg,
                                ),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(
                                    &lir_tmp_lower_dividend_quotient_reg,
                                ),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_divisor_reg),
                            );

                            // Step 2: Overwrite input registers
                            match self.try_gen_lir_spill_slot_to_other_operand(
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
                                AsmInstruction::Div(AsmDiv::new(asm_tmp_divisor_operand));
                            asm_div.set_debug_loc(lir_udiv.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_div);

                            // Step 4: Move tmp dst to dst
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    &lir_tmp_upper_dividend_remainder_operand,
                                    lir_dst_remainder_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(&lir_dst_remainder_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    &lir_tmp_lower_dividend_quotient_operand,
                                    lir_dst_quotient_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(&lir_dst_quotient_reg),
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
                                    if let Some(mut asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(lir_src_dividend_operand)
                                    {
                                        asm_instruction
                                            .set_debug_loc(lir_udiv.get_debug_loc().cloned());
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
                                    if let Some(mut asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(lir_src_divisor_operand)
                                    {
                                        asm_instruction.set_debug_loc(
                                            lir_instruction.get_debug_loc().cloned(),
                                        );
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
                                    self.gen_lir_reg_to_spill_slot(&lir_tmp_divisor_reg),
                                );
                            }
                        }
                        crate::instructions::instruction::Instruction::SDiv(lir_sdiv) => {
                            let lir_src_dividend_operand = lir_sdiv.get_dividend();
                            let asm_src_dividend_operand =
                                self.resolve_lir_operand(lir_src_dividend_operand);

                            let lir_src_divisor_operand = lir_sdiv.get_divisor();
                            let asm_src_divisor_operand =
                                self.resolve_lir_operand(lir_src_divisor_operand);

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
                                Self::resolve_static_lir_phys_reg(
                                    &lir_tmp_lower_dividend_quotient_reg,
                                );
                            let asm_tmp_lower_dividend_quotient_operand =
                                AsmOperand::Register(asm_tmp_lower_dividend_quotient_reg.clone());

                            let lir_tmp_divisor_reg = LirPhysRegister::RCX
                                .resize(lir_src_divisor_operand.try_size().unwrap());
                            let lir_tmp_divisor_operand =
                                LirOperand::PhysicalRegister(lir_tmp_divisor_reg);
                            let asm_tmp_divisor_reg =
                                Self::resolve_static_lir_phys_reg(&lir_tmp_divisor_reg);
                            let asm_tmp_divisor_operand = AsmOperand::Register(asm_tmp_divisor_reg);

                            // Step 1: Save all input registers
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(lir_src_dividend_operand)
                            {
                                asm_instruction.set_debug_loc(lir_sdiv.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(lir_src_divisor_operand)
                            {
                                asm_instruction.set_debug_loc(lir_sdiv.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(
                                    &lir_tmp_upper_dividend_remainder_reg,
                                ),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(
                                    &lir_tmp_lower_dividend_quotient_reg,
                                ),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_divisor_reg),
                            );

                            // Step 2: Overwrite input registers
                            match self.try_gen_lir_spill_slot_to_other_operand(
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
                                    &lir_tmp_upper_dividend_remainder_operand,
                                    &lir_dst_remainder_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(&lir_dst_remainder_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.try_gen_lir_operand_to_other_spill_slot(
                                    &lir_tmp_lower_dividend_quotient_operand,
                                    &lir_dst_quotient_operand,
                                )
                                .unwrap(),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_spill_slot_to_reg(&lir_dst_quotient_reg),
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
                                    if let Some(mut asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(
                                            &lir_src_dividend_operand,
                                        )
                                    {
                                        asm_instruction
                                            .set_debug_loc(lir_sdiv.get_debug_loc().cloned());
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
                                    if let Some(mut asm_instruction) = self
                                        .try_gen_lir_spill_slot_to_operand(lir_src_divisor_operand)
                                    {
                                        asm_instruction.set_debug_loc(
                                            lir_instruction.get_debug_loc().cloned(),
                                        );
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
                                    self.gen_lir_reg_to_spill_slot(&lir_tmp_divisor_reg),
                                );
                            }
                        }
                        crate::instructions::instruction::Instruction::AtomicExchange(
                            lir_exchange,
                        ) => {
                            let src = self.resolve_lir_operand(lir_exchange.get_src());
                            let dst = self.resolve_lir_operand(lir_exchange.get_dst());

                            let mut asm_xchg = AsmInstruction::XChg(AsmXChg::new(src, dst));
                            asm_xchg.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_xchg);
                        }
                        crate::instructions::instruction::Instruction::AtomicExchangeAdd(
                            lir_exchange,
                        ) => {
                            let src = self.resolve_lir_operand(lir_exchange.get_src());
                            let dst = self.resolve_lir_operand(lir_exchange.get_dst());

                            let mut asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                                src,
                                dst,
                                AsmPrefix::Lock,
                            ));
                            asm_xadd.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_xadd);
                        }
                        crate::instructions::instruction::Instruction::AtomicExchangeSub(
                            lir_exchange,
                        ) => {
                            let src = self.resolve_lir_operand(lir_exchange.get_src());
                            let dst = self.resolve_lir_operand(lir_exchange.get_dst());

                            let mut asm_neg = AsmInstruction::Neg(AsmNeg::new(dst.clone()));
                            asm_neg.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_neg);

                            let mut asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                                src.clone(),
                                dst.clone(),
                                AsmPrefix::Lock,
                            ));
                            asm_xadd.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_xadd);
                        }
                        crate::instructions::instruction::Instruction::AtomicLoad(lir_load) => {
                            let src = self.resolve_lir_operand(lir_load.get_src());
                            let dst = self.resolve_lir_operand(lir_load.get_dst());

                            let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_mov.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);

                            // XXX: No fence instruction is required here! x86_64 only allows
                            // Store-Load reodering, which are already addressed by
                            // `store`/`mfence` combination.
                        }
                        crate::instructions::instruction::Instruction::AtomicStore(lir_store) => {
                            let src = self.resolve_lir_operand(lir_store.get_src());
                            let dst = self.resolve_lir_operand(lir_store.get_dst());

                            let mut asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_mov.set_debug_loc(lir_store.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_mov);

                            if *lir_store.get_ordering() == LirOrdering::SeqentialConsistency {
                                // XXX: For more details, see:
                                // https://makemeengr.com/why-does-a-stdatomic-store-with-sequential-consistency-use-xchg/
                                let mut asm_mfence = AsmInstruction::MFence(AsmMFence::new());
                                asm_mfence.set_debug_loc(lir_instruction.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mfence);
                            }
                        }
                        crate::instructions::instruction::Instruction::AtomicCompareExchange(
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
                            asm_basic_block
                                .append_instruction(self.gen_lir_reg_to_spill_slot(lir_src_reg));
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(lir_src_expected_operand)
                            {
                                asm_instruction.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(mut asm_instruction) =
                                self.try_gen_lir_operand_to_spill_slot(lir_src_desired_operand)
                            {
                                asm_instruction.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_src_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_dst_expected_reg),
                            );
                            asm_basic_block.append_instruction(
                                self.gen_lir_reg_to_spill_slot(&lir_tmp_desired_reg),
                            );

                            // Step 2: Overwrite input registers
                            if let Some(mut asm_instruction) = self
                                .try_gen_lir_spill_slot_to_other_operand(
                                    &LirOperand::PhysicalRegister(*lir_src_reg),
                                    &LirOperand::PhysicalRegister(lir_tmp_src_reg),
                                )
                            {
                                asm_instruction.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            }
                            if let Some(mut asm_instruction) = self
                                .try_gen_lir_spill_slot_to_other_operand(
                                    lir_src_expected_operand,
                                    &LirOperand::PhysicalRegister(lir_tmp_dst_expected_reg),
                                )
                            {
                                asm_instruction.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            } else {
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    self.resolve_lir_operand(lir_src_expected_operand),
                                    AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                                        &lir_tmp_dst_expected_reg,
                                    )),
                                ));
                                asm_mov.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }
                            if let Some(mut asm_instruction) = self
                                .try_gen_lir_spill_slot_to_other_operand(
                                    lir_src_desired_operand,
                                    &LirOperand::PhysicalRegister(lir_tmp_desired_reg),
                                )
                            {
                                asm_instruction.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_instruction);
                            } else {
                                let mut asm_mov = AsmInstruction::Mov(AsmMov::new(
                                    self.resolve_lir_operand(lir_src_desired_operand),
                                    AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                                        &lir_tmp_desired_reg,
                                    )),
                                ));
                                asm_mov.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                                asm_basic_block.append_instruction(asm_mov);
                            }

                            // Step 3: Execute actual instruction
                            let asm_tmp_src_operand = AsmOperand::Memory(AsmMemory::base(
                                operand_size,
                                Self::resolve_static_lir_phys_reg(&lir_tmp_src_reg),
                            ));
                            let asm_tmp_desired_operand = AsmOperand::Register(
                                Self::resolve_static_lir_phys_reg(&lir_tmp_desired_reg),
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
                            asm_basic_block.append_instruction(
                                self.gen_move_lir_reg(&lir_tmp_dst_expected_reg, &lir_dst_old_reg),
                            );
                            let mut asm_setcc = AsmInstruction::SetCC(AsmSetCC::new(
                                AsmCondition::E,
                                AsmOperand::Register(Self::resolve_static_lir_phys_reg(
                                    lir_dst_success_reg,
                                )),
                            ));
                            asm_setcc.set_debug_loc(lir_cmpxchg.get_debug_loc().cloned());
                            asm_basic_block.append_instruction(asm_setcc);

                            // Step 5:  Restore all input registers
                            if !LirPhysRegister::in_group(*lir_src_reg, *lir_dst_success_reg)
                                && !LirPhysRegister::in_group(*lir_src_reg, *lir_dst_old_reg)
                            {
                                asm_basic_block.append_instruction(
                                    self.gen_lir_spill_slot_to_reg(lir_src_reg),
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
                                        self.gen_lir_spill_slot_to_reg(lir_src_desired_reg),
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
                                    self.gen_lir_spill_slot_to_reg(&lir_tmp_src_reg),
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
                                    self.gen_lir_spill_slot_to_reg(&lir_tmp_dst_expected_reg),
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
                                    self.gen_lir_spill_slot_to_reg(&lir_tmp_desired_reg),
                                );
                            }
                        }
                    }
                }

                asm_function.append_basic_block(asm_basic_block);
            }

            assembly.insert(asm_function);
        }

        jit.assembly_functions = assembly;
    }

    fn generate_asm_global_symbol_initializers(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        let mut updated_global_symbols = Vec::new();
        for lir_global_symbol in jit.lowered_global_symbols.iter() {
            let identifier = lir_global_symbol.identifier();
            log::debug!(
                "Generate assembly initializer for global symbol \"{}\"",
                identifier
            );

            // Find symbol associated with function
            let mut asm_global_symbol = self.global_symbols.get(identifier).unwrap().clone();
            *asm_global_symbol.initializer_mut() =
                self.resolve_lir_operand(lir_global_symbol.initializer());

            updated_global_symbols.push(asm_global_symbol);
        }

        // Re-add updated global symbols
        for asm_global_symbol in updated_global_symbols {
            jit.assembly_global_symbols
                .remove(asm_global_symbol.identifier());
            jit.assembly_global_symbols.insert(asm_global_symbol);
        }

        // Add remaining symbols
        for asm_global_symbol in self.global_symbols.iter() {
            jit.assembly_global_symbols
                .insert(asm_global_symbol.clone());
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for AsmGenPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::AsmGeneration]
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

    fn run_pass(&mut self, jit: &mut JITCompiler<Alloc, Asm>) -> Result<(), PassError> {
        // Step 1: Generate assembly for global symbols
        log::info!("Generate assembly for global symbols");
        self.generate_asm_global_symbols(jit);

        // Step 2: Generate assembly for functions
        log::info!("Generate assembly for global functions");
        self.generate_asm_global_functions(jit);

        // Step 3: Generate initializer for global symbols
        log::info!("Generate assembly initializer for global symbols");
        self.generate_asm_global_symbol_initializers(jit);

        Ok(())
    }
}
