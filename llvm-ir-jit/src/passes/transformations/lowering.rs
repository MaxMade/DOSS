//! Lower LLVM IR to low-level x86_64 intermediate representation.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::instructions::function::Function;
use crate::instructions::operand::GlobalSymbol;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

#[derive(Debug)]
pub struct LoweringPass {}

impl LoweringPass {
    /// Create a new `Lowering` pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for LoweringPass {
    fn pass_identifier(&self) -> crate::passes::pass::PassIdentifier {
        PassIdentifier::Lowering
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

        let mut lookup_global_var_to_global_symbol = BTreeMap::new();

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

            lookup_global_var_to_global_symbol.insert(global_var, global_symbol);
        }

        //
        // Step 2: Lower functions
        //
        log::debug!("Lower functions");
        let mut function_to_lowered_function = BTreeMap::new();

        for function in jit.bitcode.functions.iter() {
            // Create empty lowered function.
            let mut lowered_function = Function::new(function.as_ref().identifier.clone());

            //
            // Step 2.1: Lower instructions
            //
            log::debug!("Lower instructions");
            let mut local_var_to_local_operand = BTreeMap::new();

            for instruction in function.instructions.iter() {
                match &*instruction.as_ref() {
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Alloca(alloca) => {
                        let size = alloca.ty.as_ref().size();
                        let alignment = alloca.ty.as_ref().alignment();

                        let local_symbol = lowered_function.allocate_symbol(u32::try_from(size).unwrap(), u32::try_from(alignment).unwrap());

                        let local_var = match &alloca.dst_operand {
                            llvm_ir_parser::bitcode::operand::Operand::LocalVariable(local_var) => local_var.clone(),
                            _ => panic!("Destination operand of alloca must be a local variable!"),
                        };

                        log::trace!(
                            "Lowered '{}' to local symbol '{}'",
                            alloca,
                            local_symbol
                        );

                        local_var_to_local_operand.insert(local_var, local_symbol);
                    }
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Store(_) => todo!(),
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Load(_) => todo!(),
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Ret(_) => todo!(),
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Call(_) => todo!(),
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::DebugLoc(_) => todo!(),
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::ICmp(_) => todo!(),
                    llvm_ir_parser::bitcode::instructions::instruction::Instruction::Br(_) => todo!(),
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

            function_to_lowered_function.insert(function.clone(), lowered_function);
        }

        todo!()
    }
}
