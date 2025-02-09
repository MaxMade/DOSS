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

use crate::arch::arch;
use crate::assembly::add::Add;
use crate::assembly::and::And;
use crate::assembly::bsf::BSF;
use crate::assembly::bsr::BSR;
use crate::assembly::call::Call;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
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
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::compiler::elf::ELF64Rela;
use crate::compiler::elf::Section;
use crate::compiler::elf::ELF;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::WritableBuffer;
use crate::jit::gfp::Entry;
use crate::jit::jit::JIT;
use crate::jit::nop_allocator::NOPAllocator;
use crate::jit::operand::Mod;
use crate::jit::operand::ModRM;
use crate::jit::operand::Reg;
use crate::jit::operand::SIB;
use crate::jit::prefix::Prefix;
use crate::jit::prefix::REX;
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

            let offset = relocation.get_instruction_offset() + relocation.get_offset();

            let target = match relocation.get_ty() {
                RelocationType::Symbol(symbol_id) => *self.symbols.lock().get(symbol_id).unwrap(),
                RelocationType::Label(label) => {
                    let offset = state.label(label).unwrap();
                    unsafe { addr.byte_add(offset) }
                }
            };

            let value = unsafe { target.offset_from(base) };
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

                let symbol_id = match relocation.get_ty() {
                    RelocationType::Symbol(symbol_id) => symbol_id,
                    RelocationType::Label(_) => {
                        panic!("Unexpected relocation type for initializer of global varible")
                    }
                };

                let addr = *self.symbols.lock().get(&symbol_id).unwrap();
                let buffer = state.buffer_mut();
                buffer[offset..offset + arch::WORD_SIZE]
                    .copy_from_slice(&(addr.as_ptr() as u64).to_le_bytes());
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
        _: &'b Compiler,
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

        let mut states = [state_data, state_bss, state_rodata];

        let mut symbol_map = [symbol_map_data, symbol_map_bss, symbol_map_rodata];

        for (state, _symbol_map) in states.iter_mut().zip(symbol_map.iter_mut()) {
            state.try_resolve(|_state, _relocation| {
                todo!();
            });
        }

        // Add .data section
        elf.add_data_section(states[0].buffer());

        // Add .bss section
        elf.add_bss_section(states[1].buffer());

        // Add .rodata section
        elf.add_rodata_section(states[2].buffer());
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

            let offset = relocation.get_instruction_offset() + relocation.get_offset();

            let target = match relocation.get_ty() {
                RelocationType::Label(label) => state.label(label).unwrap(),
                RelocationType::Symbol(target) => match symbol_map.get(target) {
                    Some(target) => *target,
                    None => {
                        let target = compiler.symbols.get_by_id(*target);

                        let addend = isize::try_from(relocation.get_offset()).unwrap()
                            - isize::try_from(relocation.get_instruction_len()).unwrap();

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

            let value = isize::try_from(target).unwrap() - isize::try_from(base).unwrap();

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
                    Instruction::Lea(lea) => Self::assemble_lea(state, function, lea),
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
                    Instruction::Neg(_) => todo!(),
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
                    Instruction::CmpXChg(_) => todo!(),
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
            Operand::Memory(_) => todo!(),
            Operand::Symbol(symbol) => {
                let relocation = Relocation::data(
                    state.buffer_len(),
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Quad,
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

    fn assemble_register(
        register: &Register,
        is_modrm_reg: bool,
        is_sib_index: bool,
        is_modrm_rm_sib_base: bool,
    ) -> (Reg, Option<REX>, Option<Prefix>) {
        match register {
            Register::RAX => (
                Reg::RaxR8,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RBX => (
                Reg::RbxR11,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RCX => (
                Reg::RcxR9,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RDX => (
                Reg::RdxR10,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RDI => (
                Reg::RdiR15,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RSI => (
                Reg::RsiR14,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RBP => (
                Reg::RbpR13,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RSP => (
                Reg::RspR12,
                Some(REX {
                    w: true,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R8 => (
                Reg::RaxR8,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R9 => (
                Reg::RcxR9,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R10 => (
                Reg::RdxR10,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R11 => (
                Reg::RbxR11,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R12 => (
                Reg::RspR12,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R13 => (
                Reg::RbpR13,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R14 => (
                Reg::RsiR14,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R15 => (
                Reg::RdiR15,
                Some(REX {
                    w: true,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::RIP => panic!("Unable to directly address {}", register),
            Register::RFLAGS => panic!("Unable to directly address {}", register),
            Register::EAX => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::EBX => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::ECX => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::EDX => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::EDI => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::ESI => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::EBP => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::ESP => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R8D => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R9D => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R10D => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R11D => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R12D => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R13D => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R14D => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R15D => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::EIP => panic!("Unable to directly address {}", register),
            Register::EFLAGS => panic!("Unable to directly address {}", register),
            Register::AX => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::BX => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::CX => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::DX => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::DI => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::SI => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::BP => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::SP => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R8W => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R9W => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R10W => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R11W => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R12W => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R13W => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R14W => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R15W => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::IP => panic!("Unable to directly address {}", register),
            Register::FLAGS => panic!("Unable to directly address {}", register),
            Register::AH => todo!(),
            Register::BH => todo!(),
            Register::CH => todo!(),
            Register::DH => todo!(),
            Register::AL => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::BL => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::CL => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::DL => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::SIL => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::DIL => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false && is_modrm_reg,
                    x: false && is_sib_index,
                    b: false && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::BPL => todo!(),
            Register::SPL => todo!(),
            Register::R8B => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R9B => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R10B => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R11B => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R12B => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R13B => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R14B => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
            Register::R15B => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: true && is_modrm_reg,
                    x: true && is_sib_index,
                    b: true && is_modrm_rm_sib_base,
                }),
                None,
            ),
        }
    }

    fn assemble_memory(
        memory: &Memory,
        reg: u8,
    ) -> (
        Option<REX>,
        Option<Prefix>,
        ModRM,
        Option<SIB>,
        Option<Immediate>,
    ) {
        // XXX: Symbols and their associated relocation must be handled by each instruction
        // individually
        if let Some(_) = &memory.symbol {
            panic!("Symbols and their associated relocation must be handled by each instruction individually");
        }

        match (
            &memory.base,
            &memory.index,
            &memory.scale,
            &memory.displacement,
        ) {
            (None, None, _, None) => todo!(),
            (None, None, _, Some(_)) => todo!(),
            (None, Some(_), None, None) => todo!(),
            (None, Some(_), None, Some(_)) => todo!(),
            (None, Some(_), Some(_), None) => todo!(),
            (None, Some(_), Some(_), Some(_)) => todo!(),
            (Some(base), None, _, None) => {
                // XXX: Currently only 8-byte registers are supported as base
                assert!(base.size() == 8);

                let mut mode = Mod::Indirect;

                let (rm, rex, prefix) = Self::assemble_register(base, false, false, true);
                let rex = match rex {
                    Some(rex) => Some(REX {
                        w: false,
                        r: rex.r,
                        x: rex.x,
                        b: rex.b,
                    }),
                    None => None,
                };

                // Check if SIB byte is required!
                let mut sib = None;
                if rm as u8 == 0b100 {
                    let ss = 0b00;
                    let index = 0b100;
                    sib = Some(SIB::new(ss, index, rm as u8));
                }

                // Handle special case: RIP-relative addressing
                let mut displacement = None;
                if rm as u8 == 0b101 {
                    mode = Mod::IndirectDisplacement8;
                    displacement = Some(Immediate::Immediate8(0));
                }

                // Combine RegRM byte
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                return (rex, prefix, modrm, sib, displacement);
            }
            (Some(base), None, _, Some(displacement)) => {
                // XXX: Currently only 8-byte registers are supported as base
                assert!(base.size() == 8);

                let mode = match displacement {
                    Immediate::Immediate8(_) => Mod::IndirectDisplacement8,
                    Immediate::Immediate32(_) => Mod::IndirectDisplacement32,
                    _ => panic!("Unsupported displacement {:?}", displacement),
                };
                let (rm, rex, prefix) = Self::assemble_register(base, false, false, true);
                let rex = match rex {
                    Some(rex) => Some(REX {
                        w: false,
                        r: rex.r,
                        x: rex.x,
                        b: rex.b,
                    }),
                    None => None,
                };

                // Check if SIB byte is required!
                let mut sib = None;
                if rm as u8 == 0b100 {
                    let ss = 0b00;
                    let index = 0b100;
                    sib = Some(SIB::new(ss, index, rm as u8));
                }

                // Combine RegRM byte
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                return (rex, prefix, modrm, sib, Some(*displacement));
            }
            (Some(_), Some(_), None, None) => todo!(),
            (Some(_), Some(_), None, Some(_)) => todo!(),
            (Some(_), Some(_), Some(_), None) => todo!(),
            (Some(base), Some(index), Some(scale), Some(displacement)) => {
                // XXX: Currently only 8-byte registers are supported as base
                assert!(base.size() == 8);

                let mode = match displacement {
                    Immediate::Immediate8(_) => Mod::IndirectDisplacement8,
                    Immediate::Immediate32(_) => Mod::IndirectDisplacement32,
                    _ => panic!("Unsupported displacement {:?}", displacement),
                };

                let rm = 0b100; // Use SIB byte

                let (reg_base, rex_base, prefix_base) =
                    Self::assemble_register(base, false, false, true);
                let rex_base = match rex_base {
                    Some(rex) => Some(REX {
                        w: false,
                        r: rex.r,
                        x: rex.x,
                        b: rex.b,
                    }),
                    None => None,
                };

                let (reg_index, rex_index, prefix_index) =
                    Self::assemble_register(index, false, true, false);
                let rex_index = match rex_index {
                    Some(rex) => Some(REX {
                        w: false,
                        r: rex.r,
                        x: rex.x,
                        b: rex.b,
                    }),
                    None => None,
                };

                let scale = match scale {
                    Scale::Scale1 => 0b00,
                    Scale::Scale2 => 0b01,
                    Scale::Scale4 => 0b10,
                    Scale::Scale8 => 0b11,
                };

                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                // Combine REX byte
                let rex = match (rex_base, rex_index) {
                    (None, None) => None,
                    (None, Some(rex)) | (Some(rex), None) => Some(rex),
                    (Some(rex_base), Some(rex_index)) => Some(REX::merge(rex_base, rex_index)),
                };

                // Combine prefix byte
                let prefix = match (prefix_base, prefix_index) {
                    (None, None) => None,
                    (Some(prefix_base), Some(prefix_index)) => {
                        assert!(prefix_base == prefix_index);
                        Some(prefix_base)
                    }
                    _ => panic!(),
                };

                return (
                    rex,
                    prefix,
                    modrm,
                    Some(SIB::new(scale, reg_index as u8, reg_base as u8)),
                    Some(*displacement),
                );
            }
        };
    }

    fn assemble_binary_operands(
        src: &Operand,
        dst: &Operand,
        opcode: Option<u8>,
    ) -> (
        Option<REX>,
        Option<Prefix>,
        ModRM,
        Option<SIB>,
        Option<Immediate>, /* displacement */
        Option<Immediate>, /* immediate */
    ) {
        match (src, dst) {
            (Operand::Register(src), Operand::Register(dst)) => {
                // Combine RegRM byte
                let mode = Mod::Direct;
                let (reg, src_rex, src_prefix) = Self::assemble_register(src, true, false, false);
                let (rm, dst_rex, dst_prefix) = Self::assemble_register(dst, false, false, true);
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                // Combine REX byte
                let rex = match (src_rex, dst_rex) {
                    (None, None) => None,
                    (None, Some(rex)) | (Some(rex), None) => Some(rex),
                    (Some(src_rex), Some(dst_rex)) => Some(REX::merge(src_rex, dst_rex)),
                };

                let prefix = match (src_prefix, dst_prefix) {
                    (None, None) => None,
                    (Some(_), None) | (None, Some(_)) => {
                        // XXX: Only used by sign extending instructions, can be ignored
                        None
                    }
                    (Some(src_prefix), Some(dst_prefix)) => {
                        assert!(src_prefix == dst_prefix);
                        Some(src_prefix)
                    }
                };

                (rex, prefix, modrm, None, None, None)
            }

            (Operand::Memory(mem), Operand::Immediate(imm))
            | (Operand::Immediate(imm), Operand::Memory(mem)) => {
                let (rex_mem, prefix_mem, modrm, sib, displacement) =
                    Self::assemble_memory(mem, opcode.unwrap());

                // Calculate REX/PREFIX based on immediate src
                let (rex_imm, prefix_imm) = match imm {
                    Immediate::Immediate8(_) => (None, Some(Prefix::OperandSizeOverwrite)),
                    Immediate::Immediate16(_) => (None, Some(Prefix::OperandSizeOverwrite)),
                    Immediate::Immediate32(_) => (None, None),
                    Immediate::Immediate64(_) => (
                        Some(REX {
                            w: true,
                            r: false,
                            x: false,
                            b: false,
                        }),
                        Some(Prefix::OperandSizeOverwrite),
                    ),
                };

                let rex = match (rex_mem, rex_imm) {
                    (None, None) => None,
                    (None, Some(rex_imm)) => Some(rex_imm),
                    (Some(rex_mem), None) => Some(rex_mem),
                    (Some(rex_mem), Some(rex_imm)) => Some(REX::merge(rex_mem, rex_imm)),
                };

                let prefix = match (prefix_mem, prefix_imm) {
                    (None, None) => None,
                    (None, Some(prefix_imm)) => Some(prefix_imm),
                    (Some(prefix_mem), None) => Some(prefix_mem),
                    (Some(prefix_mem), Some(prefix_imm)) => {
                        assert!(prefix_mem == prefix_imm);
                        Some(prefix_mem)
                    }
                };

                (rex, prefix, modrm, sib, displacement, Some(*imm))
            }

            (Operand::Immediate(imm), Operand::Register(reg))
            | (Operand::Register(reg), Operand::Immediate(imm)) => {
                // Combine RegRM byte
                let mode = Mod::Direct;
                let (rm, rex, prefix) = Self::assemble_register(reg, false, false, true);
                let reg = opcode.unwrap();
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                (rex, prefix, modrm, None, None, Some(*imm))
            }

            (Operand::Register(reg), Operand::Memory(mem))
            | (Operand::Memory(mem), Operand::Register(reg)) => {
                // Calculate REX/PREFIX based on source register
                let (reg, rex_reg, prefix_reg) = Self::assemble_register(reg, true, false, false);

                let (rex_mem, prefix_mem, modrm, sib, displacement) =
                    Self::assemble_memory(mem, reg as u8);

                let rex = match (rex_mem, rex_reg) {
                    (None, None) => None,
                    (None, Some(rex_reg)) => Some(rex_reg),
                    (Some(rex_mem), None) => Some(rex_mem),
                    (Some(rex_mem), Some(rex_reg)) => Some(REX::merge(rex_mem, rex_reg)),
                };

                let prefix = match (prefix_mem, prefix_reg) {
                    (None, None) => None,
                    (None, Some(prefix_reg)) => Some(prefix_reg),
                    (Some(prefix_mem), None) => Some(prefix_mem),
                    (Some(prefix_mem), Some(prefix_reg)) => {
                        assert!(prefix_mem == prefix_reg);
                        Some(prefix_mem)
                    }
                };

                (rex, prefix, modrm, sib, displacement, None)
            }

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for binary instruction",
                src, dst
            ),
        }
    }

    fn assemble_push(state: &mut State, function: &Function, push: &Push) {
        let _ = function;

        match push.get_src().unwrap() {
            Operand::Register(register) => {
                // Resolve register
                let (reg, rex, prefix) = Self::assemble_register(register, false, false, true);

                // Write prefix (if necessary)
                if matches!(rex, Some(rex) if rex.b) {
                    state.buffer_add(&[0x41]);
                }

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write opcode
                let opcode = 0x50 + reg as u8;
                state.buffer_add(&[opcode]);
            }
            Operand::Immediate(Immediate::Immediate8(immediate)) => {
                state.buffer_add(&[0x6A]);
                state.buffer_add(&immediate.to_le_bytes());
            }
            Operand::Immediate(Immediate::Immediate16(immediate)) => {
                state.buffer_add(&[0x68]);
                state.buffer_add(&immediate.to_le_bytes());
            }
            Operand::Immediate(Immediate::Immediate32(immediate)) => {
                state.buffer_add(&[0x68]);
                state.buffer_add(&immediate.to_le_bytes());
            }
            Operand::Immediate(Immediate::Immediate64(immediate)) => {
                let immediate = i32::try_from(*immediate).unwrap();
                state.buffer_add(&[0x68]);
                state.buffer_add(&immediate.to_le_bytes());
            }
            Operand::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of PUSH!", operand),
        }
    }

    fn assemble_mov(state: &mut State, function: &Function, mov: &Mov) {
        let _ = function;

        // Resolve operands
        let src = mov.get_src().unwrap();
        let dst = mov.get_dst().unwrap();

        // Handle MOVABS
        if let (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(reg)) =
            (src, dst)
        {
            // Check if immediate is *not* sign extensible
            let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
            if *imm as u64 & mask != mask && *imm as u64 & mask != 0 {
                // Resolve register
                let (reg, rex_reg, prefix_reg) = Self::assemble_register(reg, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix_reg {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX
                let rex = REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                };
                match rex_reg {
                    Some(rex_reg) => state.buffer_add(&[u8::from(REX::merge(rex_reg, rex))]),
                    None => state.buffer_add(&[u8::from(rex)]),
                }

                // Write opcode
                let opcode = 0xB8 + reg as u8;
                state.buffer_add(&[opcode]);

                // Write immediate
                state.buffer_add(&imm.to_le_bytes());
                return;
            }
        }

        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(src, dst, Some(0));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(src), Operand::Register(_)) => {
                let size = src.size();
                if size == 1 {
                    0x88
                } else {
                    0x89
                }
            }
            (Operand::Register(_), Operand::Immediate(_)) => todo!(),

            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0xC7
                } else {
                    todo!();
                }
            }
            (Operand::Immediate(imm), Operand::Register(_))
            | (Operand::Immediate(imm), Operand::Memory(_)) => {
                let size = imm.size();
                if size == 1 {
                    0xC6
                } else {
                    0xC7
                }
            }
            (Operand::Register(src), Operand::Memory(_)) => {
                let size = src.size();
                if size == 1 {
                    0x88
                } else {
                    0x89
                }
            }
            (Operand::Memory(_), Operand::Register(dst)) => {
                let size = dst.size();
                if size == 1 {
                    0x8A
                } else {
                    0x8B
                }
            }
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_sub(state: &mut State, function: &Function, sub: &Sub) {
        let _ = function;

        // Resolve operands
        let src = sub.get_src().unwrap();
        let dst = sub.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(src, dst, Some(5));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                if size == 1 {
                    0x28
                } else {
                    0x29
                }
            }

            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0x81
                } else {
                    todo!();
                }
            }

            (Operand::Immediate(_), Operand::Memory(_))
            | (Operand::Immediate(_), Operand::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_pop(state: &mut State, function: &Function, pop: &Pop) {
        let _ = function;

        match pop.get_dst().unwrap() {
            Operand::Register(register) => {
                // Resolve register
                let (reg, rex, prefix) = Self::assemble_register(register, false, false, true);

                // Write prefix (if necessary)
                if matches!(rex, Some(rex) if rex.b) {
                    state.buffer_add(&[0x41]);
                }

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write opcode
                let opcode = 0x58 + reg as u8;
                state.buffer_add(&[opcode]);
            }
            Operand::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of POP!", operand),
        }
    }

    fn assemble_ret(state: &mut State, function: &Function, ret: &Ret) {
        let _ = function;

        let _ = ret;
        state.buffer_add(&[0xC3]);
    }

    fn assemble_jmp(state: &mut State, function: &Function, jmp: &Jmp) {
        let _ = function;

        let condition: Option<u8> = jmp.get_condition().map(|condition| match condition {
            Condition::A => 0x87,
            Condition::AE => 0x83,
            Condition::B => 0x82,
            Condition::BE => 0x86,
            Condition::C => 0x82,
            Condition::E => 0x84,
            Condition::G => 0x8F,
            Condition::GE => 0x8D,
            Condition::L => 0x8C,
            Condition::LE => 0x8E,
            Condition::NC => 0x83,
            Condition::NE => 0x85,
            Condition::NG => 0x8E,
            Condition::NGE => 0x8C,
            Condition::NL => 0x8D,
            Condition::NLE => 0x8F,
            Condition::NO => 0x81,
            Condition::NP => 0x8B,
            Condition::NS => 0x89,
            Condition::NZ => 0x85,
            Condition::O => 0x80,
            Condition::PE => 0x8A,
            Condition::PO => 0x8B,
            Condition::S => 0x88,
            Condition::Z => 0x84,
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
        });

        match (condition, jmp.get_src().unwrap()) {
            (None, Operand::Register(_)) => todo!(),
            (None, Operand::Immediate(Immediate::Immediate64(_))) => todo!(),
            (None, Operand::Immediate(_)) => todo!(),
            (None, Operand::Memory(_)) => todo!(),
            (None, Operand::Label(label)) => {
                // Use 32bit displacement, just to be sure ;-)
                // Encoding: E9 aa bb cc dd
                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    5,
                    1,
                    RelocationType::Label(*label),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);
                state.buffer_add(&[0xE9, 0x00, 0x00, 0x00, 0x00]);
            }
            (None, Operand::Symbol(_)) => todo!(),
            (Some(_), Operand::Register(_)) => todo!(),
            (Some(_), Operand::Immediate(Immediate::Immediate64(_))) => todo!(),
            (Some(_), Operand::Immediate(_)) => todo!(),
            (Some(_), Operand::Memory(_)) => todo!(),
            (Some(condition), Operand::Label(label)) => {
                // Use 32bit displacement, just to be sure ;-)
                // Encoding: 0F XX aa bb cc dd
                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    6,
                    2,
                    RelocationType::Label(*label),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);
                state.buffer_add(&[0x0F]);
                state.buffer_add(&[condition]);
                state.buffer_add(&[0x00, 0x00, 0x00, 0x00]);
            }
            (Some(_), Operand::Symbol(_)) => todo!(),
            (None, operand) => panic!("Did not expect {} as input operand of JMP!", operand),
            (Some(condition), operand) => panic!(
                "Did not expect {} as input operand of J{}!",
                operand, condition
            ),
        }
    }

    fn assemble_cmp(state: &mut State, function: &Function, cmp: &Cmp) {
        let _ = function;

        let left_src = cmp.get_left_src();
        let right_src = cmp.get_right_src();
        let size = right_src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(right_src, left_src, Some(7));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (right_src, left_src) {
            (Operand::Register(_), Operand::Register(_)) => {
                if size == 1 {
                    0x38
                } else {
                    0x39
                }
            }

            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0x81
                } else {
                    todo!();
                }
            }

            (Operand::Immediate(_), Operand::Memory(_))
            | (Operand::Immediate(_), Operand::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected left source operand ({}) and right source operand ({}) combination for CMP instruction",
                left_src, right_src
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_setcc(state: &mut State, function: &Function, setcc: &SetCC) {
        let _ = function;

        let condition = match setcc.get_condition().unwrap() {
            Condition::A => 0x97,
            Condition::AE => 0x93,
            Condition::B => 0x92,
            Condition::BE => 0x96,
            Condition::C => 0x92,
            Condition::E => 0x94,
            Condition::G => 0x9F,
            Condition::GE => 0x9D,
            Condition::L => 0x9C,
            Condition::LE => 0x9E,
            Condition::NC => 0x93,
            Condition::NE => 0x95,
            Condition::NG => 0x9E,
            Condition::NGE => 0x9C,
            Condition::NL => 0x9D,
            Condition::NLE => 0x9F,
            Condition::NO => 0x91,
            Condition::NP => 0x9B,
            Condition::NS => 0x99,
            Condition::NZ => 0x95,
            Condition::O => 0x90,
            Condition::PE => 0x9A,
            Condition::PO => 0x9B,
            Condition::S => 0x98,
            Condition::Z => 0x94,
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
        };

        match setcc.get_dst().unwrap() {
            Operand::Register(register) => {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(register, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                state.buffer_add(&[0x0f]);

                // Write Condition
                state.buffer_add(&[condition]);

                let modrm = ModRM::new(Mod::Direct as u8, 0, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);
            }
            Operand::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of POP!", operand),
        }
    }

    fn assemble_add(state: &mut State, function: &Function, add: &Add) {
        let _ = function;

        // Resolve operands
        let src = add.get_src().unwrap();
        let dst = add.get_dst().unwrap();
        let size = dst.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(src, dst, Some(0));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                if size == 1 {
                    0x00
                } else {
                    0x01
                }
            }
            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0x81
                } else {
                    todo!();
                }
            }

            (Operand::Immediate(_), Operand::Memory(_))
            | (Operand::Immediate(_), Operand::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_cmov(state: &mut State, function: &Function, cmov: &CMov) {
        let _ = function;

        // Resolve condition
        let condition: u8 = match cmov.get_condition().unwrap() {
            Condition::A => 0x47,
            Condition::AE => 0x43,
            Condition::B => 0x42,
            Condition::BE => 0x46,
            Condition::C => 0x42,
            Condition::E => 0x44,
            Condition::G => 0x4F,
            Condition::GE => 0x4D,
            Condition::L => 0x4C,
            Condition::LE => 0x4E,
            Condition::NC => 0x43,
            Condition::NE => 0x45,
            Condition::NG => 0x4E,
            Condition::NGE => 0x4C,
            Condition::NL => 0x4D,
            Condition::NLE => 0x4F,
            Condition::NO => 0x41,
            Condition::NP => 0x4B,
            Condition::NS => 0x49,
            Condition::NZ => 0x45,
            Condition::O => 0x40,
            Condition::PE => 0x4A,
            Condition::PO => 0x4B,
            Condition::S => 0x48,
            Condition::Z => 0x44,
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
        };

        // Resolve operands
        let src = cmov.get_src().unwrap();
        let dst = cmov.get_dst().unwrap();
        assert!(src.size() == dst.size());
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(dst, src, Some(0));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        state.buffer_add(&[0x0F]);

        // Write condition
        state.buffer_add(&[condition]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_call(state: &mut State, function: &Function, call: &Call) {
        let _ = function;
        match call.get_target() {
            Operand::Register(register) => {
                let (rm, rex, prefix) = Self::assemble_register(register, false, false, true);
                let modrm = ModRM::new(Mod::Direct as u8, 2, rm as u8);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                state.buffer_add(&[0xFF]);

                // Write modrm
                state.buffer_add(&[u8::from(modrm)]);
            }
            Operand::Immediate(Immediate::Immediate64(_)) => todo!(),
            Operand::Immediate(_) => todo!(),
            Operand::Memory(_) => todo!(),
            Operand::Symbol(symbol) => {
                // Add internal relocation
                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    5,
                    1,
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                // Use 32bit displacement, just to be sure ;-)
                // Encoding: E8 aa bb cc dd
                state.buffer_add(&[0xE8, 0x00, 0x00, 0x00, 0x00]);
            }
            target => panic!("Unexpected target ({}) for CALL instruction", target),
        }
    }

    fn assemble_shl(state: &mut State, function: &Function, shl: &SHL) {
        let _ = function;

        // Resolve operands
        let src = shl.get_src().unwrap();
        let dst = shl.get_dst().unwrap();
        let size = src.size();

        match (src, dst) {
            (Operand::Register(src), Operand::Register(dst))
                if Register::in_group(*src, Register::RCX) =>
            {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xD2 } else { 0xD3 };
                state.buffer_add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 4, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);
            }
            (Operand::Immediate(_), Operand::Memory(_)) => todo!(),
            (Operand::Immediate(imm), Operand::Register(reg)) => {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(reg, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xC0 } else { 0xC1 };
                state.buffer_add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 4, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);

                // Write immeidate
                let immediate = match imm {
                    Immediate::Immediate8(imm) => *imm as u8,
                    Immediate::Immediate16(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate32(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate64(imm) => i8::try_from(*imm).unwrap() as u8,
                };
                state.buffer_add(&[immediate]);
            }
            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for SHL instruction",
                src, dst
            ),
        };
    }

    fn assemble_shr(state: &mut State, function: &Function, shr: &SHR) {
        let _ = function;

        // Resolve operands
        let src = shr.get_src().unwrap();
        let dst = shr.get_dst().unwrap();
        let size = dst.size();

        match (src, dst) {
            (Operand::Register(src), Operand::Register(dst))
                if Register::in_group(*src, Register::RCX) =>
            {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xD2 } else { 0xD3 };
                state.buffer_add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 5, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);
            }
            (Operand::Immediate(_), Operand::Memory(_)) => todo!(),
            (Operand::Immediate(imm), Operand::Register(dst)) => {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xC0 } else { 0xC1 };
                state.buffer_add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 5, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);

                // Write immeidate
                let immediate = match imm {
                    Immediate::Immediate8(imm) => *imm as u8,
                    Immediate::Immediate16(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate32(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate64(imm) => i8::try_from(*imm).unwrap() as u8,
                };
                state.buffer_add(&[immediate]);
            }
            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for SHL instruction",
                src, dst
            ),
        };
    }

    fn assemble_imul(state: &mut State, function: &Function, imul: &IMul) {
        let _ = function;

        let src = imul.get_src().unwrap();
        let dst = imul.get_dst().unwrap();
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                // Resolve operands
                let (rex, prefix, modrm, sib, _, _) =
                    Self::assemble_binary_operands(dst, src, Some(0));

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                state.buffer_add(&[0x0F, 0xAF]);

                // Write ModRM
                state.buffer_add(&[u8::from(modrm)]);

                // Write sib (if any)
                if let Some(sib) = sib {
                    state.buffer_add(&[u8::from(sib)]);
                }
            }
            (Operand::Immediate(src), Operand::Register(_)) => {
                // Resolve operands
                let (rex, prefix, modrm, sib, _, _) =
                    Self::assemble_binary_operands(dst, dst, Some(0));

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = match src.size() {
                    1 => 0x6B,
                    _ => 0x69,
                };
                state.buffer_add(&[opcode]);

                // Write ModRM
                state.buffer_add(&[u8::from(modrm)]);

                // Write sib (if any)
                if let Some(sib) = sib {
                    state.buffer_add(&[u8::from(sib)]);
                }

                // Write immediate
                match src {
                    Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                    Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                    Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                    Immediate::Immediate64(immediate) => {
                        let immediate = i32::try_from(*immediate).unwrap();
                        state.buffer_add(&immediate.to_le_bytes());
                    }
                }
            }
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
    }

    fn assemble_div(state: &mut State, function: &Function, div: &Div) {
        let _ = function;

        let src = div.get_src().unwrap();
        match src {
            Operand::Register(register) => {
                let (rm, rex, prefix) = Self::assemble_register(register, true, false, false);
                let modrm = ModRM::new(0b11, 6, rm as u8);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                if register.size() == 1 {
                    state.buffer_add(&[0xF6])
                } else {
                    state.buffer_add(&[0xF7])
                };

                // Write ModRM
                state.buffer_add(&[u8::from(modrm)]);
            }
            Operand::Memory(_) => todo!(),
            _ => panic!("Unexpected divisor ({}) for DIV instruction", src),
        };
    }

    fn assemble_idiv(state: &mut State, function: &Function, idiv: &IDiv) {
        let _ = function;

        let src = idiv.get_src().unwrap();
        match src {
            Operand::Register(register) => {
                let (rm, rex, prefix) = Self::assemble_register(register, true, false, false);
                let modrm = ModRM::new(0b11, 7, rm as u8);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                if register.size() == 1 {
                    state.buffer_add(&[0xF6])
                } else {
                    state.buffer_add(&[0xF7])
                };

                // Write ModRM
                state.buffer_add(&[u8::from(modrm)]);
            }
            Operand::Memory(_) => todo!(),
            _ => panic!("Unexpected divisor ({}) for DIV instruction", src),
        };
    }

    fn assemble_and(state: &mut State, function: &Function, and: &And) {
        let _ = function;

        // Resolve operands
        let src = and.get_src().unwrap();
        let dst = and.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(src, dst, Some(4));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                if size == 1 {
                    0x20
                } else {
                    0x21
                }
            }

            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0x81
                } else {
                    todo!();
                }
            }

            (Operand::Immediate(_), Operand::Memory(_))
            | (Operand::Immediate(_), Operand::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_or(state: &mut State, function: &Function, or: &Or) {
        let _ = function;

        // Resolve operands
        let src = or.get_src().unwrap();
        let dst = or.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(src, dst, Some(1));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                if size == 1 {
                    0x08
                } else {
                    0x09
                }
            }

            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0x81
                } else {
                    todo!();
                }
            }

            (Operand::Immediate(_), Operand::Memory(_))
            | (Operand::Immediate(_), Operand::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_xor(state: &mut State, function: &Function, xor: &Xor) {
        let _ = function;

        // Resolve operands
        let src = xor.get_src().unwrap();
        let dst = xor.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            Self::assemble_binary_operands(src, dst, Some(6));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                if size == 1 {
                    0x30
                } else {
                    0x31
                }
            }

            (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Memory(_))
            | (Operand::Immediate(Immediate::Immediate64(imm)), Operand::Register(_)) => {
                // Check if immediate is sign extensible
                let mask: u64 = 0xff_ff_ff_ff_80_00_00_00;
                if *imm as u64 & mask == mask || *imm as u64 & mask == 0 {
                    immediate = Some(Immediate::Immediate32(*imm as i32));
                    0x81
                } else {
                    todo!();
                }
            }

            (Operand::Immediate(_), Operand::Memory(_))
            | (Operand::Immediate(_), Operand::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_lea(state: &mut State, function: &Function, lea: &Lea) {
        let _ = function;

        let src = lea.get_src().unwrap();
        let dst = lea.get_dst().unwrap();

        match (src, dst) {
            (Operand::Symbol(symbol), Operand::Register(register))
            | (
                Operand::Memory(Memory {
                    size: _,
                    base: None,
                    symbol: Some(symbol),
                    index: None,
                    scale: _,
                    displacement: None,
                }),
                Operand::Register(register),
            ) => {
                // Prepare location Encoding 8D XX aa bb cc dd
                let (reg, rex, prefix) = Self::assemble_register(register, true, false, false);
                let modrm = ModRM::new(0b00, reg as u8, 0b101);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Add internal relocation
                let relocation = Relocation::text(
                    state.get_buffer().len(),
                    6,
                    2,
                    RelocationType::Symbol(symbol.id()),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                // Write opcode
                state.buffer_add(&[0x8D]);

                // Write ModRM
                state.buffer_add(&[u8::from(modrm)]);

                // Write displacement
                state.buffer_add(&[0x00, 0x00, 0x00, 0x00]);
            }
            (Operand::Memory(_), Operand::Register(_)) => {
                let (rex, prefix, modrm, sib, displacement, immediate) =
                    Self::assemble_binary_operands(src, dst, None);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                state.buffer_add(&[0x8D]);

                // Write ModRM
                state.buffer_add(&[u8::from(modrm)]);

                // Write sib (if any)
                if let Some(sib) = sib {
                    state.buffer_add(&[u8::from(sib)]);
                }

                // Write displacement (if any)
                if let Some(displacement) = displacement {
                    match displacement {
                        Immediate::Immediate8(displacement) => {
                            state.buffer_add(&displacement.to_le_bytes())
                        }
                        Immediate::Immediate16(displacement) => {
                            state.buffer_add(&displacement.to_le_bytes())
                        }
                        Immediate::Immediate32(displacement) => {
                            state.buffer_add(&displacement.to_le_bytes())
                        }
                        Immediate::Immediate64(displacement) => {
                            state.buffer_add(&displacement.to_le_bytes())
                        }
                    }
                }

                // Write immediate (if any)
                if let Some(immediate) = immediate {
                    match immediate {
                        Immediate::Immediate8(immediate) => {
                            state.buffer_add(&immediate.to_le_bytes())
                        }
                        Immediate::Immediate16(immediate) => {
                            state.buffer_add(&immediate.to_le_bytes())
                        }
                        Immediate::Immediate32(immediate) => {
                            state.buffer_add(&immediate.to_le_bytes())
                        }
                        Immediate::Immediate64(immediate) => {
                            state.buffer_add(&immediate.to_le_bytes())
                        }
                    }
                }
            }
            _ => panic!(
                "Did not expect src ({}) and dst ({}) operand combination for LEA",
                src, dst
            ),
        }
    }

    fn assemble_movsx(state: &mut State, function: &Function, movsx: &MovSX) {
        let _ = function;

        // Resolve operands
        let src = movsx.get_src().unwrap();
        let dst = movsx.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(dst, src, None);

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_))
            | (Operand::Register(_), Operand::Memory(_)) => match (src.size(), dst.size()) {
                (1, 2) | (1, 4) | (1, 8) => state.buffer_add(&[0x0F, 0xBE]),
                (2, 4) | (2, 8) => state.buffer_add(&[0x0F, 0xBF]),
                (4, 8) => state.buffer_add(&[0x63]),
                (src_size, dst_size) => panic!(
                    "Unexpected src size ({}) and dst size ({}) combination for MOVSX instruction",
                    src_size, dst_size
                ),
            },
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOVSX instruction",
                src, dst
            ),
        };

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_movzx(state: &mut State, function: &Function, movzx: &MovZX) {
        let _ = function;

        // Resolve operands
        let src = movzx.get_src().unwrap();
        let dst = movzx.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(dst, src, None);

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_))
            | (Operand::Register(_), Operand::Memory(_)) => match (src.size(), dst.size()) {
                (1, 2) | (1, 4) | (1, 8) => state.buffer_add(&[0x0F, 0xB6]),
                (2, 4) | (2, 8) => state.buffer_add(&[0x0F, 0xB7]),
                (src_size, dst_size) => panic!(
                    "Unexpected src size ({}) and dst size ({}) combination for MOVZX instruction",
                    src_size, dst_size
                ),
            },
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOVZX instruction",
                src, dst
            ),
        };

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_movsb(state: &mut State, function: &Function, _: &MovSB) {
        let _ = function;

        state.buffer_add(&[0xa4]);
    }

    fn assemble_movsq(state: &mut State, function: &Function, _: &MovSQ) {
        let _ = function;

        state.buffer_add(&[0x48, 0xa5]);
    }

    fn assemble_sar(state: &mut State, function: &Function, sar: &SAR) {
        let _ = function;

        // Resolve operands
        let src = sar.get_src().unwrap();
        let dst = sar.get_dst().unwrap();
        let size = src.size();

        match (src, dst) {
            (Operand::Register(src), Operand::Register(dst))
                if Register::in_group(*src, Register::RCX) =>
            {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xD2 } else { 0xD3 };
                state.buffer_add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 7, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);
            }
            (Operand::Immediate(src), Operand::Register(dst)) => {
                // Resolve register
                let (rm, rex, prefix) = Self::assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.buffer_add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.buffer_add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xC0 } else { 0xC1 };
                state.buffer_add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 7, rm as u8);
                state.buffer_add(&[u8::from(modrm)]);

                // Write immediate
                match src {
                    Immediate::Immediate8(src) => state.buffer_add(&src.to_le_bytes()),
                    Immediate::Immediate16(src) => {
                        state.buffer_add(&i8::try_from(*src).unwrap().to_le_bytes())
                    }
                    Immediate::Immediate32(src) => {
                        state.buffer_add(&i8::try_from(*src).unwrap().to_le_bytes())
                    }
                    Immediate::Immediate64(src) => {
                        state.buffer_add(&i8::try_from(*src).unwrap().to_le_bytes())
                    }
                }
            }
            (Operand::Immediate(_), Operand::Memory(_)) => todo!(),
            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for SHL instruction",
                src, dst
            ),
        };
    }

    fn assemble_cdq(state: &mut State, function: &Function, _: &CDQ) {
        let _ = function;

        state.buffer_add(&[0x99]);
    }

    fn assemble_cwd(state: &mut State, function: &Function, _: &CWD) {
        let _ = function;

        state.buffer_add(&[0x99]);
    }

    fn assemble_cqo(state: &mut State, function: &Function, _: &CQO) {
        let _ = function;

        state.buffer_add(&[0x48, 0x99]);
    }

    fn assemble_xchg(state: &mut State, function: &Function, xchg: &XChg) {
        let _ = function;

        // Resolve operands
        let src = xchg.get_src().unwrap();
        let dst = xchg.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(src, dst, None);
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(reg), Operand::Memory(_))
            | (Operand::Memory(_), Operand::Register(reg)) => {
                if reg.size() == 1 {
                    0x86
                } else {
                    0x87
                }
            }
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(&[opcode]);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }
    }

    fn assemble_xadd(state: &mut State, function: &Function, xadd: &XAdd) {
        let _ = function;

        // Resolve operands
        let src = xadd.get_src().unwrap();
        let dst = xadd.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(src, dst, None);
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operand::Register(reg), Operand::Memory(_))
            | (Operand::Memory(_), Operand::Register(reg)) => {
                if reg.size() == 1 {
                    &[0x0f, 0xc0]
                } else {
                    &[0x0f, 0xc1]
                }
            }
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };
        state.buffer_add(opcode);

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }
    }

    fn assemble_int3(state: &mut State, function: &Function, _: &Int3) {
        let _ = function;

        state.buffer_add(&[0xCC]);
    }

    fn assemble_mfence(state: &mut State, function: &Function, _: &MFence) {
        let _ = function;

        state.buffer_add(&[0x0F, 0xAE, 0xF0]);
    }

    fn assemble_stosb(state: &mut State, function: &Function, _: &StoSB) {
        let _ = function;

        state.buffer_add(&[0xAA]);
    }

    fn assemble_stosw(state: &mut State, function: &Function, _: &StoSW) {
        let _ = function;

        state.buffer_add(&[0xAB]);
    }

    fn assemble_stosd(state: &mut State, function: &Function, _: &StoSD) {
        let _ = function;

        state.buffer_add(&[0xAB]);
    }

    fn assemble_stosq(state: &mut State, function: &Function, _: &StoSQ) {
        let _ = function;

        state.buffer_add(&[0x48, 0xAB]);
    }

    fn assemble_bsf(state: &mut State, function: &Function, bsf: &BSF) {
        let _ = function;

        // Resolve operands
        let src = bsf.get_src().unwrap();
        let dst = bsf.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(dst, src, Some(0));
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                state.buffer_add(&[0x0F, 0xBC]);
            }

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_bsr(state: &mut State, function: &Function, bsr: &BSR) {
        let _ = function;

        // Resolve operands
        let src = bsr.get_src().unwrap();
        let dst = bsr.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            Self::assemble_binary_operands(dst, src, Some(0));
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.buffer_add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.buffer_add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                state.buffer_add(&[0x0F, 0xBD]);
            }

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };

        // Write ModRM
        state.buffer_add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.buffer_add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate16(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate32(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
                Immediate::Immediate64(displacement) => {
                    state.buffer_add(&displacement.to_le_bytes())
                }
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.buffer_add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.buffer_add(&immediate.to_le_bytes()),
            }
        }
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
