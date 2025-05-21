//! Just-in-Time Compiler Interface

use core::alloc::Layout;
use core::error::Error;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::collections::btree_map::BTreeMap;
use alloc::fmt;
use alloc::format;
use alloc::slice;
use alloc::string::String;

use crate::arch::arch;
use crate::assembly::function::Function;
use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::debug::gdb::GDBInterface;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::WritableBuffer;
use crate::jit::assembler::Assembler;
use crate::jit::assembler::AssemblerError;
use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::TID;
use crate::jit::gfp::Entry as GFPEntry;
use crate::jit::gfp::State as GFPState;
use crate::jit::interpreter::interpreter::interpret;
use crate::jit::interpreter::interpreter::INTERPRETER_REQUESTS;
use crate::jit::relocation::RelocationType;
use crate::jit::relocation::RelocationWidth;
use crate::jit::state::State;
use crate::utils::addr::Address;
use crate::utils::bump_allocator::BumpAllocatorFactory;
use crate::utils::ticketlock::TicketLock;

#[cfg(any(feature = "precompile-all", feature = "precompile-init"))]
use alloc::collections::btree_set::BTreeSet;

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
    compiler: Compiler,

    allocator: Alloc,

    stacks: BTreeMap<TID, BumpAllocatorFactory<CBs>>,

    symbols: TicketLock<BTreeMap<SymbolID, Address<c_void>>>,

    #[cfg(feature = "precompile-all")]
    mem_symbols: TicketLock<BTreeMap<SymbolID, bool>>,
    #[cfg(feature = "precompile-all")]
    preemption_symbols: TicketLock<BTreeMap<SymbolID, bool>>,
    #[cfg(feature = "precompile-all")]
    indirect_function_symbols: TicketLock<BTreeSet<SymbolID>>,

    #[cfg(feature = "precompile-init")]
    init_symbols: TicketLock<BTreeSet<SymbolID>>,

    gfp: TicketLock<BTreeMap<SymbolID, GFPEntry>>,

    global_symbols: TicketLock<BTreeMap<SymbolID, WritableBuffer>>,

    const_global_symbols: TicketLock<BTreeMap<SymbolID, ReadOnlyBuffer>>,

    gdb_interface: TicketLock<GDBInterface>,

    phantom: PhantomData<CBs>,
}

