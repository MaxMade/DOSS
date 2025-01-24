//! Specialized Assembler for Userspace.

use core::ffi::c_void;
use core::ptr::NonNull;

use alloc::vec;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembler::assembler::AssemblerError;
use crate::assembler::assembler::GenericAssembler;
use crate::assembly::function::Function;
use crate::assembly::global_variable::GlobalVariable;
use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::debug::elf::ELF;
use crate::passes::manager::PassManager;

/// Specialized Assembler for Userspace.
#[derive(Debug)]
pub struct UserspaceAssembler<A: Allocator> {
    assembler: GenericAssembler<A>,
}

impl<A: Allocator> Assembler<A> for UserspaceAssembler<A> {
    fn new(allocator: A) -> Self {
        Self {
            assembler: GenericAssembler::new(allocator),
        }
    }

    fn add_external_symbol(&mut self, id: SymbolID, addr: NonNull<c_void>) {
        self.assembler.add_external_symbol(id, addr);
    }

    fn prepare_global_variables<'a, Iter: Iterator<Item = &'a GlobalVariable>>(
        &mut self,
        global_variables: Iter,
    ) -> Result<(), AssemblerError> {
        self.assembler.prepare_global_variables(global_variables)
    }

    fn assemble_function(&mut self, function: &Function) -> Result<(), AssemblerError> {
        self.assembler.assemble_function(function)
    }

    fn get_function(&self, id: SymbolID) -> NonNull<c_void> {
        self.assembler.get_function(id)
    }

    fn prepare_function_table<
        'a,
        'b,
        Iter: ExactSizeIterator<Item = &'a Symbol>,
        Asm: Assembler<A>,
    >(
        &mut self,
        functions: Iter,
        compiler: NonNull<Compiler<A, Asm>>,
        pass_manager: NonNull<PassManager<'b, A, Asm>>,
        compile: NonNull<fn(*mut Compiler<A, Asm>, u64)>,
    ) -> Result<(), AssemblerError> {
        let callback = |symbol: &Symbol| -> Vec<u8> {
            // Code template for invoking the compiler to compile the referenced function. Ultimately, this
            // will call [`assemble_function`]:
            //
            // TODO: Replace absolute by intruction-pointer-relative addresses.
            #[rustfmt::skip]
            let compile_code_template: &[u8] = &[
                /* 0x00: */ 0x55,                                      // push   %rbp
                /* 0x01: */ 0x48, 0x89, 0xe5,                          // mov    %rsp,%rbp
                /* 0x04: */ 0x48, 0x83, 0xec, 0x30,                    // sub    $0x30,%rsp
                /* 0x08: */ 0x48, 0x89, 0x7d, 0xd0,                    // mov    %rdi,-0x30(%rbp)
                /* 0x0c: */ 0x48, 0x89, 0x75, 0xd8,                    // mov    %rsi,-0x28(%rbp)
                /* 0x10: */ 0x48, 0x89, 0x55, 0xe0,                    // mov    %rdx,-0x20(%rbp)
                /* 0x14: */ 0x48, 0x89, 0x4d, 0xe8,                    // mov    %rcx,-0x18(%rbp)
                /* 0x18: */ 0x4c, 0x89, 0x45, 0xf0,                    // mov    %r8,-0x10(%rbp)
                /* 0x1c: */ 0x4c, 0x89, 0x4d, 0xf8,                    // mov    %r9,-0x8(%rbp)
                /* 0x20: */ 0x48, 0xbf, 0x11, 0x00, 0xff, 0xee, 0xdd,  // movabs $0xaabbccddeeff0011,%rdi
                /* 0x27: */ 0xcc, 0xbb, 0xaa,
                /* 0x2a: */ 0x48, 0xbe, 0x11, 0x00, 0xff, 0xee, 0xdd,  // movabs $0xaabbccddeeff0011,%rsi
                /* 0x31: */ 0xcc, 0xbb, 0xaa,
                /* 0x34: */ 0x48, 0xba, 0x11, 0x00, 0xff, 0xee, 0xdd,  // movabs $0xaabbccddeeff0011,%rdx
                /* 0x3b: */ 0xcc, 0xbb, 0xaa,
                /* 0x3e: */ 0x48, 0xb8, 0x11, 0x00, 0xff, 0xee, 0xdd,  // movabs $0xaabbccddeeff0011,%rax
                /* 0x45: */ 0xcc, 0xbb, 0xaa,
                /* 0x48: */ 0xff, 0xd0,                                // call   *%rax
                /* 0x4a: */ 0x4c, 0x8b, 0x4d, 0xf8,                    // mov    -0x8(%rbp),%r9
                /* 0x4e: */ 0x4c, 0x8b, 0x45, 0xf0,                    // mov    -0x10(%rbp),%r8
                /* 0x52: */ 0x48, 0x8b, 0x4d, 0xe8,                    // mov    -0x18(%rbp),%rcx
                /* 0x56: */ 0x48, 0x8b, 0x55, 0xe0,                    // mov    -0x20(%rbp),%rdx
                /* 0x5a: */ 0x48, 0x8b, 0x75, 0xd8,                    // mov    -0x28(%rbp),%rsi
                /* 0x5e: */ 0x48, 0x8b, 0x7d, 0xd0,                    // mov    -0x30(%rbp),%rdi
                /* 0x62: */ 0x48, 0x89, 0xec,                          // mov    %rbp,%rsp
                /* 0x65: */ 0x5d,                                      // pop    %rbp
                /* 0x66: */ 0xeb, 0x98                                 // jmp    L0
            ];
            let compile_code_offset_jit = 0x22;
            let compile_code_offset_pass_manager = 0x2c;
            let compile_code_offset_symbol_id = 0x36;
            let compile_code_offset_compile = 0x40;

            //
            // Step 1: Allocate global function pointer table
            //
            // Code to initialize potentially unused bytes of each global function pointer table entry.
            // The instruction (sequence) should trap to indicate an error situation.
            let entry_size = (compile_code_template.len() + arch::CACHE_LINE_SIZE - 1)
                & !(arch::CACHE_LINE_SIZE - 1);
            let mut buffer = vec![
                0xcc; // CC int3
                entry_size
            ];

            //
            // Step 2: Initialize global function table entry
            //
            buffer[0..compile_code_template.len()].copy_from_slice(compile_code_template);
            // Step 2.1: Patch template code to pass compiler compiler as first argument
            let start = compile_code_offset_jit;
            let end = start + 8;
            buffer[start..end].copy_from_slice(&(compiler.as_ptr() as u64).to_le_bytes());

            // Step 2.2: Patch template code to pass pass mangager as second argument
            let start = compile_code_offset_pass_manager;
            let end = start + 8;
            buffer[start..end].copy_from_slice(&(pass_manager.as_ptr() as u64).to_le_bytes());

            // Step 2.3: Patch template code to pass symbol ID as third argument
            let start = compile_code_offset_symbol_id;
            let end = start + 8;
            buffer[start..end].copy_from_slice(&symbol.id().raw().to_le_bytes());

            // Step 2.4: Patch template code to jump to compile function
            let start = compile_code_offset_compile;
            let end = start + 8;
            buffer[start..end].copy_from_slice(&(compile.as_ptr() as u64).to_le_bytes());

            buffer
        };

        // Pass callback to generic assembler
        self.assembler
            .initialize_function_pointer_table(functions, callback)
    }

    fn as_elf<Asm>(&self, compiler: &Compiler<A, Asm>, id: SymbolID) -> Option<ELF>
    where
        Asm: Assembler<A>,
        Self: Sized,
    {
        self.assembler.as_elf(compiler, id)
    }
}
