//! x86_64 Assembler

use core::alloc::Layout;
use core::error::Error;
use core::ffi::c_void;
use core::fmt::Debug;
use core::fmt::Display;
use core::ptr::NonNull;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::collections::btree_map::BTreeMap;
use alloc::rc::Weak;
use zydis::ffi::OperandMemory as ZydisMemory;
use zydis::EncoderOperand as ZydisOperand;
use zydis::EncoderRequest as ZydisEncoderRequest;
use zydis::Mnemonic as ZydisMnemonic;
use zydis::Register as ZydisRegister;

use crate::arch::arch;
use crate::assembly::add::Add;
use crate::assembly::and::And;
use crate::assembly::bsf::BSF;
use crate::assembly::bsr::BSR;
use crate::assembly::call::Call;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
use crate::assembly::cmpxchg::CmpXChg;
use crate::assembly::condition::Condition;
use crate::assembly::convert::CDQ;
use crate::assembly::convert::CQO;
use crate::assembly::convert::CWD;
use crate::assembly::div::Div;
use crate::assembly::div::IDiv;
use crate::assembly::function::Function;
use crate::assembly::global_variable::GlobalVariable;
use crate::assembly::imul::IMul;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::int::Int3;
use crate::assembly::jmp::Jmp;
use crate::assembly::lea::Lea;
use crate::assembly::mfence::MFence;
use crate::assembly::mov::Mov;
use crate::assembly::mov::MovSB;
use crate::assembly::mov::MovSQ;
use crate::assembly::mov::MovSX;
use crate::assembly::mov::MovZX;
use crate::assembly::mov::StoSB;
use crate::assembly::mov::StoSD;
use crate::assembly::mov::StoSQ;
use crate::assembly::mov::StoSW;
use crate::assembly::neg::Neg;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Register;
use crate::assembly::operand::Scale;
use crate::assembly::operand::SizedOperand;
use crate::assembly::or::Or;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::setcc::SetCC;
use crate::assembly::shift::SAR;
use crate::assembly::shift::SHL;
use crate::assembly::shift::SHR;
use crate::assembly::sub::Sub;
use crate::assembly::xadd::XAdd;
use crate::assembly::xchg::XChg;
use crate::assembly::xor::Xor;
use crate::compiler::compiler::Compiler;
use crate::compiler::elf::ELF64Rela;
use crate::compiler::elf::Section;
use crate::compiler::elf::ELF;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::WritableBuffer;
use crate::jit::gfp::Entry;
use crate::jit::jit::JIT;
use crate::jit::nop_allocator::NOPAllocator;
use crate::jit::prefix::Prefix;
use crate::jit::relocation::Relocation;
use crate::jit::relocation::RelocationType;
use crate::jit::relocation::RelocationWidth;
use crate::jit::state::State;
use crate::utils::ticketlock::TicketLock;

/// [`Assembler](crate:assembler] specific [`Error`]s.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AssemblerError {
    /// Out of memory.
    OutOfMemory,

    /// Invalid relocation.
    ///
    /// An invalid relocation may occur due to
    /// - a mismatch between the relocation value and its declared width
    /// - an unknown external symbol
    InvalidRelocation,
}

impl Display for AssemblerError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AssemblerError::OutOfMemory => write!(f, "Out of memory"),
            AssemblerError::InvalidRelocation => write!(f, "Invalid relocation"),
        }
    }
}

impl Error for AssemblerError {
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

/// Abstraction of an [`Assembler`] implementations.
pub trait Assembler<'a, Alloc: Allocator>
where
    Self: Sized,
{
    /// Create a new [`Assembler`] using the given [`Allocator`].
    fn new(jit: Weak<JIT<'a, Alloc, Self>>, allocator: Alloc) -> Self;

    /// Prepare global variables.
    ///
    /// Prior to the actual assembling process, the location (address) of every global variable
    /// must be fixed. [`prepare_global_variables`](Assembler::prepare_global_variables) will allocate and
    /// initialize the required memory.
    ///
    /// As the global variables may be initialized with function pointers, the respective address
    /// must be known at the point in time. Therefore,
    /// [`prepare_gfp`](Assembler::prepare_gfp`) must be used beforehand,
    /// otherwise `panic` may be triggered.
    fn prepare_global_variables(&self) -> Result<(), AssemblerError>;

    /// Prepare global function table.
    ///
    /// To provide seamless compiling/updating mechanism for the
    /// [`Compiler`], every [`Function`] is address using a separate
    /// entry in the **global function pointer table** (*GFP*) which will be allocated and
    /// initialized by [`prepare_gfp`](Assembler::prepare_gfp`).
    fn prepare_gfp(&self) -> Result<(), AssemblerError>;

    /// Try to compile a [`Function`].
    fn assemble(&self, function: &Function) -> Result<(NonNull<c_void>, usize), AssemblerError>;

    /// Get pointer to **Function Pointer Table** entry corrosponding to `id`.
    ///
    /// # Panics
    ///
    /// `id` must refer to a valid function symbol, otherwise `panic` will be triggered.
    fn get_address(&self, id: SymbolID) -> NonNull<c_void>;
}

/// Generic x86_64 Assembler implementing [`Allocator`].
///
/// The [`GenericAssembler`] is intended as teh base
pub struct GenericAssembler<A: Allocator> {
    allocator: A,

    symbols: TicketLock<BTreeMap<SymbolID, NonNull<c_void>>>,

    gfp: TicketLock<BTreeMap<SymbolID, Entry>>,

    global_symbols: TicketLock<BTreeMap<SymbolID, WritableBuffer>>,

    const_global_symbols: TicketLock<BTreeMap<SymbolID, ReadOnlyBuffer>>,
}

impl<'a, Alloc: Allocator> Assembler<'a, Alloc> for GenericAssembler<Alloc> {
    fn new(_: Weak<JIT<'a, Alloc, Self>>, _: Alloc) -> Self {
        panic!("The generic assembler must never be instantiated directly");
    }

    fn prepare_global_variables(&self) -> Result<(), AssemblerError> {
        panic!("The generic assembler must never be prepare global variables directly");
    }

    fn prepare_gfp(&self) -> Result<(), AssemblerError> {
        panic!("The generic assembler must never be prepare the global function pointer table directly");
    }

    fn assemble(&self, function: &Function) -> Result<(NonNull<c_void>, usize), AssemblerError> {
        log::trace!("Assembling function \"{}\"", function.identifier());

        // Step 1: Assemble function instruction-wise
        let mut state = State::new();
        Self::function(&mut state, function);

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
                return Err(error);
            }
        };
        let addr = fn_buffer.get_start();

        // Step 2.4: Resolve relocation relocations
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
        let fn_size = fn_buffer.get_size();
        self.gfp.cs(|gfp| {
            let entry = gfp.get_mut(&function.symbol().id()).unwrap();

            // Step 2.4.1: Update function of global function pointer table entry
            if let Some(old) = entry.take_function() {
                self.allocator.deallocate_executable_buffer(old)
            }
            entry.set_function(fn_buffer);

            // Step 2.4.2: Mark entry as processed
            entry.pending().store(0, AtomicOrdering::Release);

            // Step 2.4.3: Update destination of global function pointer table entry
            entry
                .destination()
                .store(fn_ptr.as_ptr() as u64, AtomicOrdering::Release);
        });

        // Step 3: Make speculative execution happy ;-)
        //
        // For more details, see `8.1.3 Handling Self- and Cross-Modifying Code` of `Intel® 64 and
        // IA-32 Architectures Software Developer’s Manual Volume 3`
        arch::serialize();

        Ok((fn_ptr, fn_size))
    }