impl<CBs: Callbacks, Alloc: Allocator> JIT<CBs, Alloc> {
    fn initialize_gfp(&mut self) -> Result<(), JITError> {
        // Add external symbols
        if cfg!(feature = "std") {
            for (identifier, addr) in crate::env::libc::SYMBOLS.iter() {
                if let Some(symbol) = self.compiler.symbols.get_by_identifier(identifier) {
                    self.symbols.get_mut().insert(symbol.id(), *addr);
                }
            }
        }

        if cfg!(feature = "freestanding") {
            for (identifier, addr) in crate::env::bitcode::SYMBOLS.iter() {
                if let Some(symbol) = self.compiler.symbols.get_by_identifier(identifier) {
                    self.symbols.get_mut().insert(symbol.id(), *addr);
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
            //   45:	48 be 88 99 aa bb cc 	movabs $0xffeeddccbbaa9988,%rsi // raw_jit_ptr (4)
            //   4c:	dd ee ff
            //   4f:	48 8d 55 c8          	lea    -0x38(%rbp),%rdx
            //   53:	48 8d 4d 10          	lea    0x10(%rbp),%rcx
            //   57:	ff d0                	call   *%rax
            //   59:	48 85 c0             	test   %rax,%rax
            //   5c:	48 8b 45 c8          	mov    -0x38(%rbp),%rax
            //   60:	48 8b 7d d0          	mov    -0x30(%rbp),%rdi
            //   64:	48 8b 75 d8          	mov    -0x28(%rbp),%rsi
            //   68:	48 8b 55 e0          	mov    -0x20(%rbp),%rdx
            //   6c:	48 8b 4d e8          	mov    -0x18(%rbp),%rcx
            //   70:	4c 8b 45 f0          	mov    -0x10(%rbp),%r8
            //   74:	4c 8b 4d f8          	mov    -0x8(%rbp),%r9
            //   78:	48 89 ec             	mov    %rbp,%rsp
            //   7b:	5d                   	pop    %rbp
            //   7c:	74 82                	je     0 <entry>
            //   7e:	c3                   	ret
            let code: [u8; TRAMPOLINE_SIZE] = [
                0x49, 0xba, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x41, 0xff, 0x22, 0x55,
                0x48, 0x89, 0xe5, 0x48, 0x83, 0xec, 0x40, 0x48, 0x89, 0x45, 0xc8, 0x48, 0x89, 0x7d,
                0xd0, 0x48, 0x89, 0x75, 0xd8, 0x48, 0x89, 0x55, 0xe0, 0x48, 0x89, 0x4d, 0xe8, 0x4c,
                0x89, 0x45, 0xf0, 0x4c, 0x89, 0x4d, 0xf8, 0x48, 0xb8, 0x88, 0x99, 0xaa, 0xbb, 0xcc,
                0xdd, 0xee, 0xff, 0x48, 0xbf, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x48,
                0xbe, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x48, 0x8d, 0x55, 0xc8, 0x48,
                0x8d, 0x4d, 0x10, 0xff, 0xd0, 0x48, 0x85, 0xc0, 0x48, 0x8b, 0x45, 0xc8, 0x48, 0x8b,
                0x7d, 0xd0, 0x48, 0x8b, 0x75, 0xd8, 0x48, 0x8b, 0x55, 0xe0, 0x48, 0x8b, 0x4d, 0xe8,
                0x4c, 0x8b, 0x45, 0xf0, 0x4c, 0x8b, 0x4d, 0xf8, 0x48, 0x89, 0xec, 0x5d, 0x74, 0x82,
                0xc3, 0xcc,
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
            let offset = 0x33;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_jit_compile_ptr as u64).to_le_bytes());

            // Relocate raw_symbol_id (3)
            let offset = 0x3d;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_symbol_id as u64).to_le_bytes());

            // Relocate raw_jit_ptr (4)
            let offset = 0x47;
            trampoline.set_cursor_position(offset);
            trampoline.write_bytes(&(raw_jit_ptr as u64).to_le_bytes());

            // Initialize entry.destination (L2)
            let offset = 0x0d;
            entry.destination().store(
                trampoline.get_start().as_ptr() as u64 + offset,
                AtomicOrdering::Release,
            );

            let trampoline = self.allocator.promote_executable(trampoline);
            entry.set_trampoline(trampoline);

            self.symbols.get_mut().insert(symbol.id(), addr.into());
        }

