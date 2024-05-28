//! Transformations of (lowered) intermediate representation to individual assembly instructions.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::arch;
use crate::assembly::operand::Operand as _;
use crate::instructions::instruction::LoweredInstruction;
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
use crate::instructions::predicate::Predicate as LirPredicate;

use crate::assembly::add::Add as AsmAdd;
use crate::assembly::and::And as AsmAnd;
use crate::assembly::basic_block::BasicBlock as AsmBasicBlock;
use crate::assembly::call::Call as AsmCall;
use crate::assembly::cmov::CMov as AsmCMov;
use crate::assembly::cmp::Cmp as AsmCmp;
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
use crate::assembly::jmp::Jmp as AsmJmp;
use crate::assembly::lea::Lea as AsmLea;
use crate::assembly::mfence::MFence as AsmMFence;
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
use crate::assembly::xadd::XAdd as AsmXAdd;
use crate::assembly::xchg::XChg as AsmXChg;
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
        for lir_function in jit.lowered_functions.iter() {
            log::debug!(
                "Generate assembly for function \"{}\"",
                lir_function.identifier
            );

            //
            // Create empty function
            //
            let mut asm_function =
                AsmFunction::new(lir_function.identifier.clone(), lir_function.is_global());

            //
            // Generate function specific `AsmGenFnPass`
            //
            let mut fn_pass = AsmGenFnPass::new();

            //
            // Allocate a fresh label per basic block
            //
            for lir_basic_block in lir_function.basic_blocks() {
                let asm_label = AsmLabel::new(label_count);
                label_count += 1;

                // Update map from LIR to Asm labels
                let lir_label = lir_basic_block.label();
                fn_pass.labels.insert(lir_label.clone(), asm_label);
            }

            //
            // Check for variadic functions and prepare necessary structs
            //
            let is_variadic = lir_function.is_variadic();
            const LIR_VA_REG_SAVE_AREA_IDENTIFIER: u32 = u32::MAX - 1;
            let lir_va_reg_save_area = LirLocalSymbol {
                identifier: LIR_VA_REG_SAVE_AREA_IDENTIFIER,
                size: 48,
                alignment: 8,
            };

            //
            // Sort local variables by alignment
            //
            let mut local_symbols: Vec<_> = lir_function.local_symbols().collect();
            if is_variadic {
                local_symbols.push(&lir_va_reg_save_area);
            }
            local_symbols.sort_by(|x, y| y.alignment.cmp(&x.alignment));
            if let Some(local_symbol) = local_symbols.first() {
                if local_symbol.alignment as usize > arch::STACK_ALIGNMENT {
                    todo!("Unnatural alignment of local variables is currently unsupported");
                }
            }

            //
            // Calculate stack layout based on required alignment/size
            //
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
                AsmOperand::Immediate(AsmImmediate::Immediate64(
                    i64::try_from(stack_frame_size).unwrap(),
                )),
                AsmOperand::Register(AsmRegister::RSP),
            )));
            // XXX: Inline first part of llvm.va_start
            if is_variadic {
                // Store parameter, that are passed in registers, in register save area
                let asm_reg_save = fn_pass.resolve_lir_operand(
                    jit,
                    LirOperand::LocalSymbol(lir_va_reg_save_area.clone()),
                );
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
                        AsmOperand::Memory(AsmMemory {
                            size,
                            base: Some(base),
                            symbol: None,
                            index: None,
                            scale: _,
                            displacement: Some(displacement),
                        }) => {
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
            let mut lir_virt_reg_iter = lir_function.virt_parameter_iter().skip(6);
            let mut lir_phys_reg_iter = lir_function.phys_parameter_iter().skip(6);
            while let (Some(_), Some(lir_phys_reg)) =
                (lir_virt_reg_iter.next(), lir_phys_reg_iter.next())
            {
                if let Some(lir_phys_reg) = lir_phys_reg {
                    let asm_src = AsmOperand::Memory(AsmMemory::base_displacement(
                        8,
                        AsmRegister::RSP,
                        AsmImmediate::Immediate64(stack_frame_size as i64 + 16 + i * 8),
                    ));
                    let asm_dst = fn_pass
                        .resolve_lir_operand(jit, LirOperand::PhysicalRegister(*lir_phys_reg));
                    let asm_mov = AsmInstruction::Mov(AsmMov::new(asm_src, asm_dst));
                    asm_basic_block.append_instruction(asm_mov);
                }

                i += 1;
            }
            asm_function.append_basic_block(asm_basic_block);

            //
            // Update instructions
            //
            for lir_basic_block in lir_function.basic_blocks() {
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
                            // XXX: Inline second part of llvm.va_start
                            if matches!(lir_call.get_target(), LirOperand::FunctionSymbol(LirFunctionSymbol { identifier }) if identifier == "llvm.va_start" )
                            {
                                let (
                                    asm_dst_gp_offset,
                                    asm_dst_fp_offset,
                                    asm_dst_overflow_arg_area,
                                    asm_dst_reg_save_area,
                                ) = match lir_call.get_parameters().next().unwrap() {
                                    LirOperand::PhysicalRegister(lir_base) => {
                                        let asm_base =
                                            AsmGenFnPass::resolve_lir_phys_reg(*lir_base);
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
                                        *fn_pass.stack_frame.get(&lir_va_reg_save_area).unwrap()
                                            as i32,
                                    )),
                                    asm_dst_reg_save_area,
                                ));
                                asm_basic_block.append_instruction(asm_sub);

                                continue;
                            }

                            // XXX: Ignore llvm.va_end
                            if matches!(lir_call.get_target(), LirOperand::FunctionSymbol(LirFunctionSymbol { identifier }) if identifier == "llvm.va_end" )
                            {
                                continue;
                            }

                            const NUM_REG_PARAMETER: usize = 6;
                            if matches!(lir_call.get_parameters().len().checked_sub(NUM_REG_PARAMETER), Some(rem) if rem % 2 != 0)
                            {
                                let asm_alignment =
                                    AsmOperand::Immediate(AsmImmediate::Immediate64(8));
                                let asm_sub = AsmInstruction::Sub(AsmSub::new(
                                    asm_alignment,
                                    AsmOperand::Register(AsmRegister::RSP),
                                ));
                                asm_basic_block.append_instruction(asm_sub);
                            }
                            for lir_parameter in
                                lir_call.get_parameters().skip(NUM_REG_PARAMETER).rev()
                            {
                                let asm_parameter =
                                    match fn_pass.resolve_lir_operand(jit, lir_parameter.clone()) {
                                        AsmOperand::Register(register) => {
                                            AsmOperand::Register(register.resize(8))
                                        }
                                        AsmOperand::Immediate(AsmImmediate::Immediate8(
                                            immediate,
                                        )) => AsmOperand::Immediate(AsmImmediate::Immediate64(
                                            immediate as i64,
                                        )),
                                        AsmOperand::Immediate(AsmImmediate::Immediate16(
                                            immediate,
                                        )) => AsmOperand::Immediate(AsmImmediate::Immediate64(
                                            immediate as i64,
                                        )),
                                        AsmOperand::Immediate(AsmImmediate::Immediate32(
                                            immediate,
                                        )) => AsmOperand::Immediate(AsmImmediate::Immediate64(
                                            immediate as i64,
                                        )),
                                        AsmOperand::Immediate(AsmImmediate::Immediate64(
                                            immediate,
                                        )) => AsmOperand::Immediate(AsmImmediate::Immediate64(
                                            immediate as i64,
                                        )),
                                        _ => panic!(),
                                    };
                                let asm_push = AsmInstruction::Push(AsmPush::new(asm_parameter));
                                asm_basic_block.append_instruction(asm_push);
                            }

                            let target = fn_pass.resolve_lir_operand(jit, lir_call.get_target());
                            let asm_call = AsmInstruction::Call(AsmCall::new(target));
                            asm_basic_block.append_instruction(asm_call);

                            if let Some(mut num_stack_parameter) = lir_call
                                .get_parameters()
                                .len()
                                .checked_sub(NUM_REG_PARAMETER)
                            {
                                // Align stack
                                num_stack_parameter += num_stack_parameter % 2;

                                let asm_add = AsmInstruction::Add(AsmAdd::new(
                                    AsmOperand::Immediate(AsmImmediate::Immediate64(
                                        (num_stack_parameter * 8) as i64,
                                    )),
                                    AsmOperand::Register(AsmRegister::RSP),
                                ));
                                asm_basic_block.append_instruction(asm_add);
                            }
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
                            match lir_jmp.get_predicate() {
                                Some(LirPredicate::True) => {
                                    let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                    let condition = fn_pass
                                        .resolve_lir_operand(jit, lir_jmp.get_condition().unwrap());
                                    let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                    asm_basic_block.append_instruction(asm_cmp);

                                    let asm_jmp = AsmInstruction::Jmp(AsmJmp::new(
                                        target,
                                        Some(AsmCondition::E),
                                    ));
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                                Some(LirPredicate::False) => {
                                    let one = AsmOperand::Immediate(AsmImmediate::Immediate8(1));
                                    let condition = fn_pass
                                        .resolve_lir_operand(jit, lir_jmp.get_condition().unwrap());
                                    let asm_cmp = AsmInstruction::Cmp(AsmCmp::new(condition, one));
                                    asm_basic_block.append_instruction(asm_cmp);

                                    let asm_jmp = AsmInstruction::Jmp(AsmJmp::new(
                                        target,
                                        Some(AsmCondition::NE),
                                    ));
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                                Some(lir_predicate) => {
                                    let condition = fn_pass.resolve_predicate(lir_predicate);
                                    let asm_jmp =
                                        AsmInstruction::Jmp(AsmJmp::new(target, Some(condition)));
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                                None => {
                                    let asm_jmp = AsmInstruction::Jmp(AsmJmp::new(target, None));
                                    asm_basic_block.append_instruction(asm_jmp);
                                }
                            }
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
                                    let lea_index = match lea_index.size() == 8 {
                                        true => *lea_index,
                                        false => {
                                            let new_reg = lea_index.resize(8);
                                            let asm_movsx = AsmInstruction::MovSX(AsmMovSX::new(AsmOperand::Register(*lea_index), AsmOperand::Register(new_reg)));
                                            asm_basic_block.append_instruction(asm_movsx);
                                            new_reg
                                        }
                                    };
                                    let displacement = lea_displacement;
                                    let displacement = AsmImmediate::smallest_imm(displacement);
                                    let src = AsmOperand::Memory(AsmMemory::base_index_scale_displacement(8, *reg, lea_index, lea_scale, displacement));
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

                            let condition =
                                fn_pass.resolve_lir_operand(jit, lir_cmov.get_condition());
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
                            let asm_mov = AsmInstruction::CMov(AsmCMov::new(src, dst, condition));
                            asm_basic_block.append_instruction(asm_mov);
                        }
                        crate::instructions::instruction::Instruction::Push(_) => todo!(),
                        crate::instructions::instruction::Instruction::Pop(_) => todo!(),
                        crate::instructions::instruction::Instruction::Ret(_) => {
                            // mov %rbp, %rsp
                            asm_basic_block.append_instruction(AsmInstruction::Mov(AsmMov::new(
                                AsmOperand::Register(AsmRegister::RBP),
                                AsmOperand::Register(AsmRegister::RSP),
                            )));

                            // pop %rbp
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
                        crate::instructions::instruction::Instruction::UDiv(lir_udiv) => {
                            let divisor =
                                fn_pass.resolve_lir_operand(jit, lir_udiv.get_divisor().clone());
                            let asm_div = AsmInstruction::Div(AsmDiv::new(divisor));
                            asm_basic_block.append_instruction(asm_div);
                        }
                        crate::instructions::instruction::Instruction::SDiv(lir_sdiv) => {
                            if let LirOperand::PhysicalRegister(phys_reg) = lir_sdiv.get_quotient()
                            {
                                match phys_reg.size() {
                                    2 => asm_basic_block
                                        .append_instruction(AsmInstruction::CWD(AsmCWD::new())),
                                    4 => asm_basic_block
                                        .append_instruction(AsmInstruction::CDQ(AsmCDQ::new())),
                                    8 => asm_basic_block
                                        .append_instruction(AsmInstruction::CQO(AsmCQO::new())),
                                    size => panic!("Unexpected quotient size: {size:#x}"),
                                };
                            }
                            let divisor =
                                fn_pass.resolve_lir_operand(jit, lir_sdiv.get_divisor().clone());
                            let asm_idiv = AsmInstruction::IDiv(AsmIDiv::new(divisor));
                            asm_basic_block.append_instruction(asm_idiv);
                        }
                        crate::instructions::instruction::Instruction::AtomicExchange(
                            lir_exchange,
                        ) => {
                            let src =
                                fn_pass.resolve_lir_operand(jit, lir_exchange.get_src().unwrap());
                            let dst =
                                fn_pass.resolve_lir_operand(jit, lir_exchange.get_dst().unwrap());

                            let asm_xchg = AsmInstruction::XChg(AsmXChg::new(src, dst));
                            asm_basic_block.append_instruction(asm_xchg);
                        }
                        crate::instructions::instruction::Instruction::AtomicExchangeAdd(
                            lir_exchange,
                        ) => {
                            let src =
                                fn_pass.resolve_lir_operand(jit, lir_exchange.get_src().unwrap());
                            let dst =
                                fn_pass.resolve_lir_operand(jit, lir_exchange.get_dst().unwrap());

                            let asm_xadd = AsmInstruction::XAdd(AsmXAdd::new_with_prefix(
                                src,
                                dst,
                                AsmPrefix::Lock,
                            ));
                            asm_basic_block.append_instruction(asm_xadd);
                        }
                        crate::instructions::instruction::Instruction::AtomicLoad(lir_load) => {
                            let src = fn_pass.resolve_lir_operand(jit, lir_load.get_src().unwrap());
                            let dst = fn_pass.resolve_lir_operand(jit, lir_load.get_dst().unwrap());

                            let asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_basic_block.append_instruction(asm_mov);

                            // XXX: No fence instruction is required here! x86_64 only allows
                            // Store-Load reodering, which are already addressed by
                            // `store`/`mfence` combination.
                        }
                        crate::instructions::instruction::Instruction::AtomicStore(lir_store) => {
                            let src =
                                fn_pass.resolve_lir_operand(jit, lir_store.get_src().unwrap());
                            let dst =
                                fn_pass.resolve_lir_operand(jit, lir_store.get_dst().unwrap());

                            let asm_mov = AsmInstruction::Mov(AsmMov::new(src, dst));
                            asm_basic_block.append_instruction(asm_mov);

                            if lir_store.get_ordering() == LirOrdering::SeqentialConsistency {
                                // XXX: For more details, see:
                                // https://makemeengr.com/why-does-a-stdatomic-store-with-sequential-consistency-use-xchg/
                                let asm_mfence = AsmInstruction::MFence(AsmMFence::new());
                                asm_basic_block.append_instruction(asm_mfence);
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
            LirPredicate::ULe => AsmCondition::BE,
            LirPredicate::True => panic!("LirPredicate::True is not supported for resolving"),
            LirPredicate::False => panic!("LirPredicate::False is not supported for resolving"),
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

        Ok(())
    }
}
