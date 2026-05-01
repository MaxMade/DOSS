//! Just-in-Time Compiler Interface

use core::alloc::Layout;
use core::borrow::Borrow;
use core::error::Error;
#[cfg(feature = "std")]
use core::ffi::c_int;
use core::ffi::c_void;
use core::sync::atomic::Ordering as AtomicOrdering;

#[cfg(feature = "std")]
use core::ffi::c_char;
#[cfg(feature = "std")]
use core::ffi::CStr;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::collections::VecDeque;
use alloc::fmt;
use alloc::format;
use alloc::slice;
use alloc::string::String;

#[cfg(feature = "std")]
use libc::c_ulong;
#[cfg(feature = "std")]
use llvm_ir_parser::parser::bit_reader::BitReader;
#[cfg(feature = "std")]
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

use crate::arch::arch;
use crate::assembler::assembler::Assembler;
use crate::assembler::assembler::AssemblerError;
use crate::assembler::relocation::RelocationType;
use crate::assembler::relocation::RelocationWidth;
use crate::assembler::state::State;
use crate::assembly::function::Function;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::compiler::symbol::Symbols;
use crate::debug::gdb::GDBInterface;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::WritableBuffer;
use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::Epoch;
use crate::jit::callbacks::TID;
use crate::jit::gfp::Entry as GFPEntry;
use crate::jit::gfp::State as GFPState;
use crate::jit::interpreter::interpreter::interpret;
use crate::jit::ticketlock::RWTicketLock;
use crate::jit::ticketlock::TicketLock;
use crate::utils::adaptive_counter::AdaptiverCounter;
use crate::utils::addr::Address;
use crate::utils::bump_allocator::BumpAllocatorFactory;

use crate::jit::interpreter::interpreter::INTERPRETER_REQUESTS;

#[cfg(feature = "std")]
use crate::compiler::compiler::CompilerConfiguration;
#[cfg(feature = "std")]
use crate::lowered::function::Function as LoweredFunction;
#[cfg(feature = "std")]
use crate::passes::pass::Pass;
#[cfg(feature = "std")]
use crate::passes::transformations::code_generation::CodeGenerationPass;
#[cfg(feature = "std")]
use crate::passes::transformations::lowering::LoweringPass;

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

/// Saved register state by GFP table.
#[derive(Debug)]
pub struct JITRegisterState<'a>(&'a mut [u64]);

impl<'a> JITRegisterState<'a> {
    /// Get `RAX` register.
    pub fn rax(&self) -> &u64 {
        &self.0[0]
    }

    /// Get `RAX` register.
    pub fn rax_mut(&mut self) -> &mut u64 {
        &mut self.0[0]
    }

    /// Get `RDI` register.
    pub fn rdi(&self) -> &u64 {
        &self.0[1]
    }

    /// Get `RDI` register.
    pub fn rdi_mut(&mut self) -> &mut u64 {
        &mut self.0[1]
    }

    /// Get `RSI` register.
    pub fn rsi(&self) -> &u64 {
        &self.0[2]
    }

    /// Get `RSI` register.
    pub fn rsi_mut(&mut self) -> &mut u64 {
        &mut self.0[2]
    }

    /// Get `RDX` register.
    pub fn rdx(&self) -> &u64 {
        &self.0[3]
    }

    /// Get `RDX` register.
    pub fn rdx_mut(&mut self) -> &mut u64 {
        &mut self.0[3]
    }

    /// Get `RCX` register.
    pub fn rcx(&self) -> &u64 {
        &self.0[4]
    }

    /// Get `RCX` register.
    pub fn rcx_mut(&mut self) -> &mut u64 {
        &mut self.0[4]
    }

    /// Get `R8` register.
    pub fn r8(&self) -> &u64 {
        &self.0[5]
    }

    /// Get `R8` register.
    pub fn r8_mut(&mut self) -> &mut u64 {
        &mut self.0[5]
    }

    /// Get `R9` register.
    pub fn r9(&self) -> &u64 {
        &self.0[6]
    }

    /// Get `R9` register.
    pub fn r9_mut(&mut self) -> &mut u64 {
        &mut self.0[6]
    }
}

/// Just-in-Time Variant of [`Compiler`].
pub struct JIT<CBs: Callbacks, Alloc: Allocator> {
    /// Underlying compiler
    compiler: Compiler,

    /// `Buffer` [`Allocator`]
    allocator: Alloc,

    /// JIT-specific symbols (e.g., instrumentation results)
    symbols: RWTicketLock<Symbols, CBs>,

    /// Global Symbol Table
    symbol_table: RWTicketLock<BTreeMap<SymbolID, Address<c_void>>, CBs>,

    /// Interpreter stack
    stacks: TicketLock<BTreeMap<TID, BumpAllocatorFactory<CBs>>, CBs>,

    // `Global Function Pointer` table
    gfp: RWTicketLock<BTreeMap<SymbolID, GFPEntry>, CBs>,

    // Outstanding `ExecutableBuffer` to be reclaimed which may be still referenced
    reclaim: TicketLock<VecDeque<(Epoch, ExecutableBuffer)>, CBs>,

    /// `Buffer` for Global Sybmols
    global_symbols: TicketLock<BTreeMap<SymbolID, WritableBuffer>, CBs>,

    /// `Buffer` for Constant Global Sybmols
    const_global_symbols: TicketLock<BTreeMap<SymbolID, ReadOnlyBuffer>, CBs>,

    // `Global Function Pointer` table
    live_patches: RWTicketLock<BTreeMap<SymbolID, BTreeSet<LoweredFunction>>, CBs>,

    /// Logical Counter of daemon
    daemon_counter: AdaptiverCounter<1, 60>,

    /// GDB Interface
    gdb_interface: TicketLock<GDBInterface, CBs>,
}

