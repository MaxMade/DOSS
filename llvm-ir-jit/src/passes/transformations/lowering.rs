//! Lower LLVM IR to low-level x86_64 intermediate representation.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use llvm_ir_parser::bitcode::r#type::Typed;

use crate::instructions::call::Call;
use crate::instructions::cmp::Cmp;
use crate::instructions::function::Function;
use crate::instructions::instruction::Instruction;
use crate::instructions::jmp::Jmp;
use crate::instructions::mov::Mov;
use crate::instructions::operand::FunctionSymbol;
use crate::instructions::operand::GlobalSymbol;
use crate::instructions::operand::Immediate;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::Operand;
use crate::instructions::operand::PhysicalRegister;
use crate::instructions::ret::Ret;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use llvm_ir_parser::bitcode::constant::ConstantRef;
use llvm_ir_parser::bitcode::global_variable::GlobalVariableRef;
use llvm_ir_parser::bitcode::local_variable::LocalVariableRef;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct LoweringPass {
    global_var_to_global_symbol: BTreeMap<GlobalVariableRef, GlobalSymbol>,
    local_var_to_local_operand: BTreeMap<LocalVariableRef, LocalSymbol>,
    functions: Vec<Function>,
}

impl LoweringPass {
    /// Create a new `Lowering` pass.
    pub fn new() -> Self {
        Self {
            global_var_to_global_symbol: BTreeMap::new(),
            local_var_to_local_operand: BTreeMap::new(),
            functions: Vec::new(),
        }
    }

    /// Reset internal state after sucessfully parsing a function.
    fn reset_state(&mut self) {
        self.local_var_to_local_operand.clear()
    }

    /// Reset internal state after sucessfully parsing a function.
    fn resolve_operand(&mut self, operand: llvm_ir_parser::bitcode::operand::Operand) -> Operand {
        match operand {
            llvm_ir_parser::bitcode::operand::Operand::Constant(constant) => {
                self.resolve_constant(constant)
            }
            llvm_ir_parser::bitcode::operand::Operand::Function(function) => {
                Operand::FunctionSymbol(FunctionSymbol {
                    identifier: function.upgrade().unwrap().identifier.clone(),
                })
            }
            llvm_ir_parser::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            llvm_ir_parser::bitcode::operand::Operand::LocalVariable(local_var) => {
                if let Some(local_symbol) = self.local_var_to_local_operand.get(&local_var) {
                    return Operand::LocalSymbol(local_symbol.clone());
                }

                let size = local_var.typed().as_ref().size();
                let alignment = local_var.typed().as_ref().alignment();

                let local_symbol = self.curr_function_mut().allocate_symbol(
                    u32::try_from(size).unwrap(),
                    u32::try_from(alignment).unwrap(),
                );

                self.local_var_to_local_operand
                    .insert(local_var.clone(), local_symbol.clone());
                return Operand::LocalSymbol(local_symbol);
            }
        }
    }