    fn get_address(&self, symbol: SymbolID) -> NonNull<c_void> {
        *self.symbols.lock().get(&symbol).unwrap()
    }
}

impl<'a, Alloc: Allocator> GenericAssembler<Alloc> {
    /// Initialize [`GenericAssembler`].
    pub fn initialize(allocator: Alloc) -> Self {
        Self {
            allocator,
            symbols: TicketLock::new(BTreeMap::new()),
            gfp: TicketLock::new(BTreeMap::new()),
            global_symbols: TicketLock::new(BTreeMap::new()),
            const_global_symbols: TicketLock::new(BTreeMap::new()),
        }
    }

    /// Add external symbols from [`env`](crate::env).
    pub fn add_external_symbols(&self, compiler: &Compiler) {
        self.symbols.cs(|symbols| {
            if cfg!(feature = "std") {
                for (identifier, addr) in crate::env::libc::SYMBOLS.iter() {
                    if let Some(symbol) = compiler.symbols.get_by_identifier(identifier) {
                        symbols.insert(symbol.id(), NonNull::new(*addr as *mut c_void).unwrap());
                    }
                }
            }
        });
    }

    /// Intialize *global function pointer* table (**GFP**) from `callback` of specialized [`Assembler`].
    pub fn initialize_function_pointer_table_entry<F: FnMut(&mut Entry)>(
        &self,
        size: usize,
        target: SymbolID,
        cb: F,
    ) -> Result<(), AssemblerError> {
        let mut cb = cb;

        let trampoline = match self.allocator.allocate_executable_buffer(
            Layout::from_size_align(size, arch::FUNCTION_ALIGNMENT).unwrap(),
        ) {
            Ok(trampoline) => self.allocator.promote_executable(trampoline),
            Err(error) => {
                log::error!("Unable to allocate trampoline: {}", error);
                return Err(AssemblerError::OutOfMemory);
            }
        };
        let addr = trampoline.get_start();

        let mut entry = Entry::new();
        entry.set_trampoline(trampoline);
        cb(&mut entry);

        self.symbols.cs(|symbols| {
            symbols.insert(target, addr);
        });

        self.gfp.cs(|gfp| {
            let previous = gfp.insert(target, entry);
            assert!(previous.is_none());
        });

        Ok(())
    }

    /// Intialize all global variables.
    pub fn initialize_global_variables<Iter: Iterator<Item = SymbolID>>(
        &self,
        symbols: Iter,
        compiler: &Compiler,
    ) -> Result<(), AssemblerError> {
        let mut global_variables = BTreeMap::new();

        for symbol in symbols {
            let symbol = compiler.symbols.get_by_id(symbol);
            assert!(!symbol.external());
            assert!(symbol.ty() == SymbolType::GlobalVariable);

            // Step 1: Allocate memory
            let size = symbol.size();
            let alignment = symbol.alignment();
            let constant = symbol.constant();
            let layout = Layout::from_size_align(size, alignment).unwrap();
            let addr = match constant {
                true => match self.allocator.allocate_read_only_buffer(layout) {
                    Ok(buffer) => {
                        let addr = buffer.get_start();
                        let prev = global_variables.insert(symbol.id(), buffer);
                        assert!(prev.is_none());
                        addr
                    }
                    Err(error) => {
                        log::error!("Unable to allocate buffer for {}: {}", symbol, error);
                        return Err(error);
                    }
                },
                false => match self.allocator.allocate_read_write_buffer(layout) {
                    Ok(buffer) => {
                        let addr = buffer.get_start();
                        let prev = global_variables.insert(symbol.id(), buffer);
                        assert!(prev.is_none());
                        addr
                    }
                    Err(error) => {
                        log::error!("Unable to allocate buffer for {}: {}", symbol, error);
                        return Err(error);
                    }
                },
            };

            self.symbols.lock().insert(symbol.id(), addr);
        }

        for (symbol, mut buffer) in global_variables {
            let symbol = compiler.symbols.get_by_id(symbol);
            assert!(!symbol.external());
            assert!(symbol.ty() == SymbolType::GlobalVariable);

            let mut state = State::new();

            // Step 2: Initialize global_symbols
            let global_var = compiler
                .assembly_gloabl_variables
                .get(&symbol.id())
                .unwrap();
            Self::global_variable(&mut state, global_var, global_var.initializer());

            // Step 3: Resolve relocations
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
                return Err(AssemblerError::InvalidRelocation);
            }

            // Step 4: Commit changes
            assert!(state.buffer_len() == buffer.get_size());
            buffer.set_cursor_position(0);
            buffer.write_bytes(state.buffer());

            if global_var.constant() {
                let buffer = self.allocator.promote_read_only(buffer);
                let previous = self
                    .const_global_symbols
                    .lock()
                    .insert(global_var.id(), buffer);
                assert!(previous.is_none());
            } else {
                let previous = self.global_symbols.lock().insert(global_var.id(), buffer);
                assert!(previous.is_none());
            }
        }

        Ok(())
    }

    /// Get underlying [`Allocator`].
    pub fn allocator(&self) -> &Alloc {
        &self.allocator
    }

    /// Assemble all [`GlobalVariable`]s and add them to the [`ELF`].
    pub fn assemble_global_variables<'b, Iter: Iterator<Item = &'b GlobalVariable>>(
        compiler: &'b Compiler,
        global_vars: Iter,
        elf: &mut ELF,
    ) {
        let mut state_data = State::new();
        let mut symbol_map_data = BTreeMap::new();

        let mut state_bss = State::new();
        let mut symbol_map_bss = BTreeMap::new();

        let mut state_rodata = State::new();
        let mut symbol_map_rodata = BTreeMap::new();

        for global_var in global_vars {
            // Skip all external global variables
            if global_var.external() {
                continue;
            }

            // Process .rodata
            let (state, section, symbol_map) = if global_var.constant() {
                // Found .rodata
                (&mut state_rodata, Section::RODATA, &mut symbol_map_rodata)
            } else if matches!(global_var.initializer(), Operand::Null(_)) {
                // Found .bss
                (&mut state_bss, Section::BSS, &mut symbol_map_bss)
            } else {
                // Found .data
                (&mut state_data, Section::DATA, &mut symbol_map_data)
            };

            // Align symbol
            let alignment = global_var.alignment();
            let offset = state.buffer_len() % alignment;
            if offset != 0 {
                let padding = alignment - offset;
                for _ in 0..padding {
                    state.buffer_add(&[0x00]);
                }
            }

            // Process function
            let start = state.buffer_len();
            Self::global_variable(state, global_var, global_var.initializer());
            let end = state.buffer_len();
            let size = end - start;

            // Add symbol to ELF
            //
            // TODO: Implement .bss support
            elf.add_global_symbol(
                global_var.identifier(),
                global_var.global(),
                section,
                start as _,
                size,
            );

            // Add to internal symbol map
            symbol_map.insert(global_var.id(), start);
        }

        const DATA_IDX: usize = 0;
        const BSS_IDX: usize = 1;
        const RODATA_IDX: usize = 2;
        let mut states = [state_data, state_bss, state_rodata];
        let mut symbol_map = [symbol_map_data, symbol_map_bss, symbol_map_rodata];

        for (i, (state, symbol_map)) in states.iter_mut().zip(symbol_map.iter_mut()).enumerate() {
            state.try_resolve(|state, relocation| {
                assert!(relocation.get_instruction_offset() == 0);
                assert!(relocation.get_instruction_len() == 0);
                let offset = relocation.get_offset();
                let addend = relocation.get_addend();

                let mut value = match relocation.get_ty() {
                    RelocationType::Label(label) => panic!(
                        "Unsupported reference in initializer of global variable: {}",
                        label
                    ),
                    RelocationType::Symbol(target) => match symbol_map.get(target) {
                        Some(target) => *target as isize,
                        None => {
                            let target = compiler.symbols.get_by_id(*target);

                            let addend = isize::try_from(relocation.get_offset()).unwrap()
                                - isize::try_from(relocation.get_instruction_len()).unwrap()
                                + addend;

                            let info = match target.external() {
                                true => ELF64Rela::R_X86_64_PLT32,
                                false => ELF64Rela::R_X86_64_PC32,
                            };
                            let elf64rela = ELF64Rela {
                                r_offset: offset as _,
                                r_info: info as _,
                                r_addend: addend as _,
                            };

                            match i {
                                DATA_IDX => elf.add_data_relocation(&target, elf64rela),
                                BSS_IDX => elf.add_bss_relocation(&target, elf64rela),
                                RODATA_IDX => elf.add_rodata_relocation(&target, elf64rela),
                                _ => panic!(),
                            };
                            return true;
                        }
                    },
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
        }

        // Add .data section
        elf.add_data_section(states[DATA_IDX].buffer());

        // Add .bss section
        elf.add_bss_section(states[BSS_IDX].buffer());

        // Add .rodata section
        elf.add_rodata_section(states[RODATA_IDX].buffer());
    }

    /// Assemble [`Function`] and add it to the [`ELF`].
    pub fn assemble_functions<'b, Iter: Iterator<Item = &'b Function>>(
        compiler: &'b Compiler,
        functions: Iter,
        elf: &mut ELF,
    ) {
        // Process functions
        let mut state = State::new();
        let mut symbol_map = BTreeMap::new();
        for function in functions {
            // Align symbol
            let symbol = function.symbol();
            let alignment = symbol.alignment();
            let offset = state.buffer_len() % alignment;
            if offset != 0 {
                let padding = alignment - offset;
                for _ in 0..padding {
                    state.buffer_add(&[0x00]);
                }
            }

            // Process function
            let start = state.buffer_len();
            Self::function(&mut state, function);
            let end = state.buffer_len();
            let size = end - start;

            // Add symbol to ELF
            elf.add_function(
                symbol.identifier(),
                symbol.global(),
                start as *const c_void,
                size,
            );

            // Add to internal symbol map
            symbol_map.insert(symbol.id(), start);
        }

        // Resolve relocations
        state.try_resolve(|state, relocation| {
            let instruction_offset = relocation.get_instruction_offset();
            let instruction_len = relocation.get_instruction_len();
            let base = instruction_offset + instruction_len;
            let addend = relocation.get_addend();

            let offset = relocation.get_instruction_offset() + relocation.get_offset();

            let target = match relocation.get_ty() {
                RelocationType::Label(label) => state.label(label).unwrap(),
                RelocationType::Symbol(target) => match symbol_map.get(target) {
                    Some(target) => *target,
                    None => {
                        let target = compiler.symbols.get_by_id(*target);

                        let addend = isize::try_from(relocation.get_offset()).unwrap()
                            - isize::try_from(relocation.get_instruction_len()).unwrap()
                            + addend;

                        let info = match target.external() {
                            true => ELF64Rela::R_X86_64_PLT32,
                            false => ELF64Rela::R_X86_64_PC32,
                        };
                        let elf64rela = ELF64Rela {
                            r_offset: offset as _,
                            r_info: info as _,
                            r_addend: addend as _,
                        };
                        elf.add_text_relocation(&target, elf64rela);
                        return true;
                    }
                },
            };

            let mut value = isize::try_from(target).unwrap() - isize::try_from(base).unwrap();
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

        // Add .text section
        elf.add_text_section(state.buffer());
    }

    fn function(state: &mut State, function: &Function) {
        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                if let Some(prefix) = instruction.get_prefix() {
                    state.buffer_add(&[u8::from(Prefix::from(prefix))]);
                };

                match instruction {
                    Instruction::Label(label) => state.add_label(*label),
                    Instruction::Add(add) => Self::assemble_add(state, function, add),
                    Instruction::And(and) => Self::assemble_and(state, function, and),
                    Instruction::Call(call) => Self::assemble_call(state, function, call),
                    Instruction::Cmp(cmp) => Self::assemble_cmp(state, function, cmp),
                    Instruction::CWD(cwd) => Self::assemble_cwd(state, function, cwd),
                    Instruction::CDQ(cdq) => Self::assemble_cdq(state, function, cdq),
                    Instruction::CQO(cqo) => Self::assemble_cqo(state, function, cqo),
                    Instruction::Div(div) => Self::assemble_div(state, function, div),
                    Instruction::IDiv(idiv) => Self::assemble_idiv(state, function, idiv),
                    Instruction::IMul(imul) => Self::assemble_imul(state, function, imul),
                    Instruction::Jmp(jmp) => Self::assemble_jmp(state, function, jmp),
                    Instruction::Int(_) => todo!(),
                    Instruction::Int0(_) => todo!(),
                    Instruction::Int1(_) => todo!(),
                    Instruction::Int3(int3) => Self::assemble_int3(state, function, int3),
                    Instruction::Lea(lea) => Self::assemble_lea(state, function, lea), // TOOO
                    Instruction::MFence(fence) => Self::assemble_mfence(state, function, fence),
                    Instruction::Mov(mov) => Self::assemble_mov(state, function, mov),
                    Instruction::MovSX(movsx) => Self::assemble_movsx(state, function, movsx),
                    Instruction::MovZX(movzx) => Self::assemble_movzx(state, function, movzx),
                    Instruction::CMov(cmov) => Self::assemble_cmov(state, function, cmov),
                    Instruction::MovSB(movsb) => Self::assemble_movsb(state, function, movsb),
                    Instruction::MovSW(_) => todo!(),
                    Instruction::MovSD(_) => todo!(),
                    Instruction::MovSQ(movsq) => Self::assemble_movsq(state, function, movsq),
                    Instruction::StoSB(stosb) => Self::assemble_stosb(state, function, stosb),
                    Instruction::StoSW(stosw) => Self::assemble_stosw(state, function, stosw),
                    Instruction::StoSD(stosd) => Self::assemble_stosd(state, function, stosd),
                    Instruction::StoSQ(stosq) => Self::assemble_stosq(state, function, stosq),
                    Instruction::Or(or) => Self::assemble_or(state, function, or),
                    Instruction::Xor(xor) => Self::assemble_xor(state, function, xor),
                    Instruction::Neg(neg) => Self::assemble_neg(state, function, neg),
                    Instruction::Pop(pop) => Self::assemble_pop(state, function, pop),
                    Instruction::Push(push) => Self::assemble_push(state, function, push),
                    Instruction::Ret(ret) => Self::assemble_ret(state, function, ret),
                    Instruction::Sub(sub) => Self::assemble_sub(state, function, sub),
                    Instruction::SAL(_) => todo!(),
                    Instruction::SAR(sar) => Self::assemble_sar(state, function, sar),
                    Instruction::SetCC(setcc) => Self::assemble_setcc(state, function, setcc),
                    Instruction::SHL(shl) => Self::assemble_shl(state, function, shl),
                    Instruction::SHR(shr) => Self::assemble_shr(state, function, shr),
                    Instruction::XChg(xchg) => Self::assemble_xchg(state, function, xchg),
                    Instruction::XAdd(xadd) => Self::assemble_xadd(state, function, xadd),
                    Instruction::CmpXChg(cmpxchg) => {
                        Self::assemble_cmpxchg(state, function, cmpxchg)
                    }
                    Instruction::Nop(_) => { /* Nothing to do here! */ }
                    Instruction::BSF(bsf) => Self::assemble_bsf(state, function, bsf),
                    Instruction::BSR(bsr) => Self::assemble_bsr(state, function, bsr),
                }
            }
        }
    }

    fn global_variable(state: &mut State, global_variable: &GlobalVariable, operand: &Operand) {
        match operand {
            Operand::Immediate(Immediate::Immediate8(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate16(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate32(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate64(operand)) => {
                state.buffer_add(&operand.to_le_bytes())
            }
            Operand::Memory(Memory {
                size: _,
                base: None,
                symbol: Some(symbol),
                index: None,
                scale: _,
                displacement,
            }) => {
                let addend = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(immediate)) => isize::try_from(*immediate).unwrap(),
                    Some(Immediate::Immediate16(immediate)) => isize::try_from(*immediate).unwrap(),
                    Some(Immediate::Immediate32(immediate)) => isize::try_from(*immediate).unwrap(),
                    Some(Immediate::Immediate64(immediate)) => isize::try_from(*immediate).unwrap(),
                };
                let relocation = Relocation::data(
                    state.buffer_len(),
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Quad,
                    addend,
                );
                state.add_relocation(relocation);

                state.buffer_add(&[0; arch::WORD_SIZE]);
            }
            Operand::Symbol(symbol) => {
                let relocation = Relocation::data(
                    state.buffer_len(),
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Quad,
                    0,
                );
                state.add_relocation(relocation);

                state.buffer_add(&[0; arch::WORD_SIZE]);
            }
            Operand::Blob(operands) => {
                for operand in operands {
                    Self::global_variable(state, global_variable, operand);
                }
            }
            Operand::Null(operand) => {
                for _ in 0..*operand {
                    state.buffer_add(&[0x00])
                }
            }
            Operand::String(string) => {
                state.buffer_add(string.as_bytes());
            }
            _ => panic!("Unable to initialize global variable with {}", operand),
        }
    }

    fn assemble_register(_: &mut State, register: &Register) -> ZydisRegister {
        match register {
            Register::RAX => ZydisRegister::RAX,
            Register::RBX => ZydisRegister::RBX,
            Register::RCX => ZydisRegister::RCX,
            Register::RDX => ZydisRegister::RDX,
            Register::RDI => ZydisRegister::RDI,
            Register::RSI => ZydisRegister::RSI,
            Register::RBP => ZydisRegister::RBP,
            Register::RSP => ZydisRegister::RSP,
            Register::R8 => ZydisRegister::R8,
            Register::R9 => ZydisRegister::R9,
            Register::R10 => ZydisRegister::R10,
            Register::R11 => ZydisRegister::R11,
            Register::R12 => ZydisRegister::R12,
            Register::R13 => ZydisRegister::R13,
            Register::R14 => ZydisRegister::R14,
            Register::R15 => ZydisRegister::R15,
            Register::RIP => ZydisRegister::RIP,
            Register::RFLAGS => ZydisRegister::RFLAGS,
            Register::EAX => ZydisRegister::EAX,
            Register::EBX => ZydisRegister::EBX,
            Register::ECX => ZydisRegister::ECX,
            Register::EDX => ZydisRegister::EDX,
            Register::EDI => ZydisRegister::EDI,
            Register::ESI => ZydisRegister::ESI,
            Register::EBP => ZydisRegister::EBP,
            Register::ESP => ZydisRegister::ESP,
            Register::R8D => ZydisRegister::R8D,
            Register::R9D => ZydisRegister::R9D,
            Register::R10D => ZydisRegister::R10D,
            Register::R11D => ZydisRegister::R11D,
            Register::R12D => ZydisRegister::R12D,
            Register::R13D => ZydisRegister::R13D,
            Register::R14D => ZydisRegister::R14D,
            Register::R15D => ZydisRegister::R15D,
            Register::EIP => ZydisRegister::EIP,
            Register::EFLAGS => ZydisRegister::EFLAGS,
            Register::AX => ZydisRegister::AX,
            Register::BX => ZydisRegister::BX,
            Register::CX => ZydisRegister::CX,
            Register::DX => ZydisRegister::DX,
            Register::DI => ZydisRegister::DI,
            Register::SI => ZydisRegister::SI,
            Register::BP => ZydisRegister::BP,
            Register::SP => ZydisRegister::SP,
            Register::R8W => ZydisRegister::R8W,
            Register::R9W => ZydisRegister::R9W,
            Register::R10W => ZydisRegister::R10W,
            Register::R11W => ZydisRegister::R11W,
            Register::R12W => ZydisRegister::R12W,
            Register::R13W => ZydisRegister::R13W,
            Register::R14W => ZydisRegister::R14W,
            Register::R15W => ZydisRegister::R15W,
            Register::IP => ZydisRegister::IP,
            Register::FLAGS => ZydisRegister::FLAGS,
            Register::AH => ZydisRegister::AH,
            Register::BH => ZydisRegister::BH,
            Register::CH => ZydisRegister::CH,
            Register::DH => ZydisRegister::DH,
            Register::AL => ZydisRegister::AL,
            Register::BL => ZydisRegister::BL,
            Register::CL => ZydisRegister::CL,
            Register::DL => ZydisRegister::DL,
            Register::SIL => ZydisRegister::SIL,
            Register::DIL => ZydisRegister::DIL,
            Register::BPL => ZydisRegister::BPL,
            Register::SPL => ZydisRegister::SPL,
            Register::R8B => ZydisRegister::R8B,
            Register::R9B => ZydisRegister::R9B,
            Register::R10B => ZydisRegister::R10B,
            Register::R11B => ZydisRegister::R11B,
            Register::R12B => ZydisRegister::R12B,
            Register::R13B => ZydisRegister::R13B,
            Register::R14B => ZydisRegister::R14B,
            Register::R15B => ZydisRegister::R15B,
        }
    }

    fn assemble_immediate(_: &mut State, immediate: &Immediate) -> ZydisOperand {
        match immediate {
            Immediate::Immediate8(immediate) => ZydisOperand::from(*immediate),
            Immediate::Immediate16(immediate) => ZydisOperand::from(*immediate),
            Immediate::Immediate32(immediate) => ZydisOperand::from(*immediate),
            Immediate::Immediate64(immediate) => ZydisOperand::from(*immediate),
        }
    }

    fn assemble_memory(state: &mut State, memory: &Memory) -> ZydisOperand {
        if let Some(symbol) = &memory.symbol {
            todo!("Unsupported symbol ({}) in memory operand", symbol);
        }

        let base = memory
            .base
            .map(|base| Self::assemble_register(state, &base));

        let index = memory
            .index
            .map(|index| Self::assemble_register(state, &index));

        let scale = memory.scale.map(|scale| match scale {
            Scale::Scale1 => 1,
            Scale::Scale2 => 2,
            Scale::Scale4 => 4,
            Scale::Scale8 => 8,
        });

        let displacement: Option<i64> =
            memory.displacement.map(|displacement| match displacement {
                Immediate::Immediate8(immediate) => immediate as _,
                Immediate::Immediate16(immediate) => immediate as _,
                Immediate::Immediate32(immediate) => immediate as _,
                Immediate::Immediate64(immediate) => immediate as _,
            });

        let size = memory.size as _;

        match (base, index, scale, displacement) {
            (None, None, None, Some(displacement)) => {
                ZydisOperand::mem_abs(size, u64::try_from(displacement).unwrap())
            }
            (Some(base), None, _, None) => ZydisOperand::mem_base_disp(size, base, 0),
            (Some(base), None, _, Some(displacement)) => {
                ZydisOperand::mem_base_disp(size, base, i32::try_from(displacement).unwrap())
            }
            _ => panic!("Unsupported memory operand: {}", memory),
        }
    }

    fn assemble_operand(state: &mut State, operand: &Operand) -> ZydisOperand {
        match operand {
            Operand::Register(register) => Self::assemble_register(state, register).into(),
            Operand::Immediate(immediate) => Self::assemble_immediate(state, immediate),
            Operand::Memory(memory) => Self::assemble_memory(state, memory),
            Operand::Symbol(_) => todo!(),
            Operand::Null(_) => todo!(),
            Operand::String(_) | Operand::Blob(_) | Operand::Label(_) => {
                panic!("Invalid operand for Zydis: {}", operand)
            }
        }
    }

    fn assemble_push(state: &mut State, _: &Function, instruction: &Push) {
        let src = instruction.get_src().unwrap();
        let operand = Self::assemble_operand(state, src);
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::PUSH)
            .add_operand(operand)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_mov(state: &mut State, _: &Function, instruction: &Mov) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOV)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_sub(state: &mut State, _: &Function, instruction: &Sub) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SUB)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_pop(state: &mut State, _: &Function, instruction: &Pop) {
        let dst = instruction.get_dst().unwrap();
        let operand = Self::assemble_operand(state, dst);
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::POP)
            .add_operand(operand)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_ret(state: &mut State, _: &Function, _: &Ret) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::RET)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_jmp(state: &mut State, _: &Function, instruction: &Jmp) {
        let mnemonic = match instruction.get_condition() {
            None => ZydisMnemonic::JMP,
            Some(Condition::A) => ZydisMnemonic::JNBE,
            Some(Condition::AE) => ZydisMnemonic::JNB,
            Some(Condition::B) => ZydisMnemonic::JB,
            Some(Condition::BE) => ZydisMnemonic::JBE,
            Some(Condition::E) => ZydisMnemonic::JZ,
            Some(Condition::NE) => ZydisMnemonic::JNZ,
            Some(Condition::G) => ZydisMnemonic::JNLE,
            Some(Condition::GE) => ZydisMnemonic::JNL,
            Some(Condition::NG) => todo!(),
            Some(Condition::NGE) => todo!(),
            Some(Condition::L) => ZydisMnemonic::JL,
            Some(Condition::LE) => ZydisMnemonic::JLE,
            Some(Condition::NL) => todo!(),
            Some(Condition::NLE) => todo!(),
            Some(Condition::C) => todo!(),
            Some(Condition::NC) => todo!(),
            Some(Condition::ECXZ) => todo!(),
            Some(Condition::RCXZ) => todo!(),
            Some(Condition::NO) => todo!(),
            Some(Condition::NP) => todo!(),
            Some(Condition::NS) => todo!(),
            Some(Condition::NZ) => ZydisMnemonic::JNZ,
            Some(Condition::O) => todo!(),
            Some(Condition::PE) => todo!(),
            Some(Condition::PO) => todo!(),
            Some(Condition::S) => todo!(),
            Some(Condition::Z) => ZydisMnemonic::JZ,
        };

        let src = instruction.get_src().unwrap();
        match src {
            Operand::Label(label) => {
                // Use 32bit displacement, just to be sure ;-)
                // Encoding: 0F XX aa bb cc dd
                let src = Self::assemble_immediate(state, &Immediate::Immediate32(0x11_22_33_44));
                let request = ZydisEncoderRequest::new64(mnemonic)
                    .add_operand(src)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Label(*label),
                    RelocationWidth::Word,
                    0,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            Operand::Register(_) => todo!(),
            Operand::Immediate(_) => todo!(),
            Operand::Memory(_) => todo!(),
            Operand::Symbol(_) => todo!(),
            _ => panic!("Unsupported operand for JMP/JCC: {}", src),
        };
    }

    fn assemble_cmp(state: &mut State, _: &Function, instruction: &Cmp) {
        let src = instruction.get_left_src();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_right_src();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CMP)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_setcc(state: &mut State, _: &Function, instruction: &SetCC) {
        let mnemonic = match instruction.get_condition().unwrap() {
            Condition::A => ZydisMnemonic::SETNBE,
            Condition::AE => ZydisMnemonic::SETNB,
            Condition::B => ZydisMnemonic::SETB,
            Condition::BE => ZydisMnemonic::SETBE,
            Condition::E => ZydisMnemonic::SETZ,
            Condition::NE => ZydisMnemonic::SETNZ,
            Condition::G => ZydisMnemonic::SETNLE,
            Condition::GE => ZydisMnemonic::SETNL,
            Condition::NG => todo!(),
            Condition::NGE => todo!(),
            Condition::L => ZydisMnemonic::SETL,
            Condition::LE => ZydisMnemonic::SETLE,
            Condition::NL => todo!(),
            Condition::NLE => todo!(),
            Condition::C => todo!(),
            Condition::NC => todo!(),
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
            Condition::NO => todo!(),
            Condition::NP => todo!(),
            Condition::NS => todo!(),
            Condition::NZ => ZydisMnemonic::SETNZ,
            Condition::O => todo!(),
            Condition::PE => todo!(),
            Condition::PO => todo!(),
            Condition::S => todo!(),
            Condition::Z => ZydisMnemonic::SETZ,
        };

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(mnemonic)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_add(state: &mut State, _: &Function, instruction: &Add) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::ADD)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cmov(state: &mut State, _: &Function, instruction: &CMov) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let mnemonic = match instruction.get_condition().unwrap() {
            Condition::A => todo!(),
            Condition::AE => todo!(),
            Condition::B => todo!(),
            Condition::BE => todo!(),
            Condition::E => ZydisMnemonic::CMOVZ,
            Condition::NE => ZydisMnemonic::CMOVNZ,
            Condition::G => todo!(),
            Condition::GE => todo!(),
            Condition::NG => todo!(),
            Condition::NGE => todo!(),
            Condition::L => todo!(),
            Condition::LE => todo!(),
            Condition::NL => todo!(),
            Condition::NLE => todo!(),
            Condition::C => todo!(),
            Condition::NC => todo!(),
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
            Condition::NO => todo!(),
            Condition::NP => todo!(),
            Condition::NS => todo!(),
            Condition::NZ => ZydisMnemonic::CMOVNZ,
            Condition::O => todo!(),
            Condition::PE => todo!(),
            Condition::PO => todo!(),
            Condition::S => todo!(),
            Condition::Z => ZydisMnemonic::CMOVZ,
        };

        let request = ZydisEncoderRequest::new64(mnemonic)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_call(state: &mut State, _: &Function, instruction: &Call) {
        match instruction.get_target() {
            Operand::Symbol(symbol) => {
                // Use 32bit displacement, just to be sure ;-)
                let target =
                    Self::assemble_immediate(state, &Immediate::Immediate32(0x11_22_33_44));
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::CALL)
                    .add_operand(target)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Word,
                    0,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);
            }
            Operand::Register(register) => {
                let target: ZydisOperand = Self::assemble_register(state, register).into();
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::CALL)
                    .add_operand(target)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            Operand::Immediate(_) => todo!(),
            Operand::Memory(_) => todo!(),
            target => panic!("Unexpected target ({}) for CALL instruction", target),
        }
    }

    fn assemble_shl(state: &mut State, _: &Function, instruction: &SHL) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SHL)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_shr(state: &mut State, _: &Function, instruction: &SHR) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SHR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_imul(state: &mut State, _: &Function, instruction: &IMul) {
        let original_src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, original_src);

        let original_dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, original_dst);

        match (original_src, original_dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::IMUL)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            (Operand::Immediate(_), Operand::Register(_)) => {
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::IMUL)
                    .add_operand(dst.clone())
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            _ => todo!("Unsupported operand combination for {}", instruction),
        };
    }

    fn assemble_div(state: &mut State, _: &Function, instruction: &Div) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::DIV)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_idiv(state: &mut State, _: &Function, instruction: &IDiv) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::IDIV)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_and(state: &mut State, _: &Function, instruction: &And) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::AND)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_or(state: &mut State, _: &Function, instruction: &Or) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::OR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_xor(state: &mut State, _: &Function, instruction: &Xor) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::XOR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_neg(state: &mut State, _: &Function, instruction: &Neg) {
        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::NEG)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_lea(state: &mut State, _: &Function, instruction: &Lea) {
        let src = instruction.get_src().unwrap();
        let dst = instruction.get_dst().unwrap();

        match (src, dst) {
            (
                Operand::Memory(Memory {
                    base: Some(base),
                    symbol: None,
                    index: Some(index),
                    scale: Some(scale),
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) => {
                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        i64::try_from(*displacement).unwrap()
                    }
                };

                let scale = match scale {
                    Scale::Scale1 => 1,
                    Scale::Scale2 => 2,
                    Scale::Scale4 => 4,
                    Scale::Scale8 => 8,
                };

                let src = ZydisOperand::mem_custom(ZydisMemory {
                    base: Self::assemble_register(state, base),
                    index: Self::assemble_register(state, index),
                    scale,
                    displacement,
                    size: arch::WORD_SIZE as _,
                });

                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            (
                Operand::Memory(Memory {
                    base: None,
                    symbol: Some(symbol),
                    index: None,
                    scale: _,
                    displacement,
                    ..
                }),
                Operand::Register(reg),
            ) => {
                // Use 32bit displacement, just to be sure ;-)
                let src = ZydisOperand::mem_custom(ZydisMemory {
                    base: ZydisRegister::RIP,
                    index: ZydisRegister::NONE,
                    scale: 0,
                    displacement: 0x11_22_33_44,
                    size: arch::WORD_SIZE as _,
                });
                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst.clone())
                    .add_operand(src)
                    .encode()
                    .unwrap();

                // XXX: Assert expected instruction encoding
                let len = request.len();
                assert!(len > 4);
                assert!(request[len - 4] == 0x44);
                assert!(request[len - 3] == 0x33);
                assert!(request[len - 2] == 0x22);
                assert!(request[len - 1] == 0x11);

                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    len,
                    len - 4,
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Word,
                    0,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                state.buffer_add(&request[..]);

                if let Some(displacement) = displacement {
                    let displacement = match displacement {
                        Immediate::Immediate8(displacement) => {
                            i32::try_from(*displacement).unwrap()
                        }
                        Immediate::Immediate16(displacement) => {
                            i32::try_from(*displacement).unwrap()
                        }
                        Immediate::Immediate32(displacement) => {
                            i32::try_from(*displacement).unwrap()
                        }
                        Immediate::Immediate64(displacement) => {
                            i32::try_from(*displacement).unwrap()
                        }
                    };
                    let src = ZydisOperand::mem_base_disp(
                        arch::WORD_SIZE as _,
                        Self::assemble_register(state, reg),
                        displacement,
                    );
                    let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                        .add_operand(dst)
                        .add_operand(src)
                        .encode()
                        .unwrap();
                    state.buffer_add(&request[..]);
                }
            }
            (
                Operand::Memory(Memory {
                    base: Some(base),
                    index: None,
                    scale: _,
                    displacement,
                    ..
                }),
                Operand::Register(_),
            ) => {
                let displacement = match displacement {
                    None => 0,
                    Some(Immediate::Immediate8(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate16(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate32(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                    Some(Immediate::Immediate64(displacement)) => {
                        i32::try_from(*displacement).unwrap()
                    }
                };

                let src = ZydisOperand::mem_base_disp(
                    arch::WORD_SIZE as _,
                    Self::assemble_register(state, base),
                    displacement,
                );

                let dst = Self::assemble_operand(state, dst);
                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .unwrap();
                state.buffer_add(&request[..]);
            }
            _ => {
                let src = Self::assemble_operand(state, src);
                let dst = Self::assemble_operand(state, dst);

                let request = ZydisEncoderRequest::new64(ZydisMnemonic::LEA)
                    .add_operand(dst)
                    .add_operand(src)
                    .encode()
                    .expect(alloc::format!("{}", instruction).as_str());
                state.buffer_add(&request[..]);
            }
        }
    }

    fn assemble_movsx(state: &mut State, _: &Function, instruction: &MovSX) {
        let src = instruction.get_src().unwrap();
        let dst = instruction.get_dst().unwrap();

        let mnemonic = match src.size() == 4 && dst.size() == 8 {
            true => ZydisMnemonic::MOVSXD,
            false => ZydisMnemonic::MOVSX,
        };

        let src = Self::assemble_operand(state, src);

        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(mnemonic)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_movzx(state: &mut State, _: &Function, instruction: &MovZX) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOVZX)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_movsb(state: &mut State, _: &Function, _: &MovSB) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOVSB)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_movsq(state: &mut State, _: &Function, _: &MovSQ) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MOVSQ)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_sar(state: &mut State, _: &Function, instruction: &SAR) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::SAR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cdq(state: &mut State, _: &Function, _: &CDQ) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CDQ)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cwd(state: &mut State, _: &Function, _: &CWD) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CWD)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cqo(state: &mut State, _: &Function, _: &CQO) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CQO)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_xchg(state: &mut State, _: &Function, instruction: &XChg) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::XCHG)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_xadd(state: &mut State, _: &Function, instruction: &XAdd) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::XADD)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_cmpxchg(state: &mut State, _: &Function, instruction: &CmpXChg) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::CMPXCHG)
            .add_operand(src)
            .add_operand(dst)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_int3(state: &mut State, _: &Function, _: &Int3) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::INT3)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_mfence(state: &mut State, _: &Function, _: &MFence) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::MFENCE)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosb(state: &mut State, _: &Function, _: &StoSB) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSB)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosw(state: &mut State, _: &Function, _: &StoSW) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSW)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosd(state: &mut State, _: &Function, _: &StoSD) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSD)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_stosq(state: &mut State, _: &Function, _: &StoSQ) {
        let request = ZydisEncoderRequest::new64(ZydisMnemonic::STOSQ)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_bsf(state: &mut State, _: &Function, instruction: &BSF) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::BSF)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }

    fn assemble_bsr(state: &mut State, _: &Function, instruction: &BSR) {
        let src = instruction.get_src().unwrap();
        let src = Self::assemble_operand(state, src);

        let dst = instruction.get_dst().unwrap();
        let dst = Self::assemble_operand(state, dst);

        let request = ZydisEncoderRequest::new64(ZydisMnemonic::BSR)
            .add_operand(dst)
            .add_operand(src)
            .encode()
            .unwrap();
        state.buffer_add(&request[..]);
    }
}

impl<'a, Alloc: Allocator> Drop for GenericAssembler<Alloc> {
    fn drop(&mut self) {
        while let Some((_, global_symbol)) = self.global_symbols.lock().pop_first() {
            self.allocator.deallocate_writable_buffer(global_symbol);
        }

        while let Some((_, const_global_symbol)) = self.const_global_symbols.lock().pop_first() {
            self.allocator
                .deallocate_read_only_buffer(const_global_symbol);
        }

        while let Some((_, mut entry)) = self.gfp.lock().pop_first() {
            if let Some(trampoline) = entry.take_trampoline() {
                self.allocator.deallocate_executable_buffer(trampoline);
            }

            if let Some(function) = entry.take_function() {
                self.allocator.deallocate_executable_buffer(function);
            }
        }
    }
}

/// Type alias for [`GenericAssembler`] targeting Ahead-of-Time (AoT) compilation.
pub type AOTAssembler = GenericAssembler<NOPAllocator>;