impl<CBs: Callbacks, Alloc: Allocator> JIT<CBs, Alloc> {
    const GFP_TRAMPOLINE_ENTRY_OFFSET: u64 = 0x0d;

    #[cfg(feature = "std")]
    fn initialize_gfp(&mut self) -> Result<(), JITError> {
        // Add external symbols
        if cfg!(feature = "std") {
            for (identifier, addr) in crate::env::libc::SYMBOLS.iter() {
                match self.compiler.symbols.get_by_identifier(identifier) {
                    Some(symbol) => {
                        self.symbol_table.get_mut().insert(symbol.id(), *addr);
                    }
                    None => {
                        use alloc::string::ToString;

                        use crate::compiler::symbol::TemporarySymbol;

                        let tmp_symbol = TemporarySymbol::create(
                            SymbolType::Function,
                            identifier.to_string(),
                            16,
                            0,
                            false,
                        );
                        let symbol = self.symbols.get_mut().promote_temporary(tmp_symbol);
                        self.symbol_table.get_mut().insert(symbol.id(), *addr);
                    }
                }
            }

            if let Some(symbol) = self
                .compiler
                .symbols
                .get_by_identifier("__jit_enable_spectrev1_mitigation")
            {
                let ptr = __jit_enable_spectrev1_mitigation as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            }

            if let Some(symbol) = self.compiler.symbols.get_by_identifier("__jit_trace") {
                let ptr = __jit_trace as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            }

            if let Some(symbol) = self.compiler.symbols.get_by_identifier("__jit_optimize") {
                let ptr = __jit_optimize as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            }

            if let Some(symbol) = self.compiler.symbols.get_by_identifier("__jit_deoptimize") {
                let ptr = __jit_deoptimize as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            } else {
                use alloc::string::ToString;

                use crate::compiler::symbol::TemporarySymbol;

                let tmp_symbol = TemporarySymbol::create(
                    SymbolType::Function,
                    "__jit_deoptimize".to_string(),
                    16,
                    0,
                    false,
                );
                let symbol = self.symbols.get_mut().promote_temporary(tmp_symbol);
                let ptr = __jit_deoptimize as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            }

            if let Some(symbol) = self.compiler.symbols.get_by_identifier("__jit_recompile") {
                let ptr = __jit_recompile as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            } else {
                use alloc::string::ToString;

                use crate::compiler::symbol::TemporarySymbol;

                let tmp_symbol = TemporarySymbol::create(
                    SymbolType::Function,
                    "__jit_recompile".to_string(),
                    16,
                    0,
                    false,
                );
                let symbol = self.symbols.get_mut().promote_temporary(tmp_symbol);
                let ptr = __jit_recompile as *const c_void;
                self.symbol_table
                    .get_mut()
                    .insert(symbol.id(), Address::new(ptr));
            }
        }

        // Get relevant pointers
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
            const TRAMPOLINE_SIZE: usize = 0x80;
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
            // 0000000000000000 <entry>:
            //    0:	49 ba 88 99 aa bb cc 	movabs $0xffeeddccbbaa9988,%r10 // entry.destination (1)
            //    7:	dd ee ff
            //    a:	41 ff 22             	jmp    *(%r10)
            //
            // 000000000000000d <L0>:
            //    d:	55                   	push   %rbp
            //    e:	48 89 e5             	mov    %rsp,%rbp
            //   11:	48 83 ec 40          	sub    $0x40,%rsp
            //   15:	48 89 45 c8          	mov    %rax,-0x38(%rbp)
            //   19:	48 89 7d d0          	mov    %rdi,-0x30(%rbp)
            //   1d:	48 89 75 d8          	mov    %rsi,-0x28(%rbp)
            //   21:	48 89 55 e0          	mov    %rdx,-0x20(%rbp)
            //   25:	48 89 4d e8          	mov    %rcx,-0x18(%rbp)
            //   29:	4c 89 45 f0          	mov    %r8,-0x10(%rbp)
            //   2d:	4c 89 4d f8          	mov    %r9,-0x8(%rbp)
            //   31:	48 b8 88 99 aa bb cc 	movabs $0xffeeddccbbaa9988,%rax // entry.destination (1)
            //   38:	dd ee ff
            //   3b:	48 bf 00 11 22 33 44 	movabs $0x7766554433221100,%rdi // raw_symbol_id (3)
            //   42:	55 66 77
            //   45:	48 8d 75 c8          	lea    -0x38(%rbp),%rsi
            //   49:	48 8d 55 10          	lea    0x10(%rbp),%rdx
            //   4d:	ff d0                	call   *%rax
            //   4f:	48 85 c0             	test   %rax,%rax
            //   52:	48 8b 45 c8          	mov    -0x38(%rbp),%rax
            //   56:	48 8b 7d d0          	mov    -0x30(%rbp),%rdi
            //   5a:	48 8b 75 d8          	mov    -0x28(%rbp),%rsi
            //   5e:	48 8b 55 e0          	mov    -0x20(%rbp),%rdx
            //   62:	48 8b 4d e8          	mov    -0x18(%rbp),%rcx
            //   66:	4c 8b 45 f0          	mov    -0x10(%rbp),%r8
            //   6a:	4c 8b 4d f8          	mov    -0x8(%rbp),%r9
            //   6e:	48 89 ec             	mov    %rbp,%rsp
            //   71:	5d                   	pop    %rbp
            //   72:	74 8c                	je     0 <entry>
            //   74:	c3                   	ret
            let code: [u8; TRAMPOLINE_SIZE] = [
                0x49, 0xba, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x41, 0xff, 0x22, 0x55,
                0x48, 0x89, 0xe5, 0x48, 0x83, 0xec, 0x40, 0x48, 0x89, 0x45, 0xc8, 0x48, 0x89, 0x7d,
                0xd0, 0x48, 0x89, 0x75, 0xd8, 0x48, 0x89, 0x55, 0xe0, 0x48, 0x89, 0x4d, 0xe8, 0x4c,
                0x89, 0x45, 0xf0, 0x4c, 0x89, 0x4d, 0xf8, 0x48, 0xb8, 0x88, 0x99, 0xaa, 0xbb, 0xcc,
                0xdd, 0xee, 0xff, 0x48, 0xbf, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x48,
                0x8d, 0x75, 0xc8, 0x48, 0x8d, 0x55, 0x10, 0xff, 0xd0, 0x48, 0x85, 0xc0, 0x48, 0x8b,
                0x45, 0xc8, 0x48, 0x8b, 0x7d, 0xd0, 0x48, 0x8b, 0x75, 0xd8, 0x48, 0x8b, 0x55, 0xe0,
                0x48, 0x8b, 0x4d, 0xe8, 0x4c, 0x8b, 0x45, 0xf0, 0x4c, 0x8b, 0x4d, 0xf8, 0x48, 0x89,
                0xec, 0x5d, 0x74, 0x8c, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
                0xcc, 0xcc,
            ];
            let raw_entry_destination_ptr = entry.destination().as_ptr();

            // Write code skeletton
            trampoline.set_cursor_position(0);
            trampoline.write_bytes(&code);

            // Relocate entry.Destination (1)
            let offset = 0x02;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_entry_destination_ptr as u64).to_le_bytes());

            // Relocate JIT::complile (2)
            let offset = 0x33;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_jit_compile_ptr as u64).to_le_bytes());

            // Relocate raw_symbol_id (3)
            let offset = 0x3d;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_symbol_id as u64).to_le_bytes());

            // Initialize entry.destination (L2)
            entry.destination().store(
                trampoline.get_start().as_ptr() as u64 + Self::GFP_TRAMPOLINE_ENTRY_OFFSET,
                AtomicOrdering::Release,
            );

            log::trace!("{}: {:p} (Trampoline)", symbol, trampoline.get_start());

            let trampoline = self.allocator.promote_executable(trampoline);

            let identifier = format!("{}@gfp", symbol.identifier());
            let gdb = self.gdb_interface.get_mut();
            gdb.register_function(
                identifier.as_str(),
                true,
                trampoline.get_start(),
                trampoline.get_size(),
            );

            entry.set_trampoline(trampoline);

            self.symbol_table.get_mut().insert(symbol.id(), addr.into());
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

            self.symbol_table.get_mut().insert(symbol.id(), addr.into());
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
                    RelocationType::External(_) => todo!(),
                };

                let mut addr = self
                    .symbol_table
                    .get_mut()
                    .get(&symbol_id)
                    .unwrap()
                    .as_ptr() as i64;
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

            log::trace!("{}: {:?}", symbol, buffer.get_start());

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

    /// Perform callback for each live patch
    pub fn for_each_live_patch<F: FnMut(&LoweredFunction)>(&self, symbol_id: SymbolID, f: F) {
        let mut f = f;
        self.live_patches.cs_shared(|live_patches| {
            if let Some(live_patches) = live_patches.get(&symbol_id) {
                for live_patch in live_patches {
                    f(live_patch);
                }
            }
        });
    }

    fn assemble(&self, function: &Function) -> Result<ExecutableBuffer, JITError> {
        let mut state = State::new();

        // Step 1: Assemble function instruction-wise
        Assembler::function(&mut state, function);

        //
        // Step 2: Write interal state to buffer
        //
        let layout =
            Layout::from_size_align(state.get_buffer().len(), arch::FUNCTION_ALIGNMENT).unwrap();

        // Step 2.1: Allocate writable buffer
        let mut buffer = match self.allocator.allocate_executable_buffer(layout) {
            Ok(fn_buffer) => fn_buffer,
            Err(error) => {
                log::error!("Unable to allocate writable buffer: {}", error);
                return Err(JITError::AssemblerError(error));
            }
        };
        let addr: Address<c_void> = buffer.get_start().into();

        // Step 2.2: Resolve relocation relocations
        state.try_resolve(|state, relocation| {
            let instruction_offset = relocation.get_instruction_offset();
            let instruction_len = relocation.get_instruction_len();
            let base = addr.byte_add(instruction_offset + instruction_len);
            let addend = relocation.get_addend();

            let offset = relocation.get_instruction_offset() + relocation.get_offset();

            let (target, external) = match relocation.get_ty() {
                RelocationType::Symbol(symbol_id) => (
                    *self.symbol_table.lock_shared().get(symbol_id).unwrap(),
                    false,
                ),

                RelocationType::External(symbol_id) => (
                    *self.symbol_table.lock_shared().get(symbol_id).unwrap(),
                    true,
                ),
                RelocationType::Label(label) => {
                    let offset = state.label(label).unwrap();
                    (addr.byte_add(offset), false)
                }
            };

            let mut value = match relocation.get_ty() {
                RelocationType::Symbol(_) | RelocationType::Label(_) => {
                    target.byte_offset_from(base)
                }
                RelocationType::External(_) => target.as_ptr() as isize,
            };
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
                RelocationWidth::Quad if external => {
                    let value = value as u64;
                    state.buffer_mut()[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
                }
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
        buffer.write_bytes(state.get_buffer());

        // Step 2.4: Commit changes
        let buffer = self.allocator.promote_executable(buffer);

        Ok(buffer)
    }

    /// Try to get [`Symbol`] for identifier
    pub fn symbol_by_identifier(&self, identifier: &str) -> Option<Symbol> {
        if let Some(symbol) = self.compiler.symbols.get_by_identifier(identifier) {
            return Some(symbol);
        }

        if let Some(symbol) = self
            .symbols
            .cs_shared(|symbols| symbols.get_by_identifier(identifier))
        {
            return Some(symbol);
        }

        None
    }

    /// Try to lookup [`Address`] for identifier.
    pub fn address(&self, identifier: &str) -> Option<Address<c_void>> {
        if let Some(symbol) = self.compiler.symbols.get_by_identifier(identifier) {
            let address = self
                .symbol_table
                .cs_shared(|symbol_table| symbol_table.get(&symbol.id()).cloned());

            return address;
        }

        if let Some(symbol) = self
            .symbols
            .cs_shared(|symbols| symbols.get_by_identifier(identifier))
        {
            let address = self
                .symbol_table
                .cs_shared(|symbol_table| symbol_table.get(&symbol.id()).cloned());

            return address;
        }

        None
    }

    /// Try to lookup [`Symbol`] by instruction pointer.
    pub fn symbol_by_ip(&self, ip: *const c_void) -> Option<Symbol> {
        let symbol = self.gfp.cs_shared(|gfp| {
            let mut closest_match: (Option<SymbolID>, Option<*const c_void>) = (None, None);
            for (symbol, entry) in gfp.iter() {
                let function = match entry.get_function() {
                    Some(function) => function,
                    None => continue,
                };
                let start_address = function.get_start().as_ptr();

                // Ignore all non-matching addresses
                if start_address > ip as _ {
                    continue;
                }

                match closest_match {
                    (Some(_), Some(closest_start_address)) => {
                        let offset = unsafe { ip.byte_offset_from_unsigned(start_address) };
                        let closest_offset =
                            unsafe { ip.byte_offset_from_unsigned(closest_start_address) };

                        if offset < closest_offset {
                            closest_match = (Some(*symbol), Some(start_address));
                        }
                    }
                    (None, None) => {
                        closest_match = (Some(*symbol), Some(start_address));
                    }
                    _ => panic!(),
                }
            }

            closest_match.0
        });

        match symbol {
            Some(symbol) => Some(self.compiler.symbols.get_by_id(symbol)),
            None => None,
        }
    }

    /// Try to lookup [`Symbol`] by instruction pointer.
    pub fn symbol_by_addr(&self, addr: *const c_void) -> Option<Symbol> {
        let mut closest_match: (Option<&Symbol>, Option<*const c_void>) = (None, None);
        for symbol in self.compiler.symbols.iter() {
            let start_addr = match self
                .symbol_table
                .cs_shared(|symbol_table| symbol_table.get(&symbol.id()).cloned())
            {
                Some(start_addr) => start_addr.as_ptr(),
                None => continue,
            };

            // Ignore all non-matching addresses
            if start_addr > addr as _ {
                continue;
            }

            match closest_match {
                (Some(_), Some(closest_start_address)) => {
                    let offset = unsafe { addr.byte_offset_from_unsigned(start_addr) };
                    let closest_offset =
                        unsafe { addr.byte_offset_from_unsigned(closest_start_address) };

                    if offset < closest_offset {
                        closest_match = (Some(symbol), Some(start_addr));
                    }
                }
                (None, None) => {
                    closest_match = (Some(symbol), Some(start_addr));
                }
                _ => panic!(),
            }
        }

        match closest_match {
            (Some(symbol), Some(start_addr))
                if (start_addr as usize) <= (addr as usize)
                    && (addr as usize) < (start_addr as usize + symbol.size()) =>
            {
                Some(symbol.clone())
            }
            _ => None,
        }
    }

    /// Get underlying [`Compiler`] instance.
    pub fn compiler(&self) -> &Compiler {
        &self.compiler
    }

    /// Execute clousure `f` with [`BumpAllocatorFactory`].
    pub fn stack_with<R, F: FnOnce(&BumpAllocatorFactory<CBs>) -> R>(&self, f: F) -> R {
        self.stacks.cs(|stacks| {
            let tid = CBs::get_tid();
            let stack = match stacks.get(&tid) {
                Some(stack) => stack,
                None => {
                    let layout = Layout::from_size_align(16 * 4096, 16).unwrap();
                    let memory = unsafe { alloc::alloc::alloc(layout) };
                    if memory.is_null() {
                        panic!("Unable to allocate interpreter stacks");
                    }

                    let mut stack = BumpAllocatorFactory::new();
                    stack.initialize(memory.cast(), layout.size());

                    stacks.insert(tid, stack);
                    stacks.get(&tid).unwrap()
                }
            };

            f(stack)
        })
    }

    /// Read value of `symbol`
    pub fn read<ID: Borrow<SymbolID>>(&self, symbol: &ID) -> Option<&[u8]> {
        if let Some(address) = self
            .symbol_table
            .cs_shared(|symbol_table| symbol_table.get(symbol.borrow()).cloned())
        {
            let ptr = address.as_ptr();

            // Search temporary symbols
            if let Some(size) =
                self.symbols
                    .cs_shared(|symbols| match symbols.try_get_by_id(*symbol.borrow()) {
                        Some(symbol) => Some(symbol.size()),
                        None => None,
                    })
            {
                let slice: &[u8] = unsafe { slice::from_raw_parts(ptr.cast(), size) };
                return Some(slice);
            }

            // Search for regular symbols
            if let Some(symbol) = self.compiler.symbols.try_get_by_id(*symbol.borrow()) {
                let size = symbol.size();
                let slice: &[u8] = unsafe { slice::from_raw_parts(ptr.cast(), size) };
                return Some(slice);
            }
        }

        None
    }

    /// Try to reclaim stale `ExecutableBuffer`
    #[cfg(feature = "std")]
    pub fn reclaim(&self) {
        let min_epoch = CBs::oldest_epoch();

        self.reclaim.cs(|buffers| {
            assert!(buffers
                .iter()
                .is_sorted_by(|(epoch_a, _), (epoch_b, _)| epoch_a <= epoch_b));
            while let Some((epoch, _)) = buffers.front() {
                if *epoch >= min_epoch {
                    let (_, buffer) = buffers.pop_front().unwrap();
                    JIT.allocator.deallocate_executable_buffer(buffer);
                    continue;
                }

                break;
            }
        });
    }

    /// Compile [`Symbol`] from non-resource constrained enviroment
    pub fn compile(&self, symbol: &Symbol) {
        let blocked = CBs::mask_preemption(true);

        // Get request GFP entry
        let request = self.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&symbol.id()).unwrap();
            entry.try_compiling::<CBs>()
        });
        CBs::mask_preemption(blocked);

        let cap_compile = match request {
            Ok(cap_compile) => cap_compile,
            _ => return,
        };

        log::info!(
            "Compiling function \"{}\" (TID: {:#x})",
            symbol.identifier(),
            CBs::get_tid()
        );

        // Get (or create) compiler state from GFP
        let blocked = CBs::mask_preemption(true);
        let state = self.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&symbol.id()).unwrap();
            entry.take_compiler_state()
        });
        CBs::mask_preemption(blocked);
        let mut state = state.unwrap_or(CompilerState::new());

        // Run compiler passes
        state.set_jit_enabled(true);
        if let Err(error) = self.compiler.run_passes(symbol.id(), &mut state) {
            panic!(
                "Unable to compile function \"{}\": {}",
                symbol.identifier(),
                error
            );
        };

        // Assemble function
        let buffer = match self.assemble(state.assembly_function()) {
            Ok(addr) => addr,
            Err(error) => {
                panic!(
                    "Unable to generate machine code for function \"{}\": {}",
                    symbol.identifier(),
                    error
                );
            }
        };

        // Save analysis results
        self.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&symbol.id()).unwrap();
            entry.set_compiler_state(state);
        });

        // Signal finished compilation
        if let Some(old_buffer) = self.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&symbol.id()).unwrap();
            entry.finished_compiling(cap_compile, buffer)
        }) {
            Epoch::advance();
            self.reclaim
                .cs(|buffers| buffers.push_back((Epoch::current(), old_buffer)));
        }
    }

    /// Trigger recompilation of symbol
    pub fn recompile(&self, symbol: Symbol) {
        log::debug!("Re-compiling {} ({})", symbol, symbol.id());

        self.gfp.cs_exclusive(|gfp| {
            if let Some(entry) = gfp.get_mut(&symbol.id()) {
                entry.reset_state(Self::GFP_TRAMPOLINE_ENTRY_OFFSET as _);
            }
        });
    }

    #[cfg(feature = "std")]
    extern "C" fn daemon() {
        use core::sync::atomic::AtomicBool;

        // Check for updated analysis results
        static SUCCESS: AtomicBool = AtomicBool::new(true);
        if JIT
            .daemon_counter
            .tick(SUCCESS.load(AtomicOrdering::Relaxed))
        {
            use alloc::vec::Vec;

            log::info!("Checking analysis results");

            let mut optimisable_symbols = Vec::with_capacity(64);
            let optimisable = JIT.gfp.cs_shared(|gfp| {
                for (symbol, entry) in gfp.iter() {
                    if JIT.compiler.pass_manager.optimisable(
                        *symbol,
                        &JIT.compiler,
                        entry.get_compiler_state(),
                    ) {
                        optimisable_symbols.push(*symbol);
                    }
                }

                !optimisable_symbols.is_empty()
            });

            for symbol in optimisable_symbols.iter() {
                log::info!("Potential optimisation for {}", symbol);
            }

            if optimisable {
                JIT.gfp.cs_exclusive(|gfp| {
                    for symbol in optimisable_symbols.iter() {
                        if let Some(entry) = gfp.get_mut(symbol) {
                            #[cfg(feature = "std")]
                            {
                                use crate::jit::user_callbacks::UserspaceCallbacks;
                                use crate::jit::user_allocator::DefaultUserspaceAllocator;

                                entry.reset_state(JIT::<UserspaceCallbacks, DefaultUserspaceAllocator>::GFP_TRAMPOLINE_ENTRY_OFFSET as _);
                            }
                        }
                    }
                });
            }

            SUCCESS.store(optimisable, AtomicOrdering::Relaxed);
        }

        // Process outstanding requests
        while let Some(symbol_id) = INTERPRETER_REQUESTS.pop() {
            let target = unsafe { SymbolID::from_raw(symbol_id) };
            let symbol = JIT.compiler.symbols.get_by_id(target);
            JIT.compile(&symbol);
        }
    }

    /// Dump [`GFPState`] of each [`GFPEntry`].
    pub fn dump_gfp<F: Fn(&str, GFPState)>(&self, f: F) {
        self.gfp.cs_shared(|gfp| {
            for (symbol_id, entry) in gfp.iter() {
                let symbol = self.compiler().symbols.get_by_id(*symbol_id);
                f(symbol.identifier(), entry.state());
            }
        });
    }

    /// Low-level wrapper for [`compile`] routine of [`JIT`].
    ///
    /// Returns `0` upon sucessfull compilation; in case of interpretation, returns `-1`.
    ///
    /// # Safety
    /// This function will be directly called from the *global function pointer* table (*GFP*) which
    /// is generated using [`prepare_gfp`](Assembler::prepare_gfp) at runtime.
    ///
    /// The embedded code does not/can not known the restrictions imposed by the Rust's safety
    /// guarantees. Thus, it is the responsibility of the programmer to enforce these, e.g. to ensure
    /// that, there is only valid `id`s are passed
    #[cfg(feature = "std")]
    unsafe extern "C" fn handler(
        id: u64,
        reg_state: *mut c_void,
        param_save_space: *mut c_void,
    ) -> isize {
        // Convert raw values to Rust types
        let target = SymbolID::from_raw(usize::try_from(id).unwrap());
        let mut reg_state = JITRegisterState(slice::from_raw_parts_mut(reg_state as *mut u64, 7));

        let blocked = CBs::mask_preemption(true);

        let symbol = JIT.compiler.symbols.get_by_id(target);

        if JIT.compiler.is_interpreter_only_enabled() {
            // Run in interpreter only mode
            CBs::mask_preemption(blocked);
            interpret(&symbol, &JIT, &mut reg_state, param_save_space);
            return -1;
        }

        // Get request GFP entry
        let (request, state) = JIT.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&target).unwrap();
            match blocked {
                true => {
                    log::info!(
                        "Interpreting function \"{}\" (TID: {:#x})",
                        symbol.identifier(),
                        CBs::get_tid()
                    );
                    entry.request_compiling();
                    let request = None;
                    let state = entry.take_compiler_state();
                    (request, state)
                }
                false => {
                    let request = Some(entry.try_compiling::<CBs>());
                    let state = entry.take_compiler_state();
                    (request, state)
                }
            }
        });
        CBs::mask_preemption(blocked);

        let request = match request {
            // Symbol should be compiled
            Some(request) => request,
            // Symbol should be interpreted
            None => {
                interpret(&symbol, &JIT, &mut reg_state, param_save_space);
                return -1;
            }
        };

        let cap_compile = match request {
            Ok(cap_compile) => cap_compile,
            Err((GFPState::Pending, handle)) => {
                while handle.poll() != GFPState::Finshied {
                    core::hint::spin_loop();
                }

                return 0;
            }
            Err((GFPState::Finshied, _)) => {
                return 0;
            }
            Err((GFPState::CycleDetected, _)) => {
                todo!(
                    "Resolve cycle around {} (TID: {:#x})",
                    symbol.identifier(),
                    CBs::get_tid()
                );
            }
            Err((GFPState::Unused, _)) => {
                panic!();
            }
        };

        log::info!(
            "Compiling function \"{}\" (TID: {:#x})",
            symbol.identifier(),
            CBs::get_tid()
        );

        // Get (or create) compiler state from GFP
        let mut state = state.unwrap_or(CompilerState::new());

        // Run compiler passes
        state.set_jit_enabled(true);
        if let Err(error) = JIT.compiler.run_passes(target, &mut state) {
            panic!(
                "Unable to compile function \"{}\": {}",
                symbol.identifier(),
                error
            );
        };

        // Assemble function
        let buffer = match JIT.assemble(state.assembly_function()) {
            Ok(addr) => addr,
            Err(error) => {
                panic!(
                    "Unable to generate machine code for function \"{}\": {}",
                    symbol.identifier(),
                    error
                );
            }
        };

        // Save analysis results
        JIT.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&target).unwrap();
            entry.set_compiler_state(state);
        });

        // Signal finished compilation
        if let Some(old_buffer) = JIT.gfp.cs_exclusive(|gfp| {
            let entry = gfp.get_mut(&target).unwrap();
            entry.finished_compiling(cap_compile, buffer)
        }) {
            Epoch::advance();
            JIT.reclaim
                .cs(|buffers| buffers.push_back((Epoch::current(), old_buffer)));
        }

        // Make speculative execution happy ;-
        //
        // For more details, see `8.1.3 Handling Self- and Cross-Modifying Code` of `Intel® 64 and
        // IA-32 Architectures Software Developer’s Manual Volume 3`
        arch::serialize();

        return 0;
    }
}