    fn resolve_constant(&mut self, constant: ConstantRef) -> Operand {
        match &*constant.as_ref() {
            llvm_ir_parser::bitcode::constant::Constant::Null { ty } => match ty.as_ref().size() {
                1 => Operand::Immediate(Immediate::Imm8(0)),
                2 => Operand::Immediate(Immediate::Imm16(0)),
                4 => Operand::Immediate(Immediate::Imm32(0)),
                8 => Operand::Immediate(Immediate::Imm64(0)),
                _ => panic!("Unable to resolve constant NULL value of type '{}'", ty),
            },
            llvm_ir_parser::bitcode::constant::Constant::Undef { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Integer { ty, value } => {
                if let llvm_ir_parser::bitcode::r#type::Type::Integer { width } = ty.as_ref() {
                    match width {
                        1 => return Operand::Immediate(Immediate::Imm8(*value as u8)),
                        8 => return Operand::Immediate(Immediate::Imm8(*value as u8)),
                        16 => return Operand::Immediate(Immediate::Imm16(*value as u16)),
                        32 => return Operand::Immediate(Immediate::Imm32(*value as u32)),
                        64 => return Operand::Immediate(Immediate::Imm64(*value as u64)),
                        _ => { /* Nothing to do here except from panicing */ }
                    }
                }

                panic!("Unable to resolve constant NULL value of type '{}'", ty);
            }
            llvm_ir_parser::bitcode::constant::Constant::Float { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Aggregate { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::String { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::CeBinop { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::CeCast { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::CeInboundsGep { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Data { .. } => todo!(),
            llvm_ir_parser::bitcode::constant::Constant::Inlineasm { .. } => todo!(),
        }
    }

    fn curr_function(&self) -> &Function {
        self.functions.last().unwrap()
    }

    fn curr_function_mut(&mut self) -> &mut Function {
        self.functions.last_mut().unwrap()
    }
}

impl Pass for LoweringPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::Lowering]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[]
    }

    fn requires_invalidation(&self) -> bool {
        true
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        //
        // Step 1: Lower global variables to global symbols
        //
        log::debug!("Lower global variable to global symbols");
        let global_vars: Vec<_> = jit.bitcode.global_variables.iter().cloned().collect();
        for global_var in global_vars {
            let global_symbol = jit.allocate_new_global_symbol(
                u32::try_from(global_var.as_ref().size()).unwrap(),
                u32::try_from(global_var.as_ref().alignment()).unwrap(),
            );

            log::trace!(
                "Lowered global variable '{}' to global symbol '{}'",
                global_var,
                global_symbol
            );

            self.global_var_to_global_symbol
                .insert(global_var, global_symbol);
        }

        //
        // Step 2: Lower functions
        //
        log::debug!("Lower functions");
        for function in jit.bitcode.functions.iter() {
            // Create empty lowered function.
            let lowered_function = Function::new(function.as_ref().identifier.clone());
            self.functions.push(lowered_function);

            // Allocate a label for each basic block
            let mut basic_block_id_to_label = BTreeMap::from_iter(
                function
                    .basic_blocks
                    .iter()
                    .map(|bb| (bb.get_id(), self.curr_function_mut().allocate_label())),
            );

            //
            // Step 2.1: Lower instructions
            //
            log::debug!("Lower instructions");
            for basic_block in function.basic_blocks.iter() {
                // Insert new label
                self.curr_function_mut()
                    .append_instruction(Instruction::Label(
                        basic_block_id_to_label
                            .get(&basic_block.get_id())
                            .unwrap()
                            .clone(),
                    ));

                for instruction in basic_block.instructions.iter() {
                    match &*instruction.as_ref() {
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Alloca(alloca) => {
                            let size = alloca.ty.as_ref().size();
                            let alignment = alloca.ty.as_ref().alignment();

                            let local_symbol = self.curr_function_mut().allocate_symbol(u32::try_from(size).unwrap(), u32::try_from(alignment).unwrap());

                            let local_var = match &alloca.dst_operand {
                                llvm_ir_parser::bitcode::operand::Operand::LocalVariable(local_var) => local_var.clone(),
                                _ => panic!("Destination operand of alloca must be a local variable!"),
                            };

                            log::trace!(
                                "Lowered '{}' to local symbol '{}'",
                                alloca,
                                local_symbol
                            );

                            self.local_var_to_local_operand.insert(local_var, local_symbol);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Store(store) => {
                            let src = self.resolve_operand(store.src_operand.clone());
                            let dst = self.resolve_operand(store.dst_operand.clone());

                            let mov = Instruction::Mov(Mov { src, dst });

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                store,
                                mov
                            );

                            self.curr_function_mut().append_instruction(mov);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Load(instruction) => {
                            let src = self.resolve_operand(instruction.src_operand.clone());
                            let dst = self.resolve_operand(instruction.dst_operand.clone());

                            let mov = Instruction::Mov(Mov { src, dst });

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                mov
                            );

                            self.curr_function_mut().append_instruction(mov);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Ret(ret) => {
                            if let Some(operand) = &ret.operand {
                                // Create additional mov instruction
                                let src = self.resolve_operand(operand.clone());
                                let dst = Operand::PhysicalRegister(crate::instructions::operand::PhysicalRegister::RAX);

                                let mov = Instruction::Mov(Mov { src, dst });

                                log::trace!(
                                    "Lowered '{}' to '{}' (as preparation)",
                                    ret,
                                    mov
                                );

                                self.curr_function_mut().append_instruction(mov);
                            }

                            let instruction = Instruction::Ret(Ret { });

                            log::trace!(
                                "Lowered '{}' to '{}'",
                                ret,
                                instruction
                            );

                            self.curr_function_mut().append_instruction(instruction);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Call(instruction) => {
                            // Parse operands
                            let parameters: Vec<_> = instruction.parameters.iter().map(|operand| self.resolve_operand(operand.clone())).collect();
                            let target = self.resolve_operand(instruction.func.clone());

                            // Generate call instruction
                            let call = Instruction::Call(Call { target, parameters });
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                call
                            );

                            self.curr_function_mut().append_instruction(call);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::DebugLoc(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::ICmp(instruction) => {
                            let left_src = self.resolve_operand(instruction.left_src_operand.clone());
                            let right_src = self.resolve_operand(instruction.right_src_operand.clone());
                            let dst = self.resolve_operand(instruction.dst_operand.clone());

                            // Generate cmp instruction
                            let cmp = Instruction::Cmp(Cmp { left_src, right_src, dst });
                            log::trace!(
                                "Lowered '{}' to '{}'",
                                instruction,
                                cmp
                            );

                            self.curr_function_mut().append_instruction(cmp);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Br(instruction) => {
                            if let Some(basic_block_id) = instruction.dst_label {
                                let label = basic_block_id_to_label.get(&basic_block_id).unwrap().clone();

                                // Generate jmp instruction
                                let jmp = Instruction::Jmp(Jmp { target: Operand::Label(label), condition: None });
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );

                                self.curr_function_mut().append_instruction(jmp);
                                continue;
                            } else if let (Some(condition), Some(true_basic_block_id), Some(false_basic_block_id)) = (instruction.condition.clone(), instruction.if_true_dst_label, instruction.if_false_dst_label) {
                                let condition = self.resolve_operand(condition);
                                let true_label = basic_block_id_to_label.get_mut(&true_basic_block_id).unwrap().clone();
                                let false_label = basic_block_id_to_label.get_mut(&false_basic_block_id).unwrap().clone();

                                // Generate first jmp instruction
                                let jmp = Instruction::Jmp(Jmp { target: Operand::Label(true_label), condition: Some(condition) });
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );
                                self.curr_function_mut().append_instruction(jmp);

                                // Generate second jmp instruction
                                let jmp = Instruction::Jmp(Jmp { target: Operand::Label(false_label), condition: None });
                                log::trace!(
                                    "Lowered '{}' to '{}'",
                                    instruction,
                                    jmp
                                );
                                self.curr_function_mut().append_instruction(jmp);
                                continue;
                            }

                            panic!("Expected unconditional/conditional jump, got {}", instruction);
                        }
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::BinOp(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::CastOp(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Gep(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Phi(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Switch(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Unreachable(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::Select(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::ExtractValue(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::CompareExchange(_) => todo!(),
                        llvm_ir_parser::bitcode::instructions::instruction::Instruction::AtomicRMW(_) => todo!(),
                    }
                }
            }

            self.reset_state();
            basic_block_id_to_label.clear();
        }

        while let Some(function) = self.functions.pop() {
            jit.add_function(function);
        }

        Ok(())
    }
}
