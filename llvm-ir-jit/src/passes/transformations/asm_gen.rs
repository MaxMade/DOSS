//! Transformations of (lowered) intermediate representation to individual assembly instructions.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::arch;
use crate::assembly::instruction::AssemblyInstruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::shift::Direction as LirShiftDirection;
use crate::instructions::shift::Mode as LirShiftMode;
use crate::jit::JITCompiler;
use crate::passes::assembly_update::Insertion;
use crate::passes::assembly_update::Replacement;
use crate::passes::assembly_update::Update;
use crate::passes::assembly_update::Updates;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use crate::instructions::label::Label as LirLabel;
use crate::instructions::operand::FunctionSymbol as LirFunctionSymbol;
use crate::instructions::operand::Immediate as LirImmediate;
use crate::instructions::operand::LocalSymbol as LirLocalSymbol;
use crate::instructions::operand::Operand as LirOperand;
use crate::instructions::operand::PhysicalRegister as LirPhysRegister;
use crate::instructions::predicate::Predicate as LirPredicate;

use crate::assembly::add::Add as AsmAdd;
use crate::assembly::and::And as AsmAnd;
use crate::assembly::basic_block::BasicBlock as AsmBasicBlock;
use crate::assembly::call::Call as AsmCall;
use crate::assembly::cmov::CMov as AsmCMov;
use crate::assembly::cmp::Cmp as AsmCmp;
use crate::assembly::condition::Condition as AsmCondition;
use crate::assembly::function::Function as AsmFunction;
use crate::assembly::imul::IMul as AsmIMul;
use crate::assembly::instruction::Instruction as AsmInstruction;
use crate::assembly::jmp::Jmp as AsmJmp;
use crate::assembly::lea::Lea as AsmLea;
use crate::assembly::mov::Mov as AsmMov;
use crate::assembly::mov::MovSX as AsmMovSX;
use crate::assembly::mov::MovZX as AsmMovZX;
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
use crate::assembly::xor::Xor as AsmXor;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct AsmGenPass {}

impl AsmGenPass {
    /// Create a new `AsmGenPass` pass.
    pub fn new() -> Self {
        Self {}
    }

    fn generate_asm_global_symbols(&self, jit: &mut JITCompiler) {
        for lir_global_symbol in jit.lowered_global_symbols.iter() {
            log::debug!(
                "Generate assembly for global symbol \"{}\"",
                lir_global_symbol.identifier
            );

            let asm_initializer = lir_global_symbol
                .initializer
                .iter()
                .map(|operand| match operand {
                    LirOperand::GlobalSymbol(_) => todo!(),
                    LirOperand::Immediate(immediate) => {
                        AsmOperand::Immediate(AsmGenFnPass::resolve_lir_immediate(*immediate))
                    }
                    _ => panic!(
                        "Expected global symbol or immediate as initializer of global symbol!"
                    ),
                })
                .collect();

            let asm_symbol = AsmSymbol::new_global_var(
                lir_global_symbol.identifier.clone(),
                lir_global_symbol.size as usize,
                lir_global_symbol.alignment as usize,
                asm_initializer,
            );

            jit.assembly_global_symbols.insert(asm_symbol);
        }
    }

    fn generate_asm_global_functions(&self, jit: &mut JITCompiler) {
        let mut assembly = BTreeSet::new();
        let mut label_count = 0;
        for func in jit.lowered_functions.iter() {
            log::debug!("Generate assembly for function \"{}\"", func.identifier);

            // Create empty fucntion
            let mut asm_function = AsmFunction::new(func.identifier.clone(), func.is_global());

            // Generate function specific `AsmGenFnPass`
            let mut fn_pass = AsmGenFnPass::new();

            // Allocate a fresh label per basic block
            for lir_basic_block in func.basic_blocks() {
                let asm_label = AsmLabel::new(label_count);
                label_count += 1;

                // Update map from LIR to Asm labels
                let lir_label = lir_basic_block.label();
                fn_pass.labels.insert(lir_label.clone(), asm_label);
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
            let mut stack_frame_size = 0;
            for local_symbol in local_symbols.iter() {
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

                fn_pass.stack_frame.insert(*local_symbol, stack_frame_size);
            }
            stack_frame_size = (stack_frame_size + arch::STACK_ALIGNMENT as u32 - 1)
                & !(arch::STACK_ALIGNMENT as u32 - 1);

            // Generate function prologue:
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
                AsmOperand::Immediate(AsmImmediate::Immediate64(
                    i64::try_from(stack_frame_size).unwrap(),
                )),
                AsmOperand::Register(AsmRegister::RSP),
            )));
            asm_function.append_basic_block(asm_basic_block);