impl<CBs: Callbacks, Alloc: Allocator> Drop for JIT<CBs, Alloc> {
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

/// Userspace implementation of [`struct@JIT`].
#[cfg(feature = "std")]
pub mod userspace {
    use core::slice;

    use alloc::string::ToString;
    use alloc::vec;
    use alloc::vec::Vec;

    use llvm_ir_parser::bitcode::bitcode::Bitcode;

    use super::*;
    use crate::compiler::compiler::CompilerConfiguration;
    use crate::jit::user_allocator::DefaultUserspaceAllocator;
    use crate::jit::user_callbacks::UserspaceCallbacks;
    use crate::utils::adaptive_counter::Strategy as CounterStrategy;
    use crate::utils::bump_allocator::BumpAllocatorFactory;
    use crate::utils::initcell::InitCell;

    type UserspaceJIT = JIT<UserspaceCallbacks, DefaultUserspaceAllocator>;

    /// Global [`static@JIT`] instance.
    pub static JIT: InitCell<UserspaceJIT> = InitCell::new();

    fn run<'c, S: AsRef<str>>(
        jit: &UserspaceJIT,
        args: &[S],
    ) -> Result<core::ffi::c_int, JITError> {
        let main = match jit.compiler.symbols.get_by_identifier("main") {
            Some(symbol) => symbol,
            None => {
                let error = JITError::MissingSymbol("main".to_string());
                log::error!("Unable to invoke compiler: {}", error);
                return Err(error);
            }
        };
        let main_ptr = *jit.symbol_table.lock_shared().get(&main.id()).unwrap();
        let main: fn(core::ffi::c_int, *mut c_void) -> core::ffi::c_int =
            unsafe { core::mem::transmute(main_ptr.as_ptr()) };

        // Prepare parameters
        let mut arguments = vec![0u8; arch::WORD_SIZE * (args.len() + 1)];
        for (i, argument) in args.iter().enumerate() {
            let offset = arguments.len() as u64;

            // Copy argument
            arguments.extend_from_slice(argument.as_ref().as_bytes());
            arguments.push(0x00);

            // Save offset within arguments
            let argv_i = &mut arguments[i * arch::WORD_SIZE..(i + 1) * arch::WORD_SIZE];
            argv_i.copy_from_slice(&offset.to_le_bytes());
        }

        // Get underlying memory
        let (ptr, len, cap) = arguments.into_raw_parts();
        let addr = ptr as u64;
        let arguments = unsafe { slice::from_raw_parts_mut(ptr, len) };
        for i in 0..args.len() {
            let argv_i = &mut arguments[i * arch::WORD_SIZE..(i + 1) * arch::WORD_SIZE];
            let offset = u64::from_le_bytes(argv_i.try_into().unwrap());
            argv_i.copy_from_slice(&(addr + offset).to_le_bytes());
        }

        // Create DOSS backround thread
        #[cfg(feature = "std")]
        {
            UserspaceCallbacks::create_thread(UserspaceJIT::daemon);
        }

        let argc = args.len() as i32;
        let argv = ptr as *mut c_void;
        let result = Ok(main(argc as i32, argv));

        unsafe { drop(Vec::from_raw_parts(ptr, len, cap)) };

        result
    }

