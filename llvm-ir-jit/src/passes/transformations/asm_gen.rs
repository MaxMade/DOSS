//! Transformations of (lowered) intermediate representation to individual assembly instructions.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::arch;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::shift::Direction as LirShiftDirection;
use crate::instructions::shift::Mode as LirShiftMode;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use crate::instructions::label::Label as LirLabel;
use crate::instructions::operand::LocalSymbol as LirLocalSymbol;
use crate::instructions::operand::Operand as LirOperand;
use crate::instructions::predicate::Predicate as LirPredicate;

use crate::assembly::add::Add as AsmAdd;
use crate::assembly::and::And as AsmAnd;
use crate::assembly::call::Call as AsmCall;
use crate::assembly::cmov::CMov as AsmCMov;
use crate::assembly::cmp::Cmp as AsmCmp;
use crate::assembly::condition::Condition as AsmCondition;
use crate::assembly::instruction::Instruction as AsmInstruction;
use crate::assembly::jmp::Jmp as AsmJmp;
use crate::assembly::lea::Lea as AsmLea;
use crate::assembly::mov::Mov as AsmMov;
use crate::assembly::mov::MovSX as AsmMovSX;
use crate::assembly::operand::Immediate as AsmImmediate;
use crate::assembly::operand::Label as AsmLabel;
use crate::assembly::operand::Memory as AsmMemory;
use crate::assembly::operand::Operands as AsmOperand;
use crate::assembly::operand::Register as AsmRegister;
use crate::assembly::operand::Symbol as AsmSymbol;
use crate::assembly::or::Or as AsmOr;
use crate::assembly::pop::Pop as AsmPop;
use crate::assembly::push::Push as AsmPush;
use crate::assembly::ret::Ret as AsmRet;
use crate::assembly::shift::SAL as AsmSAL;
use crate::assembly::shift::SAR as AsmSAR;
use crate::assembly::shift::SHL as AsmSHL;
use crate::assembly::shift::SHR as AsmSHR;
use crate::assembly::sub::Sub as AsmSub;
use crate::assembly::xor::Xor as AsmXor;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct AsmGenPass {}

