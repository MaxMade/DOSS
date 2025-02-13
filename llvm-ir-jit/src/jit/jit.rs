//! Just-in-Time Compiler Interface

use core::alloc::Layout;
use core::error::Error;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::boxed::Box;
use alloc::collections::btree_map::BTreeMap;
use alloc::fmt;
use alloc::format;
use alloc::string::String;

use crate::arch::arch;
use crate::assembly::function::Function;
use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::debug::gdb::GDBInterface;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::WritableBuffer;
use crate::jit::assembler::Assembler;
use crate::jit::assembler::AssemblerError;
use crate::jit::callbacks::Callbacks;
use crate::jit::gfp::Entry as GFPEntry;
use crate::jit::gfp::State as GFPState;
use crate::jit::relocation::RelocationType;
use crate::jit::relocation::RelocationWidth;
use crate::jit::state::State;
use crate::utils::ticketlock::TicketLock;

/// Errors related to JIT-in-Time compiling.
#[derive(Debug)]
pub enum JITError {
    /// Missing symbol.
    MissingSymbol(String),

    /// Generic assembler-related errors
    AssemblerError(AssemblerError),
}

impl fmt::Display for JITError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JITError::MissingSymbol(symbol) => write!(f, "Missing symbol \"{}\"", symbol),
            JITError::AssemblerError(err) => write!(f, "Assembler Error: {}", err),
        }
    }
}

impl Error for JITError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

struct InternalJIT<'a, CBs: Callbacks, Alloc: Allocator> {
    compiler: Compiler<'a>,

    allocator: Alloc,

    symbols: TicketLock<BTreeMap<SymbolID, NonNull<c_void>>>,

    gfp: TicketLock<BTreeMap<SymbolID, GFPEntry>>,

    global_symbols: TicketLock<BTreeMap<SymbolID, WritableBuffer>>,

    const_global_symbols: TicketLock<BTreeMap<SymbolID, ReadOnlyBuffer>>,

    gdb_interface: TicketLock<GDBInterface>,

    phantom: PhantomData<CBs>,
}

/// Just-in-Time Compiler Interface
pub struct JIT<'a, CBs: Callbacks, Alloc: Allocator>(Box<InternalJIT<'a, CBs, Alloc>>);

impl<'a, CBs: Callbacks, Alloc: Allocator> JIT<'a, CBs, Alloc> {
    /// Create new [`JIT`] instance.
    pub fn new(compiler: Compiler<'a>, allocator: Alloc) -> Result<Self, JITError> {
        Ok(Self(InternalJIT::new(compiler, allocator)?))
    }

    /// Run the `main` function with the specified `args`.
    #[cfg(feature = "std")]
    pub fn run<'c, Iter: Iterator<Item = &'c str> + Clone>(
        &mut self,
        args: Iter,
    ) -> Result<core::ffi::c_int, JITError> {
        use alloc::{string::ToString, vec::Vec};

        //
        // Run main function
        //
        log::info!("Run main function");
        let main = match self.0.compiler.symbols.get_by_identifier("main") {
            Some(symbol) => symbol,
            None => {
                let error = JITError::MissingSymbol("main".to_string());
                log::error!("Unable to invoke compiler: {}", error);
                return Err(error);
            }
        };
        let main_ptr = *self.0.symbols.lock().get(&main.id()).unwrap();
        let main: fn(core::ffi::c_int, *mut c_void) -> core::ffi::c_int =
            unsafe { core::mem::transmute(main_ptr.as_ptr()) };

        // Prepare parameters
        let argc = args.clone().count();
        let num_bytes: usize = args.clone().map(|string| string.as_bytes().len() + 1).sum();
        let mut strings = Vec::new();
        strings.resize(num_bytes, 0u8);
        let mut strings = strings.into_boxed_slice();

        let mut ptrs = Vec::new();
        ptrs.resize(8 * (argc + 1), 0u8);
        let mut ptrs = ptrs.into_boxed_slice();

        let mut offset = 0;
        for (i, string) in args.enumerate() {
            let ptr = unsafe { strings.as_ptr().add(offset) };
            ptrs[i * 8..(i + 1) * 8].copy_from_slice(&(ptr as u64).to_le_bytes());

            strings[offset..offset + string.bytes().len()].copy_from_slice(string.as_bytes());

            offset += string.bytes().len() + 1;
        }
        let argv: *mut c_void = ptrs.as_mut_ptr().cast();

        let result = Ok(main(argc as i32, argv));

        result
    }
}