    /// Execute the `main` function with the specified `args`.
    pub fn execute<'c, S: AsRef<str>>(
        bitcode: Bitcode,
        args: &[S],
        compiler_config: &CompilerConfiguration,
    ) -> Result<core::ffi::c_int, JITError> {
        //
        // Initialize JIT compiler
        //
        let allocator = DefaultUserspaceAllocator::new().expect("Unable to initialize allocator");
        let compiler = Compiler::new(bitcode, compiler_config);
        unsafe {
            JIT.initialize_from_fn(|jit| {
                let jit = jit.write(JIT {
                    compiler,
                    allocator,
                    symbols: RWTicketLock::new(Symbols::new()),
                    symbol_table: RWTicketLock::new(BTreeMap::new()),
                    stacks: TicketLock::new(BTreeMap::new()),
                    reclaim: TicketLock::new(VecDeque::new()),
                    gfp: RWTicketLock::new(BTreeMap::new()),
                    global_symbols: TicketLock::new(BTreeMap::new()),
                    const_global_symbols: TicketLock::new(BTreeMap::new()),
                    gdb_interface: TicketLock::new(GDBInterface::new()),
                    daemon_counter: AdaptiverCounter::new(CounterStrategy::Factor(2)),
                    live_patches: RWTicketLock::new(BTreeMap::new()),
                });

                if let Err(error) = jit.initialize_gfp() {
                    panic!(
                        "Unable to initialize global function pointer table (GFP): {}",
                        error
                    );
                };

                if let Err(error) = jit.initialize_symbols() {
                    panic!("Unable to initialize symbols: {}", error);
                };

                for tid in UserspaceCallbacks::tid_range() {
                    let layout = Layout::from_size_align(16 * 4096, 16).unwrap();
                    let memory = alloc::alloc::alloc(layout);
                    if memory.is_null() {
                        panic!("Unable to allocate interpreter stacks");
                    }

                    let mut stack = BumpAllocatorFactory::new();
                    stack.initialize(memory.cast(), layout.size());

                    jit.stacks.cs(|stacks| stacks.insert(tid, stack));
                }
            })
        };

        //
        // Run main function
        //
        log::info!("Run main function");
        run(&JIT, args)
    }
}