        if cfg!(feature = "freestanding") {
            crate::env::bitcode::initialize(self);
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

            self.symbols.get_mut().insert(symbol.id(), addr.into());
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

                let mut addr = self.symbols.get_mut().get(&symbol_id).unwrap().as_ptr() as i64;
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

    #[cfg(feature = "precompile-all")]
    fn initialize_mem_symbols(&mut self) {
        if let Some(symbol) = self.compiler.symbols.get_by_identifier("doss_malloc") {
            self.compiler.for_each_reachable_function_symbol_id(
                symbol.id(),
                |symbol_id, indirect| {
                    log::trace!(
                        "Found memory symbol \"{}\" (indirect reachable from doss_malloc: {})",
                        self.compiler.symbols.get_by_id(symbol_id),
                        indirect
                    );

                    let mem_symbol = self.mem_symbols.get_mut();
                    match mem_symbol.get_mut(&symbol_id) {
                        Some(state) => {
                            *state &= indirect;
                        }
                        None => {
                            mem_symbol.insert(symbol_id, indirect);
                        }
                    };
                },
                |symbol_id, indirect| {
                    if !indirect {
                        return false;
                    }

                    !self
                        .indirect_function_symbols
                        .get_mut()
                        .contains(&symbol_id)
                },
            );
        };

        if let Some(symbol) = self.compiler.symbols.get_by_identifier("doss_free") {
            self.compiler.for_each_reachable_function_symbol_id(
                symbol.id(),
                |symbol_id, indirect| {
                    log::trace!(
                        "Found memory symbol \"{}\" (indirect reachable from doss_free: {})",
                        self.compiler.symbols.get_by_id(symbol_id),
                        indirect
                    );

                    let mem_symbol = self.mem_symbols.get_mut();
                    match mem_symbol.get_mut(&symbol_id) {
                        Some(state) => {
                            *state &= indirect;
                        }
                        None => {
                            mem_symbol.insert(symbol_id, indirect);
                        }
                    };
                },
                |symbol_id, indirect| {
                    if !indirect {
                        return false;
                    }

                    !self
                        .indirect_function_symbols
                        .get_mut()
                        .contains(&symbol_id)
                },
            );
        };
    }

    #[cfg(feature = "precompile-all")]
    fn initialize_premption_symbols(&mut self) {
        for function in self.compiler.bitcode.functions.iter() {
            let section = match &function.section {
                Some(section) => section,
                _ => continue,
            };

            if section.as_ref().name != ".preemption.text" {
                continue;
            }

            if let Some(symbol) = self
                .compiler
                .symbols
                .get_by_identifier(function.identifier.as_str())
            {
                self.compiler.for_each_reachable_function_symbol_id(
                    symbol.id(),
                    |symbol_id, indirect| {
                        log::trace!(
                            "Found preemption symbol \"{}\" (indirect reachable from {}: {})",
                            self.compiler.symbols.get_by_id(symbol_id),
                            symbol.identifier(),
                            indirect
                        );

                        let preemption_symbol = self.preemption_symbols.get_mut();
                        match preemption_symbol.get_mut(&symbol_id) {
                            Some(state) => {
                                *state &= indirect;
                            }
                            None => {
                                preemption_symbol.insert(symbol_id, indirect);
                            }
                        };
                    },
                    |symbol_id, indirect| {
                        if !indirect {
                            return false;
                        }

                        !self
                            .indirect_function_symbols
                            .get_mut()
                            .contains(&symbol_id)
                    },
                );
            };
        }
    }

    #[cfg(feature = "precompile-all")]
    fn initialize_indirect_fn_symbols(&mut self) {
        use alloc::vec::Vec;
        use llvm_ir_parser::bitcode::constant::Constant as LLVMConstant;
        use llvm_ir_parser::bitcode::instructions::instruction::Instruction as LLVMInstruction;
        use llvm_ir_parser::bitcode::operand::Operand as LLVMOperand;

        for global_var in self.compiler.bitcode.global_variables.iter() {
            let mut working_list = Vec::new();
            match &global_var.initializer {
                Some(initializer) => working_list.push(initializer.clone()),
                None => continue,
            };

            let mut functions = Vec::new();
            while let Some(operand) = working_list.pop() {
                match operand {
                    LLVMOperand::Constant(constant) => {
                        match &*constant {
                            LLVMConstant::Null { .. } => { /* Nothing to do here! */ }
                            LLVMConstant::Undef { .. } => { /* Nothing to do here! */ }
                            LLVMConstant::Poison { .. } => { /* Nothing to do here! */ }
                            LLVMConstant::Integer { .. } => { /* Nothing to do here! */ }
                            LLVMConstant::Float { .. } => { /* Nothing to do here! */ }
                            LLVMConstant::Aggregate { values, .. } => {
                                working_list.extend(values.iter().cloned());
                            }
                            LLVMConstant::String { .. } => { /* Nothing to do here! */ }
                            LLVMConstant::CeBinop { .. } => todo!(),
                            LLVMConstant::CeCast { .. } => todo!(),
                            LLVMConstant::CeGep { .. } => todo!(),
                            LLVMConstant::CeInboundsGep { src_operand, .. } => {
                                working_list.push(src_operand.clone());
                            }
                            LLVMConstant::Data { values, .. } => {
                                working_list.extend(values.iter().cloned());
                            }
                            LLVMConstant::Inlineasm { .. } => { /* Nothing to do here! */ }
                        }
                    }
                    LLVMOperand::Function(function) => functions.push(function.upgrade().unwrap()),
                    LLVMOperand::GlobalVariable(_) => { /* Nothing to do here! */ }
                    LLVMOperand::LocalVariable(_) => { /* Nothing to do here! */ }
                    LLVMOperand::Metadata(_) => { /* Nothing to do here! */ }
                }
            }

            for function in functions {
                let symbol = self
                    .compiler
                    .symbols
                    .get_by_identifier(&function.identifier)
                    .unwrap();

                if symbol.external() {
                    continue;
                }

                self.indirect_function_symbols.get_mut().insert(symbol.id());
            }
        }

        for function in self.compiler.bitcode.functions.iter() {
            for instruction in function.instructions.iter() {
                let store = match &**instruction {
                    LLVMInstruction::Store(store) => store,
                    _ => continue,
                };

                let function = match &store.src_operand {
                    LLVMOperand::Function(weak_reference) => weak_reference.upgrade().unwrap(),
                    _ => continue,
                };

                let symbol = self
                    .compiler
                    .symbols
                    .get_by_identifier(&function.identifier)
                    .unwrap();

                if symbol.external() {
                    continue;
                }

                self.indirect_function_symbols.get_mut().insert(symbol.id());
            }
        }
    }

    #[cfg(feature = "precompile-init")]
    fn initialize_init_symbols(&mut self, init: &str) {
        if let Some(symbol) = self.compiler.symbols.get_by_identifier(init) {
            self.compiler.for_each_reachable_function_symbol_id(
                symbol.id(),
                |symbol_id, indirect| {
                    if !indirect {
                        log::trace!(
                            "Found init symbol \"{}\"",
                            self.compiler.symbols.get_by_id(symbol_id),
                        );

                        self.init_symbols.get_mut().insert(symbol_id);
                    }
                },
                |_, indirect| indirect,
            );
        };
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

            let target = match relocation.get_ty() {
                RelocationType::Symbol(symbol_id) => *self.symbols.lock().get(symbol_id).unwrap(),
                RelocationType::Label(label) => {
                    let offset = state.label(label).unwrap();
                    addr.byte_add(offset)
                }
            };

            let mut value = target.byte_offset_from(base);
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
        buffer.write_bytes(state.get_buffer());

        // Step 2.4: Commit changes
        let buffer = self.allocator.promote_executable(buffer);

        Ok(buffer)
    }

    /// Try to lookup [`Address`] for identifier.
    pub fn address(&self, identifier: &str) -> Option<Address<c_void>> {
        let symbol = self.compiler.symbols.get_by_identifier(identifier)?;

        let blocked = CBs::mask_preemption(true);
        let address = self
            .symbols
            .cs(|symbols| symbols.get(&symbol.id()).cloned());
        CBs::mask_preemption(blocked);

        address
    }

    /// Get underlying [`Compiler`] instance.
    pub fn compiler(&self) -> &Compiler {
        &self.compiler
    }

    /// Get associated [`BumpAllocatorFactory`].
    pub fn stack(&self) -> &BumpAllocatorFactory<CBs> {
        self.stacks.get(&CBs::get_tid()).unwrap()
    }

    #[cfg(feature = "freestanding")]
    extern "C" fn daemon() {
        while let Some(symbol_id) = INTERPRETER_REQUESTS.pop() {
            let target = unsafe { SymbolID::from_raw(symbol_id) };

            let blocked = CBs::mask_preemption(true);

            let symbol = JIT.compiler.symbols.get_by_id(target);

            // Get request GFP entry
            let request = JIT.gfp.cs(|gfp| {
                let entry = gfp.get_mut(&target).unwrap();
                entry.try_compiling::<CBs>()
            });
            CBs::mask_preemption(blocked);

            let cap_compile = match request {
                Ok(cap_compile) => cap_compile,
                _ => continue,
            };

            log::info!(
                "Compiling requested function \"{}\" (TID: {:#x})",
                symbol.identifier(),
                CBs::get_tid()
            );

            // Run compiler passes
            let state = match JIT.compiler.run_passes(target) {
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

            // Add symbol
            JIT.symbols.cs(|symbols| {
                symbols.insert(target, buffer.get_start().into());
            });

            // Signal finished compilation
            if let Some(old_buffer) = JIT.gfp.cs(|gfp| {
                let entry = gfp.get_mut(&target).unwrap();
                entry.finished_compiling(cap_compile, buffer)
            }) {
                JIT.allocator.deallocate_executable_buffer(old_buffer);
            }
        }
    }

    /// Dump [`GFPState`] of each [`GFPEntry`].
    fn dump_gfp<F: Fn(&str, GFPState)>(&self, f: F) {
        let blocked = CBs::mask_preemption(true);
        for (symbol_id, entry) in self.gfp.lock().iter() {
            let symbol = self.compiler().symbols.get_by_id(*symbol_id);
            f(symbol.identifier(), entry.state());
        }
        CBs::mask_preemption(blocked);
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
    unsafe extern "C" fn handler(
        id: u64,
        jit: *const Self,
        reg_state: *mut c_void,
        param_save_space: *mut c_void,
    ) -> isize {
        // Convert raw values to Rust types
        let jit = &*jit;
        let target = SymbolID::from_raw(usize::try_from(id).unwrap());
        let mut reg_state = JITRegisterState(slice::from_raw_parts_mut(reg_state as *mut u64, 7));

        let blocked = CBs::mask_preemption(true);

        let symbol = jit.compiler.symbols.get_by_id(target);

        if cfg!(feature = "interpreter-only") {
            // Run in interpreter only mode
            CBs::mask_preemption(blocked);
            interpret(&symbol, jit, &mut reg_state, param_save_space);
            return -1;
        }

        // Get request GFP entry
        let request = jit.gfp.cs(|gfp| {
            let entry = gfp.get_mut(&target).unwrap();
            match blocked {
                true => {
                    log::info!(
                        "Interpreting function \"{}\" (TID: {:#x})",
                        symbol.identifier(),
                        CBs::get_tid()
                    );
                    entry.request_compiling();
                    None
                }
                false => Some(entry.try_compiling::<CBs>()),
            }
        });
        CBs::mask_preemption(blocked);

        let request = match request {
            // Symbol should be compiled
            Some(request) => request,
            // Symbol should be interpreted
            None => {
                interpret(&symbol, jit, &mut reg_state, param_save_space);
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
        let buffer = match jit.assemble(state.assembly_function()) {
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
            symbols.insert(target, buffer.get_start().into());
        });

        // Signal finished compilation
        if let Some(old_buffer) = jit.gfp.cs(|gfp| {
            let entry = gfp.get_mut(&target).unwrap();
            entry.finished_compiling(cap_compile, buffer)
        }) {
            jit.allocator.deallocate_executable_buffer(old_buffer);
        }

        // Make speculative execution happy ;-)
        //
        // For more details, see `8.1.3 Handling Self- and Cross-Modifying Code` of `Intel® 64 and
        // IA-32 Architectures Software Developer’s Manual Volume 3`
        arch::serialize();

        return 0;
    }

    /// Prepare **GFP** for alternative version of functions.
    pub fn alternative(&self) {
        let masked = CBs::mask_preemption(true);

        self.gfp.cs(|gfp| {
            for (_, entry) in gfp.iter_mut() {
                entry.alterantive();
                entry.reset_state(0xd);
            }
        });

        CBs::mask_preemption(masked);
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

            if let Some(function) = entry.take_alternative() {
                self.allocator.deallocate_executable_buffer(function);
            }
        }
    }
}

/// Userspace implementation of [`JIT`].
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
    use crate::utils::bump_allocator::BumpAllocatorFactory;
    use crate::utils::initcell::InitCell;

    type UserspaceJIT = JIT<UserspaceCallbacks, DefaultUserspaceAllocator>;

    /// Global [`JIT`] instance.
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
        let main_ptr = *jit.symbols.lock().get(&main.id()).unwrap();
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
                    stacks: BTreeMap::new(),
                    symbols: TicketLock::new(BTreeMap::new()),
                    #[cfg(feature = "precompile-all")]
                    mem_symbols: TicketLock::new(BTreeMap::new()),
                    #[cfg(feature = "precompile-all")]
                    preemption_symbols: TicketLock::new(BTreeMap::new()),
                    #[cfg(feature = "precompile-all")]
                    indirect_function_symbols: TicketLock::new(BTreeSet::new()),
                    #[cfg(feature = "precompile-init")]
                    init_symbols: TicketLock::new(BTreeSet::new()),
                    gfp: TicketLock::new(BTreeMap::new()),
                    global_symbols: TicketLock::new(BTreeMap::new()),
                    const_global_symbols: TicketLock::new(BTreeMap::new()),
                    gdb_interface: TicketLock::new(GDBInterface::new()),
                    phantom: PhantomData,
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

                    jit.stacks.insert(tid, stack);
                }
            })
        };

        //
        // Run main function
        //
        log::info!("Run main function");
        run(&JIT, args)
    }

    #[cfg(test)]
    /// Execute the `main` function with the specified `args` in `cfg(test)` setup.
    pub fn test_execute<'c, S: AsRef<str>>(
        bitcode: Bitcode,
        args: &[S],
    ) -> Result<core::ffi::c_int, JITError> {
        //
        // Initialize JIT compiler
        //
        let allocator = DefaultUserspaceAllocator::new().expect("Unable to initialize allocator");
        let compiler_configuration = CompilerConfiguration::default();
        let compiler = Compiler::new(bitcode, &compiler_configuration);

        let mut jit = UserspaceJIT {
            compiler,
            allocator,
            stacks: BTreeMap::new(),
            symbols: TicketLock::new(BTreeMap::new()),
            gfp: TicketLock::new(BTreeMap::new()),
            global_symbols: TicketLock::new(BTreeMap::new()),
            const_global_symbols: TicketLock::new(BTreeMap::new()),
            gdb_interface: TicketLock::new(GDBInterface::new()),
            phantom: PhantomData,
        };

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
            let memory = unsafe { alloc::alloc::alloc(layout) };
            if memory.is_null() {
                panic!("Unable to allocate interpreter stacks");
            }

            let mut stack = BumpAllocatorFactory::new();
            stack.initialize(memory.cast(), layout.size());

            jit.stacks.insert(tid, stack);
        }

        //
        // Run main function
        //
        log::info!("Run main function");
        run(&jit, args)
    }
}

