//! Transformation pass to resolve LLVM intrinsics such as `@llvm.memcpy`, `@llvm.memmove`,
//! `@llvm.memset`, etc.

use core::marker::PhantomData;

use alloc::string::ToString;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembly::and::And;
use crate::assembly::basic_block::BasicBlock;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
use crate::assembly::condition::Condition;
use crate::assembly::function::Function;
use crate::assembly::instruction::Instruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::mov::Mov;
use crate::assembly::mov::MovSB;
use crate::assembly::mov::MovSQ;
use crate::assembly::mov::StoSB;
use crate::assembly::mov::StoSQ;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operands;
use crate::assembly::operand::Register;
use crate::assembly::operand::Symbol;
use crate::assembly::or::Or;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::shift::SHL;
use crate::assembly::shift::SHR;
use crate::assembly::xor::Xor;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct IntrinsicPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> IntrinsicPass<Alloc, Asm> {
    /// Generate a new [`IntrinsicPass`] instance.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn returnaddress(jit: &mut crate::jit::JITCompiler<Alloc, Asm>) -> Function {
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
        let identifier = "llvm.returnaddress";
        let symbol = match jit
            .assembly_global_symbols
            .iter()
            .find(|symbol| symbol.identifier() == identifier)
        {
            Some(symbol) => symbol,
            None => {
                let global_symbol = Symbol::new_function(identifier.to_string(), 16, false, false);
                let id = global_symbol.id();

                jit.assembly_global_symbols.insert(global_symbol);
                jit.assembly_global_symbols.get(&id).unwrap()
            }
        };

        // Create function
        let mut function = Function::new(symbol.id(), identifier.to_string(), false, false);

        let rbp = Operands::Register(Register::RBP);
        let rsp = Operands::Register(Register::RSP);
        let rdi = Operands::Register(Register::RDI);
        let rax = Operands::Register(Register::RAX);
        let imm_0 = Operands::Immediate(Immediate::Immediate64(0));
        let ret = Operands::Memory(Memory::base_displacement(
            8,
            Register::RBP,
            Immediate::Immediate8(8),
        ));

        let mut basic_block = BasicBlock::new();
        basic_block.append_instruction(Instruction::Push(Push::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rsp.clone(), rbp.clone())));

        basic_block.append_instruction(Instruction::Xor(Xor::new(rax.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Cmp(Cmp::new(rdi.clone(), imm_0.clone())));
        basic_block.append_instruction(Instruction::CMov(CMov::new(
            ret.clone(),
            rax.clone(),
            Condition::E,
        )));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rbp.clone(), rsp.clone())));
        basic_block.append_instruction(Instruction::Pop(Pop::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Ret(Ret::new()));
        function.append_basic_block(basic_block);

        function
    }

    fn memcpy(jit: &mut crate::jit::JITCompiler<Alloc, Asm>) -> Function {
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

        // Generate Symbol (if necessary)
        let identifier = "llvm.memcpy.p0.p0.i64";
        let symbol = match jit
            .assembly_global_symbols
            .iter()
            .find(|symbol| symbol.identifier() == identifier)
        {
            Some(symbol) => symbol,
            None => {
                let global_symbol = Symbol::new_function(identifier.to_string(), 16, false, false);
                let id = global_symbol.id();

                jit.assembly_global_symbols.insert(global_symbol);
                jit.assembly_global_symbols.get(&id).unwrap()
            }
        };

        // Create function
        let mut function = Function::new(symbol.id(), identifier.to_string(), false, false);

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

        function
    }

    fn memset(jit: &mut crate::jit::JITCompiler<Alloc, Asm>) -> Function {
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
        let symbol = match jit
            .assembly_global_symbols
            .iter()
            .find(|symbol| symbol.identifier() == identifier)
        {
            Some(symbol) => symbol,
            None => {
                let global_symbol = Symbol::new_function(identifier.to_string(), 16, false, false);
                let id = global_symbol.id();

                jit.assembly_global_symbols.insert(global_symbol);
                jit.assembly_global_symbols.get(&id).unwrap()
            }
        };

        // Create function
        let mut function = Function::new(symbol.id(), identifier.to_string(), false, false);

        let imm_3 = Operands::Immediate(Immediate::Immediate8(3));
        let imm_7 = Operands::Immediate(Immediate::Immediate64(7));
        let imm_8 = Operands::Immediate(Immediate::Immediate64(8));
        let imm_16 = Operands::Immediate(Immediate::Immediate64(16));
        let imm_32 = Operands::Immediate(Immediate::Immediate64(32));
        let rbp = Operands::Register(Register::RBP);
        let rsp = Operands::Register(Register::RSP);
        let rdi = Operands::Register(Register::RDI);
        let rsi = Operands::Register(Register::RSI);
        let rcx = Operands::Register(Register::RCX);
        let rdx = Operands::Register(Register::RDX);
        let rax = Operands::Register(Register::RAX);
        let r8 = Operands::Register(Register::R8);
        let mut basic_block = BasicBlock::new();
        basic_block.append_instruction(Instruction::Push(Push::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rsp.clone(), rbp.clone())));

        basic_block.append_instruction(Instruction::And(And::new(imm_7.clone(), rsi.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rdi.clone(), r8.clone())));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rsi.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::SHL(SHL::new(imm_8, rax.clone())));
        basic_block.append_instruction(Instruction::Or(Or::new(rsi.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rax.clone(), rsi.clone())));
        basic_block.append_instruction(Instruction::SHL(SHL::new(imm_16, rax.clone())));
        basic_block.append_instruction(Instruction::Or(Or::new(rsi.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rax.clone(), rsi.clone())));
        basic_block.append_instruction(Instruction::SHL(SHL::new(imm_32, rax.clone())));
        basic_block.append_instruction(Instruction::Or(Or::new(rsi.clone(), rax.clone())));
        basic_block.append_instruction(Instruction::Mov(Mov::new(rdx.clone(), rcx.clone())));
        basic_block.append_instruction(Instruction::SHR(SHR::new(imm_3, rcx.clone())));
        basic_block.append_instruction(Instruction::StoSQ(StoSQ::new_with_prefix(Prefix::Rep)));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rdx.clone(), rcx.clone())));
        basic_block.append_instruction(Instruction::And(And::new(imm_7, rcx.clone())));
        basic_block.append_instruction(Instruction::StoSB(StoSB::new_with_prefix(Prefix::Rep)));

        basic_block.append_instruction(Instruction::Mov(Mov::new(r8.clone(), rax.clone())));

        basic_block.append_instruction(Instruction::Mov(Mov::new(rbp.clone(), rsp.clone())));
        basic_block.append_instruction(Instruction::Pop(Pop::new(rbp.clone())));
        basic_block.append_instruction(Instruction::Ret(Ret::new()));
        function.append_basic_block(basic_block);

        function
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for IntrinsicPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Intrinsics]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CodeGeneration]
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

        let function = Self::memcpy(jit);
        jit.assembly_functions.insert(function);

        let function = Self::memset(jit);
        jit.assembly_functions.insert(function);

        let function = Self::returnaddress(jit);
        jit.assembly_functions.insert(function);

        Ok(target)
    }
}
