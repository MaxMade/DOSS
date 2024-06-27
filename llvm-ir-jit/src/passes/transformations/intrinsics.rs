//! Transformation pass to resolve LLVM intrinsics such as `@llvm.memcpy`, `@llvm.memmove`,
//! `@llvm.memset`, etc.

use alloc::string::ToString;

use crate::assembly::add::Add;
use crate::assembly::basic_block::BasicBlock;
use crate::assembly::cmp::Cmp;
use crate::assembly::condition::Condition;
use crate::assembly::function::Function;
use crate::assembly::instruction::Instruction;
use crate::assembly::jmp::Jmp;
use crate::assembly::mov::Mov;
use crate::assembly::mov::MovZX;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Label;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operands;
use crate::assembly::operand::Register;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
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
        //  subq $40, %rsp
        //  movq %rdi, -24(%rbp) // local_0
        //  movq %rsi, -32(%rbp) // local_1
        //  movq %rdx, -40(%rbp) // local_2
        //  movq $0, -8(%rbp) // local_3
        //  jmp .L2
        //.L3:
        //  movq -32(%rbp), %rdx
        //  movq -8(%rbp), %rax
        //  addq %rdx, %rax
        //  movq -24(%rbp), %rcx
        //  movq -8(%rbp), %rdx
        //  addq %rcx, %rdx
        //  movzbl (%rax), %eax
        //  movb %al, (%rdx)
        //  addq $1, -8(%rbp)
        //.L2:
        //  movq -8(%rbp), %rax
        //  cmpq -40(%rbp), %rax
        //  jb .L3
        //  movq -24(%rbp), %rax
        //  movq %rbp, %rsp
        //  popq %rbp
        //  ret
        let imm_0 = Operands::Immediate(Immediate::Immediate64(0));
        let imm_1 = Operands::Immediate(Immediate::Immediate64(1));
        let imm_neg_40 = Operands::Immediate(Immediate::Immediate64(40));
        let al = Operands::Register(Register::AL);
        let eax = Operands::Register(Register::EAX);
        let rax = Operands::Register(Register::RAX);
        let rbp = Operands::Register(Register::RBP);
        let rcx = Operands::Register(Register::RCX);
        let rdi = Operands::Register(Register::RDI);
        let rdx = Operands::Register(Register::RDX);
        let rsi = Operands::Register(Register::RSI);
        let rsp = Operands::Register(Register::RSP);
        let raw_label_2 = Label::new(num_labels);
        num_labels += 1;
        let raw_label_3 = Label::new(num_labels);
        num_labels += 1;
        let label_2 = Operands::Label(raw_label_2.clone());
        let label_3 = Operands::Label(raw_label_3.clone());
        let local_0 = Operands::Memory(Memory::base_displacement(
            8,
            Register::RBP,
            Immediate::Immediate64(-24),
        ));
        let local_1 = Operands::Memory(Memory::base_displacement(
            8,
            Register::RBP,
            Immediate::Immediate64(-32),
        ));
        let local_2 = Operands::Memory(Memory::base_displacement(
            8,
            Register::RBP,
            Immediate::Immediate64(-40),
        ));
        let local_3 = Operands::Memory(Memory::base_displacement(
            8,
            Register::RBP,
            Immediate::Immediate64(-8),
        ));
        let mem_rax = Operands::Memory(Memory::base(8, Register::RAX));
        let mem_rdx = Operands::Memory(Memory::base(8, Register::RDX));

        let mut basic_block = BasicBlock::new();
        basic_block.append_instruction(Instruction::Push(Push::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rsp.clone(), rbp.clone())));
        basic_block.append_instruction(Instruction::Sub(Sub::new(imm_neg_40.clone(), rsp.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rdi.clone(), local_0.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rsi.clone(), local_1.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rdx.clone(), local_2.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(imm_0.clone(), local_3.clone())));
        basic_block.append_instruction(Instruction::Jmp(Jmp::new(label_2.clone(), None)));
        function.append_basic_block(basic_block);

        let mut basic_block = BasicBlock::new();
        basic_block.append_instruction(Instruction::Push(Push::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Label(raw_label_3));
        basic_block.append_instruction(Instruction::Mov(Mov::new(local_1.clone(), rdx.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(local_3.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Add(Add::new(rdx.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(local_0.clone(), rcx.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(local_3.clone(), rdx.clone())));
        basic_block.append_instruction(Instruction::Add(Add::new(rcx.clone(), rdx.clone())));
        basic_block.append_instruction(Instruction::MovZX(MovZX::new(mem_rax, eax.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(al.clone(), mem_rdx.clone())));
        basic_block.append_instruction(Instruction::Add(Add::new(imm_1.clone(), local_3.clone())));
        function.append_basic_block(basic_block);

        let mut basic_block = BasicBlock::new();
        basic_block.append_instruction(Instruction::Label(raw_label_2));
        basic_block.append_instruction(Instruction::Mov(Mov::new(local_3.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Cmp(Cmp::new(rax.clone(), local_2.clone())));
        basic_block.append_instruction(Instruction::Jmp(Jmp::new(
            label_3.clone(),
            Some(Condition::L),
        )));
        basic_block.append_instruction(Instruction::Mov(Mov::new(local_0.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rbp.clone(), rsp.clone())));
        basic_block.append_instruction(Instruction::Pop(Pop::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Ret(Ret::new()));
        function.append_basic_block(basic_block);

        _ = num_labels;

        jit.assembly_functions.insert(function);

        Ok(())
    }
}