#[cfg(feature = "std")]
pub use userspace::JIT;

/// Freestanding implementation of [`struct@JIT`].
#[cfg(feature = "freestanding")]
pub mod freestanding {
    use core::ffi::CStr;

    use llvm_ir_parser::parser::bit_reader::BitReader;
    use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

    use super::*;

    use crate::compiler::compiler::CompilerConfiguration;
    use crate::env::bitcode::bitcode;
    use crate::freestanding::global_allocator::HEAP;
    use crate::freestanding::logger::FREESTANDING_LOGGER;
    use crate::jit::freestanding_allocator::FreestandingAllocator;
    use crate::jit::freestanding_callbacks::FreestandingCallbacks;

    use crate::utils::initcell::InitCell;

    type FreestandingJIT = JIT<FreestandingCallbacks, FreestandingAllocator<FreestandingCallbacks>>;

    /// Global interpreter stacks
    pub static JIT: InitCell<FreestandingJIT> = InitCell::new();

    /// Initialize [`struct@JIT`] compiler and try to run function specified by `identifier`.
    ///
    /// # Panics
    #[no_mangle]
    pub fn jit_compile(identifier: *const i8) {
        //
        // Step 1: Initialize allocators
        //
        let (global_allocator_mem, global_allocator_size) =
            unsafe { FreestandingCallbacks::initial_pool() };

        // Step 1.1: Initialize global allocator
        HEAP.initialize(
            global_allocator_mem.try_into().unwrap(),
            global_allocator_size,
        );

        // Step 1.1: Initialize buffer allocator
        let allocator: FreestandingAllocator<FreestandingCallbacks> = FreestandingAllocator::new();

        //
        // Step 2: Initialize logging
        //
        log::set_logger(&FREESTANDING_LOGGER).unwrap();
        if cfg!(debug_assertions) {
            log::set_max_level(log::LevelFilter::Info);
        } else {
            log::set_max_level(log::LevelFilter::Warn);
        }

        //
        // Step 3: Intialize JIT compiler
        //
        let identifier = unsafe { CStr::from_ptr(identifier).to_str().unwrap() };

        // Step 3.1: Parse bitcode
        FREESTANDING_LOGGER.disable();
        let raw_bitcode = bitcode().unwrap();
        let bit_reader = BitReader::new(raw_bitcode);
        let mut bitcode_reader = BitcodeReader::new(bit_reader, true);
        let bitcode = bitcode_reader.parse().expect("Unable to parse bitcode");
        FREESTANDING_LOGGER.enable();

        // Step 3.2: Initialize AOT compiler
        let compiler_configuration = CompilerConfiguration::default();
        let compiler = Compiler::new(bitcode, &compiler_configuration);

        // Step 3.3: Initialize JIT compiler
        unsafe {
            JIT.initialize_from_fn(|jit| {
                let jit = jit.write(JIT {
                    compiler,
                    allocator,
                    stacks: BTreeMap::new(),
                    symbols: TicketLock::new(BTreeMap::new()),
                    #[cfg(feature = "precompile-all")]
                    mem_symbols: TicketLock::new(BTreeMap::new()),
                    #[cfg(feature = "precompile-all")]
                    preemption_symbols: TicketLock::new(BTreeMap::new()),
                    #[cfg(feature = "precompile-all")]
                    indirect_function_symbols: TicketLock::new(BTreeSet::new()),
                    #[cfg(feature = "precompile-init")]
                    init_symbols: TicketLock::new(BTreeSet::new()),
                    gfp: TicketLock::new(BTreeMap::new()),
                    global_symbols: TicketLock::new(BTreeMap::new()),
                    const_global_symbols: TicketLock::new(BTreeMap::new()),
                    gdb_interface: TicketLock::new(GDBInterface::new()),
                    phantom: PhantomData,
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

                for tid in FreestandingCallbacks::tid_range() {
                    let layout = Layout::from_size_align(16 * 4096, 16).unwrap();
                    let memory = alloc::alloc::alloc(layout);
                    if memory.is_null() {
                        panic!("Unable to allocate interpreter stacks");
                    }

                    let mut stack = BumpAllocatorFactory::new();
                    stack.initialize(memory.cast(), layout.size());

                    jit.stacks.insert(tid, stack);
                }

                #[cfg(any(feature = "precompile-all", feature = "precompile-init"))]
                {
                    let mut precompiled_symbols = BTreeSet::new();

                    #[cfg(feature = "precompile-all")]
                    {
                        jit.initialize_indirect_fn_symbols();
                        jit.initialize_mem_symbols();
                        jit.initialize_premption_symbols();

                        for (symbol_id, _) in jit.mem_symbols.get_mut().iter() {
                            precompiled_symbols.insert(*symbol_id);
                        }

                        for (symbol_id, _) in jit.preemption_symbols.get_mut().iter() {
                            precompiled_symbols.insert(*symbol_id);
                        }
                    }

                    #[cfg(feature = "precompile-init")]
                    {
                        jit.initialize_init_symbols(identifier);

                        for symbol_id in jit.init_symbols.get_mut().iter() {
                            precompiled_symbols.insert(*symbol_id);
                        }
                    }

                    for symbol_id in precompiled_symbols.into_iter() {
                        let symbol = jit.compiler.symbols.get_by_id(symbol_id);

                        // Skip every external symbol
                        if symbol.external() {
                            if !Compiler::is_callable_intrinsic(&symbol) {
                                continue;
                            }
                        }

                        // Skip every non-function symbol
                        if symbol.ty() != SymbolType::Function {
                            continue;
                        }

                        log::info!("Precompiling function {}", symbol.identifier());

                        // Get request GFP entry
                        let request = jit
                            .gfp
                            .get_mut()
                            .get_mut(&symbol_id)
                            .unwrap()
                            .try_compiling::<FreestandingCallbacks>();

                        let cap_compile = match request {
                            Ok(cap_compile) => cap_compile,
                            _ => panic!(),
                        };

                        // Run compiler passes
                        let state = match jit.compiler.run_passes(symbol.id()) {
                            Ok(state) => state,
                            Err(error) => {
                                panic!(
                                    "Unable to compile function \"{}\": {}",
                                    symbol.identifier(),
                                    error
                                );
                            }
                        };

                        // Assemble function
                        let buffer = match jit.assemble(state.assembly_function()) {
                            Ok(addr) => addr,
                            Err(error) => {
                                panic!(
                                    "Unable to generate machine code for function \"{}\": {}",
                                    symbol.identifier(),
                                    error
                                );
                            }
                        };

                        jit.symbols
                            .get_mut()
                            .insert(symbol_id, buffer.get_start().into());

                        if let Some(old_buffer) = jit
                            .gfp
                            .get_mut()
                            .get_mut(&symbol_id)
                            .unwrap()
                            .finished_compiling(cap_compile, buffer)
                        {
                            jit.allocator.deallocate_executable_buffer(old_buffer);
                        }
                    }
                }
            })
        };

        // Step 4: Create DOSS backround thread
        FreestandingCallbacks::create_thread(FreestandingJIT::daemon);

        // Step 5: Execute function
        let symbol = JIT
            .compiler
            .symbols
            .get_by_identifier(identifier)
            .expect("Unable to find requested symbol");
        let function: fn() =
            unsafe { core::mem::transmute(JIT.symbols.lock().get(&symbol.id()).unwrap().as_ptr()) };
        function();
    }
}

#[cfg(feature = "freestanding")]
pub use freestanding::JIT;

/// Dump [`GFPState`] of each [`GFPEntry`].
#[no_mangle]
pub extern "C" fn dump_gfp() {
    JIT.dump_gfp(|identifier, state| log::info!("{};{}", identifier, state));
}

#[cfg(feature = "spectrev1-mitigation")]
/// Enable/disable SpectreV1 mitigations
#[no_mangle]
pub extern "C" fn set_spectrev1_mitigation_enabled(enabled: bool) -> bool {
    let enabled = JIT.compiler.set_spectrev1_mitigation_enabled(enabled);
    JIT.alternative();
    enabled
}

#[cfg(feature = "freestanding")]
/// Dump memory statistics
#[no_mangle]
pub extern "C" fn memory_statistic() {
    use crate::freestanding::global_allocator::HEAP;
    log::error!("Global Allocator: {}", HEAP.maximum_mem_consumption());
}