#[cfg(feature = "std")]
pub use userspace::JIT;

#[cfg(feature = "std")]
/// Enable/disable [`SpectreV1MitigationPass`](crate::passes::transformations::spectrev1_mitigation::SpectreV1MitigationPass).
#[unsafe(no_mangle)]
pub extern "C" fn __jit_enable_spectrev1_mitigation(enabled: bool) -> bool {
    JIT.compiler().set_spectrev1_mitigation_enabled(enabled)
}

#[cfg(feature = "std")]
/// Recompile the complete bitcode.
#[unsafe(no_mangle)]
pub extern "C" fn __jit_recompile() {
    JIT.gfp.cs_exclusive(|gfp| {
        for (_, entry) in gfp.iter_mut() {
            #[cfg(feature = "std")]
            {
                use crate::jit::user_callbacks::UserspaceCallbacks;
                use crate::jit::user_allocator::DefaultUserspaceAllocator;

                entry.reset_state(JIT::<UserspaceCallbacks, DefaultUserspaceAllocator>::GFP_TRAMPOLINE_ENTRY_OFFSET as _);
            }
        }
    });
}

unsafe extern "C" {
    /// Trigger recompilation to optimize calling function.
    pub fn __jit_optimize();

    /// Trigger recompilation to deoptimize calling function.
    ///
    /// # Stat
    pub fn __jit_deoptimize();
}