impl<'a, CBs: Callbacks, Alloc: Allocator> InternalJIT<'a, CBs, Alloc> {
    fn new(compiler: Compiler<'a>, allocator: Alloc) -> Result<Box<Self>, JITError> {
        let mut jit = Box::new(Self {
            compiler,
            allocator,
            symbols: TicketLock::new(BTreeMap::new()),
            gfp: TicketLock::new(BTreeMap::new()),
            global_symbols: TicketLock::new(BTreeMap::new()),
            const_global_symbols: TicketLock::new(BTreeMap::new()),
            gdb_interface: TicketLock::new(GDBInterface::new()),
            phantom: PhantomData
        });

        if let Err(error) = jit.initialize_gfp() {
            log::error!(
                "Unable to initialize global function pointer table (GFP): {}",
                error
            );
            return Err(error);
        };

        if let Err(error) = jit.initialize_symbols() {
            log::error!("Unable to initialize symbols: {}", error);
            return Err(error);
        };

        Ok(jit)
    }

    fn initialize_gfp(&mut self) -> Result<(), JITError> {
        // Add external symbols
        if cfg!(feature = "std") {
            for (identifier, addr) in crate::env::libc::SYMBOLS.iter() {
                if let Some(symbol) = self.compiler.symbols.get_by_identifier(identifier) {
                    self.symbols
                        .get_mut()
                        .insert(symbol.id(), NonNull::new(*addr as *mut c_void).unwrap());
                }
            }
        }

        // Get relevant pointers
        let raw_jit_ptr = self as *const Self;
        let raw_jit_compile_ptr = Self::handler as *const fn(u64, *const Self);

        for symbol in self.compiler.symbols.iter() {
            // Skip every external symbol
            if symbol.external() {
                if !Compiler::is_callable_intrinsic(symbol) {
                    continue;
                }
            }

            // Skip every non-function symbol
            if symbol.ty() != SymbolType::Function {
                continue;
            }

            // Create GFP entry
            //
            // Caution: The address of the `destination` member must not change. Therefore, the
            // newly created `entry` must immediately be added to the `gfp`.
            let entry = GFPEntry::new();
            let previous = self.gfp.get_mut().insert(symbol.id(), entry);
            assert!(previous.is_none());
            let entry = self.gfp.get_mut().get_mut(&symbol.id()).unwrap();

            // Allocate trampoline
            const TRAMPOLINE_SIZE: usize = 140;
            let layout = Layout::from_size_align(
                TRAMPOLINE_SIZE,
                usize::max(symbol.alignment(), arch::FUNCTION_ALIGNMENT),
            )
            .unwrap();
            let mut trampoline = match self.allocator.allocate_executable_buffer(layout) {
                Ok(trampoline) => trampoline,
                Err(error) => {
                    log::error!("Unable to allocate GFP trampoline: {}", error);
                    return Err(JITError::AssemblerError(error));
                }
            };
            let addr = trampoline.get_start();

            let raw_symbol_id = symbol.id().raw();
            // 0000000000000000 <trampoline>:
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
            let code: [u8; TRAMPOLINE_SIZE] = [
                0x49, 0xba, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x41, 0xff, 0x22, 0xf3,
                0x90, 0xeb, 0xf9, 0x48, 0x8d, 0x05, 0xf9, 0xff, 0xff, 0xff, 0x4c, 0x8d, 0x1d, 0xee,
                0xff, 0xff, 0xff, 0xf0, 0x4d, 0x0f, 0xb1, 0x1a, 0x75, 0xe4, 0x55, 0x48, 0x89, 0xe5,
                0x48, 0x83, 0xec, 0x40, 0x4c, 0x89, 0x55, 0xc8, 0x48, 0x89, 0x7d, 0xd0, 0x48, 0x89,
                0x75, 0xd8, 0x48, 0x89, 0x55, 0xe0, 0x48, 0x89, 0x4d, 0xe8, 0x4c, 0x89, 0x45, 0xf0,
                0x4c, 0x89, 0x4d, 0xf8, 0x48, 0xb8, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
                0x48, 0xbf, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x48, 0xbe, 0x88, 0x99,
                0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0xff, 0xd0, 0x48, 0x8b, 0x45, 0xc8, 0x48, 0x8b,
                0x7d, 0xd0, 0x48, 0x8b, 0x75, 0xd8, 0x48, 0x8b, 0x55, 0xe0, 0x48, 0x8b, 0x4d, 0xe8,
                0x4c, 0x8b, 0x45, 0xf0, 0x4c, 0x8b, 0x4d, 0xf8, 0x48, 0x89, 0xec, 0x5d, 0xff, 0x20,
            ];
            let raw_entry_destination_ptr = entry.destination().as_ptr();

            let identifier = format!("{}@gfp", symbol.identifier());
            let gdb = self.gdb_interface.get_mut();
            gdb.register_function(
                identifier.as_str(),
                true,
                trampoline.get_start(),
                trampoline.get_size(),
            );

            // Write code skeletton
            trampoline.set_cursor_position(0);
            trampoline.write_bytes(&code);

            // Relocate entry.Destination (1)
            let offset = 0x02;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_entry_destination_ptr as u64).to_le_bytes());