impl AsmGenPass {
    /// Create a new `AsmGenPass` pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl AsmGenPass {
    fn resolve_lir_operand(
        operand: LirOperand,
        stack_frame: &BTreeMap<&LirLocalSymbol, u32>,
        labels: &BTreeMap<LirLabel, AsmLabel>,
    ) -> AsmOperand {
        match operand {
            LirOperand::LocalSymbol(lir_local_symbol) => {
                let mut offset = *stack_frame.get(&lir_local_symbol).unwrap();
                // Skip base pointer
                offset += 8;
                let asm_operand = AsmOperand::Memory(AsmMemory::base_displacement(
                    lir_local_symbol.size as usize,
                    AsmRegister::RBP,
                    AsmImmediate::Immediate32(-i32::try_from(offset).unwrap()),
                ));
                asm_operand
            }
            LirOperand::GlobalSymbol(_) => todo!(),
            LirOperand::FunctionSymbol(lir_symbol) => {
                let asm_operand =
                    AsmOperand::Symbol(AsmSymbol::new_function(lir_symbol.identifier.clone(), 16));
                asm_operand
            }
            LirOperand::Label(lir_label) => {
                let asm_label = match labels.get(&lir_label) {
                    Some(asm_label) => *asm_label,
                    None => panic!("Unable to find associated label for \"{}\"", lir_label),
                };
                let asm_operand = AsmOperand::Label(asm_label);
                asm_operand
            }
            LirOperand::Immediate(lir_immediate) => match lir_immediate {
                crate::instructions::operand::Immediate::Imm8(value) => {
                    let asm_operand = AsmOperand::Immediate(AsmImmediate::Immediate8(value as _));
                    asm_operand
                }
                crate::instructions::operand::Immediate::Imm16(value) => {
                    let asm_operand = AsmOperand::Immediate(AsmImmediate::Immediate16(value as _));
                    asm_operand
                }
                crate::instructions::operand::Immediate::Imm32(value) => {
                    let asm_operand = AsmOperand::Immediate(AsmImmediate::Immediate32(value as _));
                    asm_operand
                }
                crate::instructions::operand::Immediate::Imm64(value) => {
                    let asm_operand = AsmOperand::Immediate(AsmImmediate::Immediate64(value as _));
                    asm_operand
                }
            },
            LirOperand::VirtualRegister(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::PhysicalRegister(lir_phys_reg) => match lir_phys_reg {
                crate::instructions::operand::PhysicalRegister::RAX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RAX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RBX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RBX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RCX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RCX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RDX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RDX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RDI => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RDI);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RSI => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RSI);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RBP => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RBP);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::RSP => {
                    let asm_operand = AsmOperand::Register(AsmRegister::RSP);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R8 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R8);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R9 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R9);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R10 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R10);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R11 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R11);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R12 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R12);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R13 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R13);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R14 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R14);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R15 => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R15);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::EAX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::EAX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::EBX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::EBX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::ECX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::ECX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::EDX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::EDX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::EDI => {
                    let asm_operand = AsmOperand::Register(AsmRegister::EDI);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::ESI => {
                    let asm_operand = AsmOperand::Register(AsmRegister::ESI);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::EBP => {
                    let asm_operand = AsmOperand::Register(AsmRegister::EBP);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::ESP => {
                    let asm_operand = AsmOperand::Register(AsmRegister::ESP);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::AX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::AX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::BX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::BX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::CX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::CX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::DX => {
                    let asm_operand = AsmOperand::Register(AsmRegister::DX);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::DI => {
                    let asm_operand = AsmOperand::Register(AsmRegister::DI);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::SI => {
                    let asm_operand = AsmOperand::Register(AsmRegister::SI);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::BP => {
                    let asm_operand = AsmOperand::Register(AsmRegister::BP);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::SP => {
                    let asm_operand = AsmOperand::Register(AsmRegister::SP);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::AL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::AL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::BL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::BL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::CL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::CL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::DL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::DL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::AH => {
                    let asm_operand = AsmOperand::Register(AsmRegister::AH);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::BH => {
                    let asm_operand = AsmOperand::Register(AsmRegister::BH);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::CH => {
                    let asm_operand = AsmOperand::Register(AsmRegister::CH);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::DH => {
                    let asm_operand = AsmOperand::Register(AsmRegister::DH);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R8D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R8D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R9D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R9D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R10D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R10D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R11D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R11D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R12D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R12D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R13D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R13D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R14D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R14D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R15D => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R15D);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R8W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R8W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R9W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R9W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R10W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R10W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R11W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R11W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R12W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R12W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R13W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R13W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R14W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R14W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R15W => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R15W);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::SIL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::SIL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::DIL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::DIL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::BPL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::BPL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::SPL => {
                    let asm_operand = AsmOperand::Register(AsmRegister::SPL);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R8B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R8B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R9B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R9B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R10B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R10B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R11B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R11B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R12B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R12B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R13B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R13B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R14B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R14B);
                    asm_operand
                }
                crate::instructions::operand::PhysicalRegister::R15B => {
                    let asm_operand = AsmOperand::Register(AsmRegister::R15B);
                    asm_operand
                }
                _ => {
                    panic!(
                        "Address the {} directly is currently not supported!",
                        lir_phys_reg
                    );
                }
            },
            LirOperand::VirtualRegisterIndirect(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::PhysicalRegisterIndirect(lir_phys_indirect) => {
                let asm_phys_reg = match Self::resolve_lir_operand(
                    LirOperand::PhysicalRegister(lir_phys_indirect.phys_reg),
                    stack_frame,
                    labels,
                ) {
                    AsmOperand::Register(asm_phys_reg) => asm_phys_reg,
                    _ => panic!("Expected physical register as part of PhysicalRegisterIndirect"),
                };

                let asm_operand = AsmOperand::Memory(AsmMemory::base(
                    lir_phys_indirect.size as usize,
                    asm_phys_reg,
                ));
                asm_operand
            }
        }
    }

    fn resolve_predicate(lir_predicate: LirPredicate) -> AsmCondition {
        match lir_predicate {
            LirPredicate::Eq => AsmCondition::E,
            LirPredicate::Ne => AsmCondition::NE,
            LirPredicate::Gt => AsmCondition::G,
            LirPredicate::Ge => AsmCondition::GE,
            LirPredicate::Lt => AsmCondition::L,
            LirPredicate::Le => AsmCondition::LE,
        }
    }
}

impl Pass for AsmGenPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::AsmGeneration]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
        ]
    }

    fn requires_invalidation(&self) -> bool {
        false
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        let mut assembly = BTreeMap::new();
        let mut label_count = 0;
        for func in jit.lowered_functions.iter() {
            log::info!("Generate assembly for function \"{}\"", func.identifier);

            // Get function identifier
            let identifier = &func.identifier;

            // Counter to get fresh label ID
            let mut label_map = BTreeMap::new();

            // Allocate a fresh label per basic block
            for lir_basic_block in func.basic_blocks() {
                let asm_label = AsmLabel::new(label_count);
                label_count += 1;

                // Update map from LIR to Asm labels
                let lir_label = lir_basic_block.label();
                label_map.insert(lir_label.clone(), asm_label);
            }

            // Sort local variables by alignment
            let mut local_symbols: Vec<_> = func.local_symbols().collect();
            local_symbols.sort_by(|x, y| y.alignment.cmp(&x.alignment));
            if let Some(local_symbol) = local_symbols.first() {
                if local_symbol.alignment as usize > arch::STACK_ALIGNMENT {
                    todo!("Unnatural alignment of local variables is currently unsupported");
                }
            }

            // Calculate stack layout based on required alignment/size
            let mut stack_frame = BTreeMap::new();
            let mut stack_frame_size = 0;
            for local_symbol in local_symbols.iter() {
                let alignment = local_symbol.alignment;
                let size = local_symbol.size;

                // Meet required alignment
                stack_frame_size = (stack_frame_size + alignment - 1) & !(alignment - 1);

                log::trace!(
                    "Local Symbol \"{}\" (size: {}, alignment: {}) at -{}(%rbp)",
                    local_symbol,
                    size,
                    alignment,
                    stack_frame_size
                );

                stack_frame.insert(*local_symbol, stack_frame_size);
                stack_frame_size += size;
            }
            stack_frame_size = (stack_frame_size + arch::STACK_ALIGNMENT as u32 - 1)
                & !(arch::STACK_ALIGNMENT as u32 - 1);

            // Generate function prologue:
            let mut asm_instructions = Vec::new();
            // push %rbp
            asm_instructions.push(AsmInstruction::Push(AsmPush::new(AsmOperand::Register(
                AsmRegister::RBP,
            ))));
            // mov %rsp, %rbp
            asm_instructions.push(AsmInstruction::Mov(AsmMov::new(
                AsmOperand::Register(AsmRegister::RSP),
                AsmOperand::Register(AsmRegister::RBP),
            )));
            // sub %rsp, $x
            asm_instructions.push(AsmInstruction::Sub(AsmSub::new(
                AsmOperand::Immediate(AsmImmediate::Immediate64(
                    i64::try_from(stack_frame_size).unwrap(),
                )),
                AsmOperand::Register(AsmRegister::RSP),
            )));

            for lir_basic_block in func.basic_blocks() {
                // Insert assembly label
                asm_instructions.push(AsmInstruction::Label(
                    *label_map.get(lir_basic_block.label()).unwrap(),
                ));

                // Generate assemly sequence for each instruction
                for lir_instruction in lir_basic_block.instructions() {
                    log::trace!("Processing: {}", lir_instruction);
                    match lir_instruction {
                        crate::instructions::instruction::Instruction::Add(lir_add) => {
                            let src = Self::resolve_lir_operand(
                                lir_add.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_add.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_add = AsmInstruction::Add(AsmAdd::new(src, dst));
                            asm_instructions.push(asm_add);
                        }
                        crate::instructions::instruction::Instruction::And(lir_and) => {
                            let src = Self::resolve_lir_operand(
                                lir_and.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_and.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_and = AsmInstruction::And(AsmAnd::new(src, dst));
                            asm_instructions.push(asm_and);
                        }
                        crate::instructions::instruction::Instruction::Call(lir_call) => {
                            let target = Self::resolve_lir_operand(
                                lir_call.get_target(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_call = AsmInstruction::Call(AsmCall::new(target));
                            asm_instructions.push(asm_call);
                        }
                        crate::instructions::instruction::Instruction::Cmp(lir_cmp) => {
                            let left_src = Self::resolve_lir_operand(
                                lir_cmp.get_left_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let right_src = Self::resolve_lir_operand(
                                lir_cmp.get_right_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(left_src, right_src));
                            asm_instructions.push(asm_cmp);
                        }
                        crate::instructions::instruction::Instruction::Jmp(lir_jmp) => {
                            let target = Self::resolve_lir_operand(
                                lir_jmp.get_target(),
                                &stack_frame,
                                &label_map,
                            );
                            let condition = match lir_jmp.get_predicate() {
                                Some(predicate) => Some(Self::resolve_predicate(predicate)),
                                None => None,
                            };
                            let asm_jmp = AsmInstruction::Jmp(AsmJmp::new(target, condition));
                            asm_instructions.push(asm_jmp);
                        }
                        crate::instructions::instruction::Instruction::Lea(lir_lea) => {
                            let src = Self::resolve_lir_operand(
                                lir_lea.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_lea.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let index = lir_lea.get_index().map(|index| {
                                Self::resolve_lir_operand(index, &stack_frame, &label_map)
                            });
                            let scale = lir_lea.get_scale().map(|scale| {
                                Self::resolve_lir_operand(scale, &stack_frame, &label_map)
                            });
                            let displacement = lir_lea.get_displacement().map(|displacement| {
                                Self::resolve_lir_operand(displacement, &stack_frame, &label_map)
                            });

                            let asm_lea = match (&src, &index, &scale, &displacement) {
                                (AsmOperand::Memory(src), None, None, None) => AsmInstruction::Lea(AsmLea::new(AsmOperand::Memory(*src), dst)),
                                (AsmOperand::Memory(AsmMemory { size, base: Some(mem_base), index: None, scale: _, displacement: Some(mem_displacement) }), Some(AsmOperand::Immediate(index)), Some(AsmOperand::Immediate(scale)), None) => {
                                    let mem_displacement = match mem_displacement {
                                        AsmImmediate::Immediate8(imm) => *imm as i64,
                                        AsmImmediate::Immediate16(imm) => *imm as i64,
                                        AsmImmediate::Immediate32(imm) => *imm as i64,
                                        AsmImmediate::Immediate64(imm) => *imm as i64,
                                    };

                                    let index = match index {
                                        AsmImmediate::Immediate8(imm) => *imm as i64,
                                        AsmImmediate::Immediate16(imm) => *imm as i64,
                                        AsmImmediate::Immediate32(imm) => *imm as i64,
                                        AsmImmediate::Immediate64(imm) => *imm as i64,
                                    };

                                    let scale = match scale {
                                        AsmImmediate::Immediate8(imm) => *imm as i64,
                                        AsmImmediate::Immediate16(imm) => *imm as i64,
                                        AsmImmediate::Immediate32(imm) => *imm as i64,
                                        AsmImmediate::Immediate64(imm) => *imm as i64,
                                    };

                                    let displacement = mem_displacement + index * scale;
                                    let displacement = if let Ok(displacement) = i8::try_from(displacement) {
                                        AsmImmediate::Immediate8(displacement)
                                    } else if let Ok(displacement) = i16::try_from(displacement) {
                                        AsmImmediate::Immediate16(displacement)
                                    } else if let Ok(displacement) = i32::try_from(displacement) {
                                        AsmImmediate::Immediate32(displacement)
                                    } else {
                                        AsmImmediate::Immediate64(displacement)
                                    };

                                    let src = AsmOperand::Memory(AsmMemory::base_displacement(*size, *mem_base, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
                                }
                                _ => todo!("Did not expect following as valid combination for LEA instruction: src: {:?}, dst: {:?}, index: {:?}, scale: {:?}, displacement: {:?}", src, dst, index, scale, displacement),
                            };
                            asm_instructions.push(asm_lea);
                        }
                        crate::instructions::instruction::Instruction::Mov(lir_mov) => {
                            let src = Self::resolve_lir_operand(
                                lir_mov.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_mov.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );

                            let asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_instructions.push(asm_mov);
                        }
                        crate::instructions::instruction::Instruction::MovSx(lir_movsx) => {
                            let src = Self::resolve_lir_operand(
                                lir_movsx.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_movsx.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );

                            let asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(src, dst));
                            asm_instructions.push(asm_movsx);
                        }
                        crate::instructions::instruction::Instruction::MovZx(_) => todo!(),
                        crate::instructions::instruction::Instruction::CMov(lir_cmov) => {
                            let src = Self::resolve_lir_operand(
                                lir_cmov.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_cmov.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );

                            let condition = Self::resolve_predicate(lir_cmov.get_predicate());

                            let asm_mov = AsmInstruction::CMov(AsmCMov::new(src, dst, condition));
                            asm_instructions.push(asm_mov);
                        }
                        crate::instructions::instruction::Instruction::Push(_) => todo!(),
                        crate::instructions::instruction::Instruction::Pop(_) => todo!(),
                        crate::instructions::instruction::Instruction::Ret(_) => {
                            // Nothing to do here - RET is handled by function epilogue
                        }
                        crate::instructions::instruction::Instruction::Sub(lir_sub) => {
                            let src = Self::resolve_lir_operand(
                                lir_sub.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_sub.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_cmp = AsmInstruction::Sub(AsmSub::new(src, dst));
                            asm_instructions.push(asm_cmp);
                        }
                        crate::instructions::instruction::Instruction::Shift(lir_shift) => {
                            let src = Self::resolve_lir_operand(
                                lir_shift.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_shift.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );

                            let asm_shift = match (lir_shift.get_mode(), lir_shift.get_direction())
                            {
                                (LirShiftMode::Arithmtic, LirShiftDirection::Left) => {
                                    AsmInstruction::SAL(AsmSAL::new(src, dst))
                                }
                                (LirShiftMode::Arithmtic, LirShiftDirection::Right) => {
                                    AsmInstruction::SAR(AsmSAR::new(src, dst))
                                }
                                (LirShiftMode::Logical, LirShiftDirection::Left) => {
                                    AsmInstruction::SHL(AsmSHL::new(src, dst))
                                }
                                (LirShiftMode::Logical, LirShiftDirection::Right) => {
                                    AsmInstruction::SHR(AsmSHR::new(src, dst))
                                }
                            };

                            asm_instructions.push(asm_shift);
                        }
                        crate::instructions::instruction::Instruction::Or(lir_or) => {
                            let src = Self::resolve_lir_operand(
                                lir_or.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_or.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_or = AsmInstruction::Or(AsmOr::new(src, dst));
                            asm_instructions.push(asm_or);
                        }
                        crate::instructions::instruction::Instruction::Xor(lir_xor) => {
                            let src = Self::resolve_lir_operand(
                                lir_xor.get_src().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let dst = Self::resolve_lir_operand(
                                lir_xor.get_dst().unwrap(),
                                &stack_frame,
                                &label_map,
                            );
                            let asm_and = AsmInstruction::Xor(AsmXor::new(src, dst));
                            asm_instructions.push(asm_and);
                        }
                    }
                }
            }

            // Generate function epilogue

            // mov %rsp, %rbp
            asm_instructions.push(AsmInstruction::Mov(AsmMov::new(
                AsmOperand::Register(AsmRegister::RBP),
                AsmOperand::Register(AsmRegister::RSP),
            )));

            // push %rbp
            asm_instructions.push(AsmInstruction::Pop(AsmPop::new(AsmOperand::Register(
                AsmRegister::RBP,
            ))));

            // ret
            asm_instructions.push(AsmInstruction::Ret(AsmRet::new()));

            assembly.insert(identifier.clone(), asm_instructions);
        }

        jit.assembly = assembly;

        Ok(())
    }
}