#[cfg(feature = "std")]
/// Helper to trigger recompilation to optimize calling function
#[unsafe(no_mangle)]
pub extern "C" fn __jit_optimize_helper(ip: *const c_void) {
    if let Some(symbol) = JIT.symbol_by_ip(ip) {
        JIT.recompile(symbol);
    }
}

#[cfg(feature = "std")]
/// Helper to trigger recompilation to deoptimize calling function
#[unsafe(no_mangle)]
pub extern "C" fn __jit_deoptimize_helper(ip: *const c_void) -> *const c_void {
    let symbol = match JIT.symbol_by_ip(ip) {
        Some(symbol) => symbol,
        None => {
            panic!("Unable to deoptimize unknown symbol at {:p}", ip);
        }
    };

    todo!(
        "Implement recompilation for de-optimisation target function at {}",
        symbol
    );
}

#[cfg(feature = "std")]
/// Trace target function by identifier by inlining tracing function
#[unsafe(no_mangle)]
pub extern "C" fn __jit_trace(
    identifier: *const c_char,
    bitcode: *const c_void,
    bitcode_size: c_ulong,
) -> c_int {
    let identifier = match unsafe { CStr::from_ptr(identifier).to_str() } {
        Ok(identifier) => identifier,
        Err(error) => {
            log::error!("Invalid tracing target: {}", error);
            return -1;
        }
    };
    log::info!("Live-patch \"{}\" for tracing", identifier);
    let target = match JIT.compiler.symbols.get_by_identifier(identifier) {
        Some(symbol) => symbol,
        None => {
            log::error!("Unable to find target for tracing: \"{}\"", identifier);
            return -1;
        }
    };

    // Parse bitcode
    let bitcode: &[u8] = unsafe { core::slice::from_raw_parts(bitcode.cast(), bitcode_size as _) };
    let bitreader = BitReader::new(&bitcode[..]);
    let mut bitcode_reader = BitcodeReader::new(bitreader, true);
    let bitcode = match bitcode_reader.parse() {
        Ok(bitcode) => bitcode,
        Err(error) => {
            log::error!("Unable to create module from bitcode reader: {}", error);
            return -1;
        }
    };

    // Initialise symbol map
    let mut symbols = Symbols::new();
    for symbol in JIT.compiler.symbols.iter() {
        symbols.promote_temporary(symbol.clone().downgrade());
    }
    JIT.symbols.cs_shared(|jit_symbols| {
        for symbol in jit_symbols.iter() {
            symbols.promote_temporary(symbol.clone().downgrade());
        }
    });
    for global_var in bitcode.global_variables.iter().cloned() {
        symbols.register_global_variable(global_var);
    }
    for function in bitcode.functions.iter().cloned() {
        symbols.register_function(function);
    }

    // Create compiler configuration
    let mut compiler_config = CompilerConfiguration::default();
    compiler_config.spectrev1_mitigation = JIT.compiler.is_spectrev1_mitigation_enabled();
    let mut compiler = Compiler::new(bitcode, &compiler_config);
    compiler.symbols = symbols;

    // Process Global Variables
    for llvm_global_var in compiler.bitcode.global_variables.iter().cloned() {
        let symbol = compiler
            .symbols
            .get_by_identifier(&llvm_global_var.identifier)
            .unwrap();

        // Skip all non-relevant entries
        if !symbol.identifier().starts_with("__live_patching_") {
            continue;
        }

        log::debug!("Process global variable \"{}\"", symbol.identifier());

        // Lower global variable
        let lir_global_var = LoweringPass::lower_global_variable(&compiler, llvm_global_var);

        // Assemble global variable
        let asm_global_var =
            CodeGenerationPass::assemble_global_variable(&compiler, lir_global_var);

        // Prepare assembler state
        let mut state = State::new();
        Assembler::global_variable(&mut state, &asm_global_var);

        // TODO: Resolve relocation(s)?

        // Allocate buffer
        let layout = Layout::from_size_align(symbol.size(), symbol.alignment()).unwrap();
        let buffer = match symbol.constant() {
            true => JIT.allocator.allocate_read_only_buffer(layout),
            false => JIT.allocator.allocate_read_write_buffer(layout),
        };
        let mut buffer = match buffer {
            Ok(buffer) => buffer,
            Err(error) => {
                log::error!("Unable to allocate buffer for global variable: {}", error);
                return -1;
            }
        };

        // Commit changes
        buffer.set_cursor_position(0);
        buffer.write_bytes(state.buffer());

        JIT.symbols
            .cs_exclusive(|symbols| symbols.promote_temporary(symbol.clone().downgrade()));

        JIT.symbol_table.cs_exclusive(|symbol_table| {
            symbol_table.insert(symbol.id(), Address::new(buffer.get_start().as_ptr()));
        });

        match symbol.constant() {
            true => {
                let buffer = JIT.allocator.promote_read_only(buffer);
                let previous = JIT
                    .const_global_symbols
                    .cs(|symbols| symbols.insert(symbol.id(), buffer));
                assert!(previous.is_none());
            }
            false => {
                let previous = JIT
                    .global_symbols
                    .cs(|symbols| symbols.insert(symbol.id(), buffer));
                assert!(previous.is_none());
            }
        };
    }
    // Process Functions
    for llvm_function in compiler.bitcode.functions.iter().cloned() {
        let symbol = compiler
            .symbols
            .get_by_identifier(&llvm_function.identifier)
            .unwrap();

        // Skip all non-relevant entries
        if !symbol.identifier().starts_with("__live_patching_") {
            continue;
        }

        log::debug!("Process function \"{}\"", symbol.identifier());

        // Lower function
        let lowering_pass = LoweringPass::new();
        let mut compiler_state = CompilerState::new();
        if let Err(error) =
            LoweringPass::run_pass(&lowering_pass, symbol.id(), &compiler, &mut compiler_state)
        {
            log::error!("Unable to lower function: {}", error);
            return -1;
        }

        // Commit changes
        JIT.symbols
            .cs_exclusive(|symbols| symbols.promote_temporary(symbol.clone().downgrade()));

        JIT.live_patches.cs_exclusive(|live_patches| {
            match live_patches.get_mut(&symbol.id()) {
                Some(live_patches) => {
                    live_patches.insert(compiler_state.take_lowered_function());
                }
                None => {
                    let mut initial = BTreeSet::new();
                    initial.insert(compiler_state.take_lowered_function());
                    live_patches.insert(target.id(), initial);
                }
            };
        })
    }

    // Trigger Recompilation
    JIT.recompile(target);

    return 0;
}

/// List of export [`struct@JIT`] symbols.
pub const JIT_SYMBOLS: [&'static str; 4] = [
    "__jit_enable_spectrev1_mitigation",
    "__jit_optimize",
    "__jit_deoptimize",
    "__jit_trace",
];