            // Relocate JIT::complile (2)
            let offset = 0x4c;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_jit_compile_ptr as u64).to_le_bytes());

            // Relocate raw_symbol_id (3)
            let offset = 0x56;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_symbol_id as u64).to_le_bytes());

            // Relocate raw_jit_ptr (4)
            let offset = 0x60;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_jit_ptr as u64).to_le_bytes());

            // Initialize entry.destination (L2)
            let offset = 0x11;
            entry.destination().store(
                trampoline.get_start().as_ptr() as u64 + offset,
                AtomicOrdering::Release,
            );

            let trampoline = self.allocator.promote_executable(trampoline);
            entry.set_trampoline(trampoline);

            self.symbols.get_mut().insert(symbol.id(), addr);
        }

        Ok(())
    }

    fn initialize_symbols(&mut self) -> Result<(), JITError> {
        // Process global variables
        let mut buffers = BTreeMap::new();
        for symbol in self.compiler.symbols.iter() {
            // Skip every external symbol
            if symbol.external() {
                continue;
            }

            // Skip every non-global-variable symbol
            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Step 1.1: Allocate memory
            let size = symbol.size();
            let alignment = symbol.alignment();
            let constant = symbol.constant();
            let layout = Layout::from_size_align(size, alignment).unwrap();
            let addr = match constant {
                true => match self.allocator.allocate_read_only_buffer(layout) {
                    Ok(buffer) => {
                        let addr = buffer.get_start();
                        let prev = buffers.insert(symbol.id(), buffer);
                        assert!(prev.is_none());
                        addr
                    }
                    Err(error) => {
                        log::error!("Unable to allocate buffer for {}: {}", symbol, error);
                        return Err(JITError::AssemblerError(error));
                    }
                },
                false => match self.allocator.allocate_read_write_buffer(layout) {
                    Ok(buffer) => {
                        let addr = buffer.get_start();
                        let prev = buffers.insert(symbol.id(), buffer);
                        assert!(prev.is_none());
                        addr
                    }
                    Err(error) => {
                        log::error!("Unable to allocate buffer for {}: {}", symbol, error);
                        return Err(JITError::AssemblerError(error));
                    }
                },
            };

            self.symbols.get_mut().insert(symbol.id(), addr);
        }
        for symbol in self.compiler.symbols.iter() {
            // Skip every external symbol
            if symbol.external() {
                continue;
            }

            // Skip every non-global-variable symbol
            if symbol.ty() != SymbolType::GlobalVariable {
                continue;
            }

            // Step 1.2: Initialize memory
            let mut state = State::new();
            let global_var = self
                .compiler
                .assembly_gloabl_variables
                .get(&symbol.id())
                .unwrap();
            Assembler::global_variable(&mut state, global_var);

            // Step 1.3: Resolve relocations
            state.try_resolve(|state, relocation| {
                assert!(relocation.get_instruction_offset() == 0);
                assert!(relocation.get_instruction_len() == 0);
                assert!(*relocation.get_width() == RelocationWidth::Quad);

                let offset = relocation.get_offset();
                let addend = i64::try_from(relocation.get_addend()).unwrap();

                let symbol_id = match relocation.get_ty() {
                    RelocationType::Symbol(symbol_id) => symbol_id,
                    RelocationType::Label(_) => {
                        panic!("Unexpected relocation type for initializer of global varible")
                    }
                };

                let mut addr = self.symbols.lock().get(&symbol_id).unwrap().as_ptr() as i64;
                addr += addend;
                let buffer = state.buffer_mut();
                buffer[offset..offset + arch::WORD_SIZE].copy_from_slice(&addr.to_le_bytes());
                true
            });
            if state.relocations().len() != 0 {
                for relocation in state.relocations() {
                    log::error!(
                        "Unresolved relocations for global variable \"{}\": {}",
                        symbol.identifier(),
                        relocation
                    )
                }
                return Err(JITError::AssemblerError(AssemblerError::InvalidRelocation));
            }

            // Step 1.4: Commit changes
            let mut buffer = buffers.remove(&symbol.id()).unwrap();
            assert!(state.buffer_len() == buffer.get_size());
            buffer.set_cursor_position(0);
            buffer.write_bytes(state.buffer());

            if global_var.constant() {
                let buffer = self.allocator.promote_read_only(buffer);
                let previous = self
                    .const_global_symbols
                    .get_mut()
                    .insert(global_var.id(), buffer);
                assert!(previous.is_none());
            } else {
                let previous = self
                    .global_symbols
                    .get_mut()
                    .insert(global_var.id(), buffer);
                assert!(previous.is_none());
            }
        }

        Ok(())
    }

    fn assemble(&self, function: &Function) -> Result<NonNull<c_void>, JITError> {
        let mut state = State::new();

        // Step 1: Assemble function instruction-wise
        Assembler::function(&mut state, function);

        //
        // Step 2: Write interal state to buffer
        //
        let layout =
            Layout::from_size_align(state.get_buffer().len(), arch::FUNCTION_ALIGNMENT).unwrap();

        // Step 2.1: Allocate writable buffer
        let mut fn_buffer = match self.allocator.allocate_executable_buffer(layout) {
            Ok(fn_buffer) => fn_buffer,
            Err(error) => {
                log::error!("Unable to allocate writable buffer: {}", error);
                return Err(JITError::AssemblerError(error));
            }
        };
        let addr = fn_buffer.get_start();

        // Step 2.2: Resolve relocation relocations
        state.try_resolve(|state, relocation| {
            let instruction_offset = relocation.get_instruction_offset();
            let instruction_len = relocation.get_instruction_len();
            let base = unsafe { addr.byte_add(instruction_offset + instruction_len) };
            let addend = relocation.get_addend();

            let offset = relocation.get_instruction_offset() + relocation.get_offset();

            let target = match relocation.get_ty() {
                RelocationType::Symbol(symbol_id) => *self.symbols.lock().get(symbol_id).unwrap(),
                RelocationType::Label(label) => {
                    let offset = state.label(label).unwrap();
                    unsafe { addr.byte_add(offset) }
                }
            };

            let mut value = unsafe { target.offset_from(base) };
            value += addend;
            match relocation.get_width() {
                RelocationWidth::Byte => match i8::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 1]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
                RelocationWidth::HalfWord => match i16::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 2]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
                RelocationWidth::Word => match i32::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 4]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
                RelocationWidth::Quad => match i64::try_from(value) {
                    Ok(value) => {
                        state.buffer_mut()[offset..offset + 8]
                            .copy_from_slice(&value.to_le_bytes());
                    }
                    Err(_) => {
                        let error = AssemblerError::InvalidRelocation;
                        panic!("Invalid width for relocation {}: {}", relocation, error);
                    }
                },
            }

            true
        });

        // Step 2.3: Copy internal buffer to buffer
        fn_buffer.write_bytes(state.get_buffer());

        // Step 2.4: Commit changes
        let fn_buffer = self.allocator.promote_executable(fn_buffer);
        let fn_ptr = fn_buffer.get_start();
        if let Some(old) = self.gfp.cs(|gfp| {
            let entry = gfp.get_mut(&function.symbol().id()).unwrap();
            let old = entry.take_function();
            entry.set_function(fn_buffer);

            old
        }) {
            self.allocator.deallocate_executable_buffer(old)
        }

        Ok(fn_ptr)
    }

    /// Low-level wrapper for [`compile`] routine of [`JIT`].
    ///
    /// # Safety
    /// This function will be directly called from the *global function pointer* table (*GFP*) which
    /// is generated using [`prepare_gfp`](Assembler::prepare_gfp) at runtime.
    ///
    /// The embedded code does not/can not known the restrictions imposed by the Rust's safety
    /// guarantees. Thus, it is the responsibility of the programmer to enforce these, e.g. to ensure
    /// that, there is only valid `id`s are passed
    unsafe extern "C" fn handler(id: u64, jit: *const Self) {
        // Convert raw values to Rust types
        let jit = &*jit;
        let target = SymbolID::from_raw(usize::try_from(id).unwrap());
        let symbol = jit.compiler.symbols.get_by_id(target);

        log::info!("Compiling function \"{}\"", symbol.identifier());

        // Get current metadata of entry
        let metadata = jit.gfp.cs(|gfp| {
            let entry = gfp.get(&target).unwrap();
            entry.metadata()
        });

        let cap_compile = loop {
            match metadata.try_compiling::<CBs>() {
                Ok(cap_compile) => break cap_compile,
                Err(GFPState::Pending) => {
                    core::hint::spin_loop();
                },
                Err(GFPState::CycleDetected) => {
                    todo!();
                },
                Err(GFPState::Finshied) => {
                    return;
                },
            };
        };

        // Run compiler passes
        let state = match jit.compiler.run_passes(target) {
            Ok(state) => state,
            Err(error) => {
                panic!(
                    "Unable to compile function \"{}\": {}",
                    symbol.identifier(),
                    error
                );
            }
        };

        // TODO: Re-use analysis results?

        // Assemble function
        let addr = match jit.assemble(state.assembly_function()) {
            Ok(addr) => addr,
            Err(error) => {
                panic!(
                    "Unable to generate machine code for function \"{}\": {}",
                    symbol.identifier(),
                    error
                );
            }
        };

        // Add symbol
        jit.symbols.cs(|symbols| {
            symbols.insert(target, addr);
        });

        // Make speculative execution happy ;-)
        //
        // For more details, see `8.1.3 Handling Self- and Cross-Modifying Code` of `Intel® 64 and
        // IA-32 Architectures Software Developer’s Manual Volume 3`
        arch::serialize();

        // Signal finished compilation
        metadata.finished_compiling(cap_compile, addr);
    }
}

impl<'a, CBs: Callbacks, Alloc: Allocator> Drop for InternalJIT<'a, CBs, Alloc> {
    fn drop(&mut self) {
        while let Some((_, global_symbol)) = self.global_symbols.get_mut().pop_first() {
            self.allocator.deallocate_writable_buffer(global_symbol);
        }

        while let Some((_, const_global_symbol)) = self.const_global_symbols.get_mut().pop_first() {
            self.allocator
                .deallocate_read_only_buffer(const_global_symbol);
        }

        while let Some((_, mut entry)) = self.gfp.get_mut().pop_first() {
            if let Some(trampoline) = entry.take_trampoline() {
                self.allocator.deallocate_executable_buffer(trampoline);
            }

            if let Some(function) = entry.take_function() {
                self.allocator.deallocate_executable_buffer(function);
            }
        }
    }
}
