//! Specialized Assembler for Userspace.

use core::ffi::c_void;
use core::ptr::NonNull;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::format;
use alloc::rc::Weak;

use crate::assembly::function::Function;
use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::debug::elf::ELF;
use crate::jit::allocator::Allocator;
use crate::jit::assembler::Assembler;
use crate::jit::assembler::AssemblerError;
use crate::jit::assembler::GenericAssembler;
use crate::jit::jit::JIT;

/// Specialized Assembler for Userspace.
pub struct UserspaceAssembler<'a, Alloc: Allocator> {
    jit: Weak<JIT<'a, Alloc, Self>>,
    assembler: GenericAssembler<Alloc>,
}

impl<'a, Alloc: Allocator> Assembler<'a, Alloc> for UserspaceAssembler<'a, Alloc> {
    fn new(jit: Weak<JIT<'a, Alloc, Self>>, allocator: Alloc) -> Self {
        Self {
            jit,
            assembler: GenericAssembler::initialize(allocator),
        }
    }

    fn prepare_gfp(&self) -> Result<(), AssemblerError> {
        let jit = self.jit.upgrade().unwrap();

        self.assembler.add_external_symbols(jit.compiler());

        for symbol in jit.compiler().symbols.iter() {
            if symbol.external() {
                if !Compiler::is_callable_intrinsic(symbol) {
                    continue;
                }
            }

            if symbol.ty() != SymbolType::Function {
                continue;
            }

            let raw_symbol_id = symbol.id().raw();
            let raw_jit_ptr = self.jit.clone().into_raw();
            let raw_jit_compile_ptr =
                JIT::<Alloc, Self>::compile as *const fn(u64, *const JIT<Alloc, Self>);
            let result =
                self.assembler
                    .initialize_function_pointer_table_entry(140, symbol.id(), |entry| {
                        // 0000000000000000 <entry>:
                        //    0:	49 ba 88 99 aa bb cc 	movabs $0xffeeddccbbaa9988,%r10 # entry.destination (1)
                        //    7:	dd ee ff
                        //
                        // 000000000000000a <L0>:
                        //    a:	41 ff 22             	jmp    *(%r10)
                        //
                        // 000000000000000d <L1>:
                        //    d:	f3 90                	pause
                        //    f:	eb f9                	jmp    a <L0>
                        //
                        // 0000000000000011 <L2>:
                        //   11:	48 8d 05 f9 ff ff ff 	lea    -0x7(%rip),%rax          # <L2>
                        //   18:	4c 8d 1d ee ff ff ff 	lea    -0x12(%rip),%r11         # <L1>
                        //   1f:	f0 4d 0f b1 1a       	lock cmpxchg %r11,(%r10)
                        //   24:	75 e4                	jne    a <L0>
                        //   26:	55                   	push   %rbp
                        //   27:	48 89 e5             	mov    %rsp,%rbp
                        //   2a:	48 83 ec 40          	sub    $0x40,%rsp
                        //   2e:	4c 89 55 c8          	mov    %r10,-0x38(%rbp)
                        //   32:	48 89 7d d0          	mov    %rdi,-0x30(%rbp)
                        //   36:	48 89 75 d8          	mov    %rsi,-0x28(%rbp)
                        //   3a:	48 89 55 e0          	mov    %rdx,-0x20(%rbp)
                        //   3e:	48 89 4d e8          	mov    %rcx,-0x18(%rbp)
                        //   42:	4c 89 45 f0          	mov    %r8,-0x10(%rbp)
                        //   46:	4c 89 4d f8          	mov    %r9,-0x8(%rbp)
                        //   4a:	48 b8 88 99 aa bb cc 	movabs $0xffeeddccbbaa9988,%rax # raw_jit_compile_ptr (2)
                        //   51:	dd ee ff
                        //   54:	48 bf 00 11 22 33 44 	movabs $0x7766554433221100,%rdi # raw_symbol_id (3)
                        //   5b:	55 66 77
                        //   5e:	48 be 88 99 aa bb cc 	movabs $0xffeeddccbbaa9988,%rsi # raw_jit_ptr (4)
                        //   65:	dd ee ff
                        //   68:	ff d0                	call   *%rax
                        //   6a:	48 8b 45 c8          	mov    -0x38(%rbp),%rax
                        //   6e:	48 8b 7d d0          	mov    -0x30(%rbp),%rdi
                        //   72:	48 8b 75 d8          	mov    -0x28(%rbp),%rsi
                        //   76:	48 8b 55 e0          	mov    -0x20(%rbp),%rdx
                        //   7a:	48 8b 4d e8          	mov    -0x18(%rbp),%rcx
                        //   7e:	4c 8b 45 f0          	mov    -0x10(%rbp),%r8
                        //   82:	4c 8b 4d f8          	mov    -0x8(%rbp),%r9
                        //   86:	48 89 ec             	mov    %rbp,%rsp
                        //   89:	5d                   	pop    %rbp
                        //   8a:	ff 20                	jmp    *(%rax)
                        let code: [u8; 140] = [
                            0x49, 0xba, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x41, 0xff,
                            0x22, 0xf3, 0x90, 0xeb, 0xf9, 0x48, 0x8d, 0x05, 0xf9, 0xff, 0xff, 0xff,
                            0x4c, 0x8d, 0x1d, 0xee, 0xff, 0xff, 0xff, 0xf0, 0x4d, 0x0f, 0xb1, 0x1a,
                            0x75, 0xe4, 0x55, 0x48, 0x89, 0xe5, 0x48, 0x83, 0xec, 0x40, 0x4c, 0x89,
                            0x55, 0xc8, 0x48, 0x89, 0x7d, 0xd0, 0x48, 0x89, 0x75, 0xd8, 0x48, 0x89,
                            0x55, 0xe0, 0x48, 0x89, 0x4d, 0xe8, 0x4c, 0x89, 0x45, 0xf0, 0x4c, 0x89,
                            0x4d, 0xf8, 0x48, 0xb8, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
                            0x48, 0xbf, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x48, 0xbe,
                            0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0xff, 0xd0, 0x48, 0x8b,
                            0x45, 0xc8, 0x48, 0x8b, 0x7d, 0xd0, 0x48, 0x8b, 0x75, 0xd8, 0x48, 0x8b,
                            0x55, 0xe0, 0x48, 0x8b, 0x4d, 0xe8, 0x4c, 0x8b, 0x45, 0xf0, 0x4c, 0x8b,
                            0x4d, 0xf8, 0x48, 0x89, 0xec, 0x5d, 0xff, 0x20,
                        ];
                        let raw_entry_destination_ptr = entry.destination().as_ptr();

                        let trampoline = entry.take_trampoline().unwrap();
                        let mut buffer = self
                            .assembler
                            .allocator()
                            .demote_from_executable(trampoline);

                        let identifier = format!("{}@gfp", symbol.identifier());
                        jit.gdb(|gdb| {
                            gdb.register_function(
                                identifier.as_str(),
                                true,
                                buffer.get_start(),
                                buffer.get_size(),
                            )
                        });

                        // Write code skeletton
                        buffer.set_cursor_position(0);
                        buffer.write_bytes(&code);

                        // Relocate entry.Destination (1)
                        let offset = 0x02;
                        buffer.set_cursor_position(offset);
                        buffer.write_bytes(&(raw_entry_destination_ptr as u64).to_le_bytes());

                        // Relocate JIT::complile (2)
                        let offset = 0x4c;
                        buffer.set_cursor_position(offset);
                        buffer.write_bytes(&(raw_jit_compile_ptr as u64).to_le_bytes());

                        // Relocate raw_symbol_id (3)
                        let offset = 0x56;
                        buffer.set_cursor_position(offset);
                        buffer.write_bytes(&(raw_symbol_id as u64).to_le_bytes());

                        // Relocate raw_jit_ptr (4)
                        let offset = 0x60;
                        buffer.set_cursor_position(offset);
                        buffer.write_bytes(&(raw_jit_ptr as u64).to_le_bytes());

                        // Initialize entry.destination (L2)
                        let offset = 0x11;
                        entry.destination().store(
                            buffer.get_start().as_ptr() as u64 + offset,
                            AtomicOrdering::Release,
                        );

                        let trampoline = self.assembler.allocator().promote_executable(buffer);
                        entry.set_trampoline(trampoline);
                    });

            if let Err(error) = result {
                log::error!(
                    "Unable to initialize global function pointer table entry: {}",
                    error
                );
                return Err(error);
            }
        }

        Ok(())
    }

    fn prepare_global_variables(&self) -> Result<(), AssemblerError> {
        let jit = self.jit.upgrade().unwrap();
        let compiler = jit.compiler();

        let symbols = compiler
            .symbols
            .iter()
            .filter(|symbol| {
                // Skip every non-global-variable symbol
                if symbol.ty() != SymbolType::GlobalVariable {
                    return false;
                }

                // Skip every external symbol
                if symbol.external() {
                    return false;
                }

                true
            })
            .map(|symbol| symbol.id());

        if let Err(error) = self
            .assembler
            .initialize_global_variables(symbols.clone(), compiler)
        {
            log::error!("Unable to initialize global variables: {}", error);
            return Err(error);
        }

        for symbol_id in symbols {
            let symbol = compiler.symbols.get_by_id(symbol_id);
            let addr = self.get_address(symbol_id);

            jit.gdb(|gdb| {
                gdb.register_function(symbol.identifier(), symbol.global(), addr, symbol.size())
            });
        }

        Ok(())
    }

    fn assemble_function(
        &self,
        function: &Function,
    ) -> Result<(NonNull<c_void>, usize), AssemblerError> {
        match self.assembler.assemble_function(function) {
            Ok((addr, size)) => {
                let jit = self.jit.upgrade().unwrap();
                jit.gdb(|gdb| {
                    gdb.register_function(function.identifier(), function.global(), addr, size)
                });
                Ok((addr, size))
            }
            Err(error) => {
                log::error!("Unable to assemble function: {}", error);
                Err(error)
            }
        }
    }

    fn get_address(&self, symbol_id: SymbolID) -> NonNull<c_void> {
        self.assembler.get_address(symbol_id)
    }

    fn as_elf(&self, _: SymbolID) -> Option<ELF> {
        todo!();
    }
}