            for lir_basic_block in func.basic_blocks() {
                let mut asm_basic_block = AsmBasicBlock::new();

                // Insert assembly label
                asm_basic_block.append_instruction(AsmInstruction::Label(
                    *fn_pass.labels.get(lir_basic_block.label()).unwrap(),
                ));

                // Generate assemly sequence for each instruction
                for lir_instruction in lir_basic_block.instructions() {
                    log::trace!("Processing: {}", lir_instruction);
                    match lir_instruction {
                        crate::instructions::instruction::Instruction::Add(lir_add) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_add.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_add.get_dst().unwrap());
                            let asm_add = AsmInstruction::Add(AsmAdd::new(src, dst));
                            asm_basic_block.append_instruction(asm_add);
                        }
                        crate::instructions::instruction::Instruction::And(lir_and) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_and.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_and.get_dst().unwrap());
                            let asm_and = AsmInstruction::And(AsmAnd::new(src, dst));
                            asm_basic_block.append_instruction(asm_and);
                        }
                        crate::instructions::instruction::Instruction::Call(lir_call) => {
                            let target = fn_pass.resolve_lir_operand(jit, lir_call.get_target());
                            let asm_call = AsmInstruction::Call(AsmCall::new(target));
                            asm_basic_block.append_instruction(asm_call);
                        }
                        crate::instructions::instruction::Instruction::Cmp(lir_cmp) => {
                            let left_src =
                                fn_pass.resolve_lir_operand(jit, lir_cmp.get_left_src().unwrap());
                            let right_src =
                                fn_pass.resolve_lir_operand(jit, lir_cmp.get_right_src().unwrap());
                            let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(left_src, right_src));
                            asm_basic_block.append_instruction(asm_cmp);

                            let mut dst =
                                fn_pass.resolve_lir_operand(jit, lir_cmp.get_dst().unwrap());
                            if let AsmOperand::Register(dst) = &mut dst {
                                *dst = dst.resize(1);
                            };
                            let condition = fn_pass.resolve_predicate(lir_cmp.get_predicate());
                            let asm_setcc = AsmInstruction::SetCC(AsmSetCC::new(condition, dst));
                            asm_basic_block.append_instruction(asm_setcc);
                        }
                        crate::instructions::instruction::Instruction::Jmp(lir_jmp) => {
                            let target = fn_pass.resolve_lir_operand(jit, lir_jmp.get_target());
                            let condition = match lir_jmp.get_predicate() {
                                Some(predicate) => Some(fn_pass.resolve_predicate(predicate)),
                                None => None,
                            };
                            let asm_jmp = AsmInstruction::Jmp(AsmJmp::new(target, condition));
                            asm_basic_block.append_instruction(asm_jmp);
                        }
                        crate::instructions::instruction::Instruction::Lea(lir_lea) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_lea.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_lea.get_dst().unwrap());
                            let index = lir_lea
                                .get_index()
                                .map(|index| fn_pass.resolve_lir_operand(jit, index));
                            let scale = lir_lea
                                .get_scale()
                                .map(|scale| AsmGenFnPass::resolve_lir_immediate(scale));
                            let displacement = lir_lea.get_displacement().map(|displacement| {
                                AsmGenFnPass::resolve_lir_immediate(displacement)
                            });

                            let asm_lea = match (&src, &index, scale, displacement) {
                                (AsmOperand::Memory(src), None, None, None) => AsmInstruction::Lea(AsmLea::new(AsmOperand::Memory(src.clone()), dst)),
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
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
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
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
                                }
                                (AsmOperand::Register(reg), None, _, lea_displacement) => {
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_displacement(8, *reg, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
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
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
                                }
                                (AsmOperand::Register(reg), Some(AsmOperand::Register(lea_index)), Some(lea_scale), lea_displacement) => {
                                    let lea_scale: i64 = lea_scale.try_into().unwrap();
                                    let lea_scale = AsmScale::try_from(lea_scale).expect("Unable to convert");
                                    let lea_displacement: i64 = match lea_displacement {
                                        Some(lea_displacement) => lea_displacement.try_into().unwrap(),
                                        None => 0,
                                    };
                                    let displacement = lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_index_scale_displacement(8, *reg, *lea_index, lea_scale, displacement));
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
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
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
                                }
                                (AsmOperand::Symbol(symbol) , None, None, None) => {
                                    let src = AsmOperand::Memory(AsmMemory::symbol(symbol.size(), symbol.clone()));
                                    AsmInstruction::Lea(AsmLea::new(src, dst))
                                }
                                _ => todo!("Did not expect following as valid combination for LEA instruction: src: {:?}, dst: {:?}, index: {:?}, scale: {:?}, displacement: {:?}", src, dst, index, scale, displacement),
                            };
                            asm_basic_block.append_instruction(asm_lea);
                        }
                        crate::instructions::instruction::Instruction::Mov(lir_mov) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_mov.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_mov.get_dst().unwrap());

                            let asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_basic_block.append_instruction(asm_mov);
                        }
                        crate::instructions::instruction::Instruction::MovSx(lir_movsx) => {
                            let src =
                                fn_pass.resolve_lir_operand(jit, lir_movsx.get_src().unwrap());
                            let dst =
                                fn_pass.resolve_lir_operand(jit, lir_movsx.get_dst().unwrap());

                            let asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(src, dst));
                            asm_basic_block.append_instruction(asm_movsx);
                        }
                        crate::instructions::instruction::Instruction::MovZx(lir_movzx) => {
                            let src =
                                fn_pass.resolve_lir_operand(jit, lir_movzx.get_src().unwrap());
                            let dst =
                                fn_pass.resolve_lir_operand(jit, lir_movzx.get_dst().unwrap());

                            let asm_movsx = AsmInstruction::MovZX(AsmMovZX::new(src, dst));
                            asm_basic_block.append_instruction(asm_movsx);
                        }
                        crate::instructions::instruction::Instruction::Mul(lir_mul) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_mul.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_mul.get_dst().unwrap());

                            let asm_imul = AsmInstruction::IMul(AsmIMul::new(src, dst));
                            asm_basic_block.append_instruction(asm_imul);
                        }
                        crate::instructions::instruction::Instruction::CMov(lir_cmov) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_cmov.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_cmov.get_dst().unwrap());

                            let condition = fn_pass.resolve_predicate(lir_cmov.get_predicate());

                            let asm_mov = AsmInstruction::CMov(AsmCMov::new(src, dst, condition));
                            asm_basic_block.append_instruction(asm_mov);
                        }
                        crate::instructions::instruction::Instruction::Push(_) => todo!(),
                        crate::instructions::instruction::Instruction::Pop(_) => todo!(),
                        crate::instructions::instruction::Instruction::Ret(_) => {
                            // mov %rsp, %rbp
                            asm_basic_block.append_instruction(AsmInstruction::Mov(AsmMov::new(
                                AsmOperand::Register(AsmRegister::RBP),
                                AsmOperand::Register(AsmRegister::RSP),
                            )));

                            // push %rbp
                            asm_basic_block.append_instruction(AsmInstruction::Pop(AsmPop::new(
                                AsmOperand::Register(AsmRegister::RBP),
                            )));

                            // ret
                            asm_basic_block.append_instruction(AsmInstruction::Ret(AsmRet::new()));
                        }
                        crate::instructions::instruction::Instruction::Sub(lir_sub) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_sub.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_sub.get_dst().unwrap());
                            let asm_sub = AsmInstruction::Sub(AsmSub::new(src, dst));
                            asm_basic_block.append_instruction(asm_sub);
                        }
                        crate::instructions::instruction::Instruction::Shift(lir_shift) => {
                            let src =
                                fn_pass.resolve_lir_operand(jit, lir_shift.get_src().unwrap());
                            let dst =
                                fn_pass.resolve_lir_operand(jit, lir_shift.get_dst().unwrap());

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

                            asm_basic_block.append_instruction(asm_shift);
                        }
                        crate::instructions::instruction::Instruction::Or(lir_or) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_or.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_or.get_dst().unwrap());
                            let asm_or = AsmInstruction::Or(AsmOr::new(src, dst));
                            asm_basic_block.append_instruction(asm_or);
                        }
                        crate::instructions::instruction::Instruction::Xor(lir_xor) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_xor.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_xor.get_dst().unwrap());
                            let asm_and = AsmInstruction::Xor(AsmXor::new(src, dst));
                            asm_basic_block.append_instruction(asm_and);
                        }
                    }
                }

                asm_function.append_basic_block(asm_basic_block);
            }

            assembly.insert(asm_function);
        }

        jit.assembly_functions = assembly;
    }

    fn fix_overlapping_flags_modifications(&self, jit: &mut JITCompiler) {
        let mut updated_functions = BTreeSet::new();
        // Iterate over each function
        while let Some(mut function) = jit.assembly_functions.pop_first() {
            let mut updates = Updates::new();

            // Iterate over each basic block for every function
            //
            // XXX: This does only hold if the following assumption holds: Every flag (predicate)
            // is only valid within its defining basic block.
            // generating
            let mut basic_block_offset = 0;
            for basic_block in function.basic_blocks_mut() {
                // Iterate over each instruction (within the basic block) in reverse order.
                'outer: for curr_idx in
                    (0..=basic_block.instructions().len().saturating_sub(1)).rev()
                {
                    let curr_instruction = &basic_block.instructions()[curr_idx];
                    // Skip all "non-flags-consuming" instructions
                    let flags = curr_instruction.requires_flags();
                    if flags == 0 {
                        continue 'outer;
                    }

                    // Check previous instructions
                    for drag_idx in (0..=curr_idx.saturating_sub(1)).rev() {
                        let drag_instruction = &basic_block.instructions()[drag_idx];

                        // The CMP instructions resets the analysis
                        if let AsmInstruction::Cmp(_) = drag_instruction {
                            continue 'outer;
                        }

                        // Check for overwritten flags
                        if flags & drag_instruction.modifies_flags() != 0 {
                            log::debug!(
                                "Overwritten FLAGS: Required flags {} ({}) and modified flags {} ({})",
                                flags,
                                curr_instruction,
                                drag_instruction.modifies_flags(),
                                drag_instruction
                            );

                            // Search for prior "flags-saving" instruction
                            for prev_idx in (0..drag_idx.saturating_sub(1)).rev() {
                                let prev_instruction = &basic_block.instructions()[prev_idx];
                                if let AsmInstruction::SetCC(setcc) = prev_instruction {
                                    if let AsmInstruction::CMov(cmov) = curr_instruction {
                                        let matching_condition =
                                            cmov.get_condition() == setcc.get_condition();
                                        let compare = match matching_condition {
                                            true => {
                                                AsmOperand::Immediate(AsmImmediate::Immediate8(1))
                                            }
                                            false => {
                                                AsmOperand::Immediate(AsmImmediate::Immediate8(0))
                                            }
                                        };
                                        let insertion = Insertion::new(
                                            basic_block_offset,
                                            curr_idx,
                                            AsmInstruction::Cmp(AsmCmp::new(
                                                setcc.get_dst().unwrap(),
                                                compare,
                                            )),
                                        );
                                        updates.add_update(Update::Insertion(insertion));

                                        let replacement = match matching_condition {
                                            true => Replacement::new(
                                                basic_block_offset,
                                                curr_idx,
                                                AsmInstruction::CMov(AsmCMov::new(
                                                    cmov.get_src().unwrap(),
                                                    cmov.get_dst().unwrap(),
                                                    AsmCondition::E,
                                                )),
                                            ),
                                            false => Replacement::new(
                                                basic_block_offset,
                                                curr_idx,
                                                AsmInstruction::CMov(AsmCMov::new(
                                                    cmov.get_src().unwrap(),
                                                    cmov.get_dst().unwrap(),
                                                    AsmCondition::NE,
                                                )),
                                            ),
                                        };
                                        updates.add_update(Update::Replacement(replacement));
                                    }

                                    continue 'outer;
                                }
                            }
                            panic!("Found overwritten flags with prior SETcc instruction!");
                        }
                    }
                }
                basic_block_offset += 1;
            }

            updates.apply_updates(&mut function);
            updated_functions.insert(function);
        }
        jit.assembly_functions = updated_functions;
    }
}

