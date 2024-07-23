//! Transformation pass to resolve LLVM intrinsics such as `@llvm.memcpy`, `@llvm.memmove`,
//! `@llvm.memset`, etc.

use alloc::string::ToString;

use crate::assembly::add::Add;
use crate::assembly::and::And;
use crate::assembly::basic_block::BasicBlock;
use crate::assembly::cmp::Cmp;
use crate::assembly::condition::Condition;
use crate::assembly::function::Function;
use crate::assembly::instruction::Instruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::jmp::Jmp;
use crate::assembly::mov::Mov;
use crate::assembly::mov::MovSB;
use crate::assembly::mov::MovSQ;
use crate::assembly::mov::MovZX;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Label;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operands;
use crate::assembly::operand::Register;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::shift::SHR;
use crate::assembly::sub::Sub;
use crate::passes::pass::Pass;
use crate::passes::pass::PassIdentifier;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct IntrinsicPass {}

impl IntrinsicPass {
    /// Generate a new [`IntrinsicPass`] instance.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for IntrinsicPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Intrinsics]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::AsmGeneration]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        jit: &mut crate::jit::JITCompiler,
    ) -> Result<(), crate::passes::pass::PassError> {
        // Get total number of labels
        let mut num_labels = 0;
        for func in jit.assembly_functions.iter() {
            for basic_block in func.basic_blocks() {
                for instruction in basic_block.instructions() {
                    if let Instruction::Label(label) = instruction {
                        num_labels = usize::max(num_labels, (*label).into());
                    }
                }
            }
        }
        num_labels += 1;

        // Create empty function
        let mut function = Function::new("llvm.memcpy.p0.p0.i64".to_string(), false);

        // TODO: Optimize me based on collected runtime knowledge
        // memcpy:
        //  pushq %rbp
        //  movq %rsp, %rbp
        //
        //  movq rdi, rax
        //
        //  movq rdx, rcx
        //  shr rcx, 3
        //  rep movsq
        //
        //  movq rdx, rcx
        //  and rcx, 7
        //  rep movsb
        //
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret
        let imm_3 = Operands::Immediate(Immediate::Immediate8(3));
        let imm_7 = Operands::Immediate(Immediate::Immediate64(7));
        let rbp = Operands::Register(Register::RBP);
        let rsp = Operands::Register(Register::RSP);
        let rdi = Operands::Register(Register::RDI);
        let rcx = Operands::Register(Register::RCX);
        let rdx = Operands::Register(Register::RDX);
        let rax = Operands::Register(Register::RAX);
        let mut basic_block = BasicBlock::new();
        basic_block.append_instruction(Instruction::Push(Push::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rsp.clone(), rbp.clone())));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rdi.clone(), rax.clone())));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rdx.clone(), rcx.clone())));
        basic_block.append_instruction(Instruction::SHR(SHR::new(imm_3, rcx.clone())));
        basic_block.append_instruction(Instruction::MovSQ(MovSQ::new_with_prefix(Prefix::Rep)));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rdx.clone(), rcx.clone())));
        basic_block.append_instruction(Instruction::And(And::new(imm_7, rcx.clone())));
        basic_block.append_instruction(Instruction::MovSB(MovSB::new_with_prefix(Prefix::Rep)));


        basic_block.append_instruction(Instruction::Mov(Mov::new(rbp.clone(), rsp.clone())));
        basic_block.append_instruction(Instruction::Pop(Pop::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Ret(Ret::new()));
        function.append_basic_block(basic_block);

        _ = num_labels;

        jit.assembly_functions.insert(function);

        Ok(())
    }
}