struct AsmGenFnPass<'a> {
    stack_frame: BTreeMap<&'a LirLocalSymbol, u32>,
    labels: BTreeMap<LirLabel, AsmLabel>,
}

impl<'a> AsmGenFnPass<'a> {
    fn new() -> Self {
        Self {
            stack_frame: BTreeMap::new(),
            labels: BTreeMap::new(),
        }
    }

    fn resolve_lir_operand(&self, jit: &JITCompiler, operand: LirOperand) -> AsmOperand {
        match operand {
            LirOperand::LocalSymbol(lir_local_symbol) => {
                AsmOperand::Memory(self.resolve_lir_local_symbol(lir_local_symbol.clone()))
            }
            LirOperand::GlobalSymbol(lir_global_symbol) => AsmOperand::Symbol(
                jit.assembly_global_symbols
                    .get(lir_global_symbol.identifier.as_str())
                    .unwrap()
                    .clone(),
            ),
            LirOperand::FunctionSymbol(lir_function_symbol) => AsmOperand::Symbol(
                Self::resolve_lir_function_symbol(lir_function_symbol.clone()),
            ),
            LirOperand::Label(lir_label) => AsmOperand::Label(self.resolve_lir_label(lir_label)),
            LirOperand::Immediate(lir_immediate) => {
                AsmOperand::Immediate(Self::resolve_lir_immediate(lir_immediate))
            }
            LirOperand::VirtualRegister(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::PhysicalRegister(lir_phys_reg) => {
                AsmOperand::Register(Self::resolve_lir_phys_reg(lir_phys_reg))
            }
            LirOperand::VirtualRegisterIndirect(_) => {
                panic!("The input (lowered) code must not contain any virtual registers!")
            }
            LirOperand::PhysicalRegisterIndirect(lir_phys_indirect) => {
                let asm_phys_reg = match self.resolve_lir_operand(
                    jit,
                    LirOperand::PhysicalRegister(lir_phys_indirect.phys_reg),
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
            LirOperand::Blob(_) => todo!(),
        }
    }

    fn resolve_lir_local_symbol(&self, lir_local_symbol: LirLocalSymbol) -> AsmMemory {
        let offset = *self.stack_frame.get(&lir_local_symbol).unwrap();
        AsmMemory::base_displacement(
            lir_local_symbol.size as usize,
            AsmRegister::RBP,
            AsmImmediate::Immediate32(-i32::try_from(offset).unwrap()),
        )
    }

    fn resolve_lir_function_symbol(lir_function_symbol: LirFunctionSymbol) -> AsmSymbol {
        AsmSymbol::new_function(lir_function_symbol.identifier.clone(), 16)
    }

    fn resolve_lir_label(&self, lir_label: LirLabel) -> AsmLabel {
        match self.labels.get(&lir_label) {
            Some(asm_label) => *asm_label,
            None => panic!("Unable to find associated label for \"{}\"", lir_label),
        }
    }

    fn resolve_lir_immediate(lir_immediate: LirImmediate) -> AsmImmediate {
        match lir_immediate {
            crate::instructions::operand::Immediate::Imm8(value) => {
                AsmImmediate::Immediate8(value as _)
            }
            crate::instructions::operand::Immediate::Imm16(value) => {
                AsmImmediate::Immediate16(value as _)
            }
            crate::instructions::operand::Immediate::Imm32(value) => {
                AsmImmediate::Immediate32(value as _)
            }
            crate::instructions::operand::Immediate::Imm64(value) => {
                AsmImmediate::Immediate64(value as _)
            }
        }
    }

    fn resolve_lir_phys_reg(lir_phys_reg: LirPhysRegister) -> AsmRegister {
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

    fn resolve_predicate(&self, lir_predicate: LirPredicate) -> AsmCondition {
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
            LirPredicate::ULe => AsmCondition::AE,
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
        // Step 1: Generate assembly for global symbols
        log::info!("Generate assembly for global symbols");
        self.generate_asm_global_symbols(jit);

        // Step 2: Generate assembly for functions
        log::info!("Generate assembly for global functions");
        self.generate_asm_global_functions(jit);

        // Step 3: Fix overlapping FLAGS register modifications
        log::info!("Fix overlapping FLAGS register modifications");
        self.fix_overlapping_flags_modifications(jit);

        Ok(())
    }
}
