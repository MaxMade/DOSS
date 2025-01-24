//! x86_64 Assembler

use core::alloc::Layout;
use core::error::Error;
use core::ffi::c_void;
use core::fmt::Debug;
use core::fmt::Display;
use core::ptr::NonNull;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::allocator::ExecutableBuffer;
use crate::assembler::allocator::ReadOnlyBuffer;
use crate::assembler::allocator::WritableBuffer;
use crate::assembler::operand::Mod;
use crate::assembler::operand::ModRM;
use crate::assembler::operand::Reg;
use crate::assembler::operand::SIB;
use crate::assembler::prefix::Prefix;
use crate::assembler::prefix::REX;
use crate::assembler::relocation::Relocation;
use crate::assembler::relocation::RelocationType;
use crate::assembler::relocation::RelocationWidth;
use crate::assembler::state::State;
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
use crate::assembly::xchg::XChg;
use crate::assembly::xor::Xor;
use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::Symbol;
use crate::compiler::symbol::SymbolID;
use crate::debug::elf::ELF64Rela;
use crate::debug::elf::ELF;
use crate::debug::gdb::GDBInterface;
use crate::passes::manager::PassManager;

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
pub trait Assembler<A: Allocator>: Debug {
    /// Create a new [`Assembler`] using the given [`Allocator`].
    fn new(allocator: A) -> Self;

    /// Add an external symbol.
    ///
    /// # Panics
    ///
    /// If a symbol with the given `id` already exists, this function will [`panic`].
    fn add_external_symbol(&mut self, id: SymbolID, addr: NonNull<c_void>);

    /// Prepare global variables.
    ///
    /// Prior to the actual assembling process, the location (address) of every global variable
    /// must be fixed. [`prepare_global_variables`](Assembler::prepare_global_variables) will allocate and
    /// initialize the required memory.
    ///
    /// As the global variables may be initialized with function pointers, the respective address
    /// must be known at the point in time. Therefore,
    /// [`prepare_function_table`](Assembler::prepare_function_table`) must be used beforehand,
    /// otherwise `panic` may be triggered.
    fn prepare_global_variables<'a, Iter: Iterator<Item = &'a GlobalVariable>>(
        &mut self,
        global_variables: Iter,
    ) -> Result<(), AssemblerError>;

    /// Prepare global function table.
    ///
    /// To provide seamless compiling/updating mechanism for the
    /// [`Compiler`], every [`Function`] is address using a separate
    /// entry in the **global function pointer table** (*GFP*) which will be allocated and
    /// initialized by [`prepare_function_table`](Assembler::prepare_function_table`).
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
    ) -> Result<(), AssemblerError>;

    /// Try to compile a [`Function`].
    fn assemble_function(&mut self, function: &Function) -> Result<(), AssemblerError>;

    /// Get pointer to **Function Pointer Table** entry corrosponding to `id`.
    ///
    /// # Panics
    ///
    /// `id` must refer to a valid function symbol, otherwise `panic` will be triggered.
    fn get_function(&self, id: SymbolID) -> NonNull<c_void>;

    /// Try to generate ELF file for [`SymbolID`].
    fn as_elf<Asm>(&self, compiler: &Compiler<A, Asm>, id: SymbolID) -> Option<ELF>
    where
        Asm: Assembler<A>,
        Self: Sized;
}

/// Generic x86_64 Assembler implementing [`Allocator`].
///
/// The [`GenericAssembler`] is intended as teh base
#[derive(Debug)]
pub struct GenericAssembler<A: Allocator> {
    allocator: A,
    symbols: BTreeMap<SymbolID, NonNull<c_void>>,
    gfp: Option<ExecutableBuffer>,

    global_symbols: BTreeMap<SymbolID, WritableBuffer>,

    const_global_symbols: BTreeMap<SymbolID, ReadOnlyBuffer>,

    functions: BTreeMap<SymbolID, ExecutableBuffer>,

    gdb_interface: GDBInterface,

    relocations: BTreeMap<SymbolID, BTreeSet<(SymbolID, ELF64Rela)>>,
}

impl<A: Allocator> Assembler<A> for GenericAssembler<A> {
    fn new(allocator: A) -> Self {
        Self {
            allocator,
            symbols: BTreeMap::new(),
            gfp: None,
            global_symbols: BTreeMap::new(),
            const_global_symbols: BTreeMap::new(),
            functions: BTreeMap::new(),
            gdb_interface: GDBInterface::new(),
            relocations: BTreeMap::new(),
        }
    }

    fn add_external_symbol(&mut self, id: SymbolID, addr: NonNull<c_void>) {
        if let Some(prev) = self.symbols.get(&id) {
            panic!(
                "Unable to overwrite {}! Previous address {:p}, new address: {:p}",
                id, prev, addr
            );
        }

        let prev = self.symbols.insert(id, addr);
        assert!(prev.is_none());
    }

    fn prepare_global_variables<'a, Iter: Iterator<Item = &'a GlobalVariable>>(
        &mut self,
        global_variables: Iter,
    ) -> Result<(), AssemblerError> {
        log::trace!("Assembling global variables");

        for global_variable in global_variables {
            if global_variable.external() {
                continue;
            }

            // Step 1: Allocate memory
            let size = global_variable.size();
            let alignment = global_variable.alignment();
            let constant = global_variable.constant();
            let layout = Layout::from_size_align(size, alignment).unwrap();
            let mut buffer = match constant {
                true => match self.allocator.allocate_read_only_buffer(layout) {
                    Ok(buffer) => buffer,
                    Err(error) => {
                        log::error!(
                            "Unable to allocate buffer for {}: {}",
                            global_variable,
                            error
                        );
                        return Err(error);
                    }
                },
                false => match self.allocator.allocate_read_write_buffer(layout) {
                    Ok(buffer) => buffer,
                    Err(error) => {
                        log::error!(
                            "Unable to allocate buffer for {}: {}",
                            global_variable,
                            error
                        );
                        return Err(error);
                    }
                },
            };
            self.symbols
                .insert(global_variable.id(), buffer.get_start());
            log::trace!("Allocated {} for {}", buffer, global_variable);

            // Step 2: Fill uninitialized memory with known pattern
            //
            // XXX: Must be a single byte instruction to fit into buffer on any occasion! See
            // limitations the used fill function.
            let fill_pattern: &[u8] = &[0xaa];
            buffer.fill(fill_pattern);

            // Step 3: Initialize global_symbols
            self.initialize_global_symbol(
                global_variable,
                global_variable.initializer(),
                &mut buffer,
            );

            // Step 4: Register symbol at GDB
            self.gdb_interface.register_global_symbol(
                global_variable.identifier(),
                true,
                global_variable.constant(),
                buffer.get_start(),
                buffer.get_size(),
            );

            // Step 5: Commit changes
            if constant {
                let buffer = self.allocator.promote_read_only(buffer);
                let previous = self
                    .const_global_symbols
                    .insert(global_variable.id(), buffer);
                assert!(previous.is_none());
            } else {
                let previous = self.global_symbols.insert(global_variable.id(), buffer);
                assert!(previous.is_none());
            }
        }

        Ok(())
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
        let _ = functions;
        let _ = compiler;
        let _ = pass_manager;
        let _ = compile;

        panic!("The GenericAssembler does not prepare the global function pointer table! Instead implement a specialized Assembler which wraps around the GenericAssembler.")
    }

    fn assemble_function(&mut self, function: &Function) -> Result<(), AssemblerError> {
        log::trace!("Assembling function \"{}\"", function.identifier());

        // Step 1: Assemble function instruction-wise
        let mut state = State::new();
        let symbol = function.symbol();
        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                let start = state.get_buffer().len();

                if let Some(prefix) = instruction.get_prefix() {
                    state.add(&[u8::from(Prefix::from(prefix))]);
                };

                match instruction {
                    Instruction::Label(label) => state.add_label(*label),
                    Instruction::Add(add) => self.assemble_add(&mut state, function, add),
                    Instruction::And(and) => self.assemble_and(&mut state, function, and),
                    Instruction::Call(call) => self.assemble_call(&mut state, function, call),
                    Instruction::Cmp(cmp) => self.assemble_cmp(&mut state, function, cmp),
                    Instruction::CWD(cwd) => self.assemble_cwd(&mut state, function, cwd),
                    Instruction::CDQ(cdq) => self.assemble_cdq(&mut state, function, cdq),
                    Instruction::CQO(cqo) => self.assemble_cqo(&mut state, function, cqo),
                    Instruction::Div(div) => self.assemble_div(&mut state, function, div),
                    Instruction::IDiv(idiv) => self.assemble_idiv(&mut state, function, idiv),
                    Instruction::IMul(imul) => self.assemble_imul(&mut state, function, imul),
                    Instruction::Jmp(jmp) => self.assemble_jmp(&mut state, function, jmp),
                    Instruction::Int(_) => todo!(),
                    Instruction::Int0(_) => todo!(),
                    Instruction::Int1(_) => todo!(),
                    Instruction::Int3(int3) => self.assemble_int3(&mut state, function, int3),
                    Instruction::Lea(lea) => self.assemble_lea(&mut state, function, lea),
                    Instruction::MFence(fence) => self.assemble_mfence(&mut state, function, fence),
                    Instruction::Mov(mov) => self.assemble_mov(&mut state, function, mov),
                    Instruction::MovSX(movsx) => self.assemble_movsx(&mut state, function, movsx),
                    Instruction::MovZX(movzx) => self.assemble_movzx(&mut state, function, movzx),
                    Instruction::CMov(cmov) => self.assemble_cmov(&mut state, function, cmov),
                    Instruction::MovSB(movsb) => self.assemble_movsb(&mut state, function, movsb),
                    Instruction::MovSW(_) => todo!(),
                    Instruction::MovSD(_) => todo!(),
                    Instruction::MovSQ(movsq) => self.assemble_movsq(&mut state, function, movsq),
                    Instruction::StoSB(stosb) => self.assemble_stosb(&mut state, function, stosb),
                    Instruction::StoSW(stosw) => self.assemble_stosw(&mut state, function, stosw),
                    Instruction::StoSD(stosd) => self.assemble_stosd(&mut state, function, stosd),
                    Instruction::StoSQ(stosq) => self.assemble_stosq(&mut state, function, stosq),
                    Instruction::Or(or) => self.assemble_or(&mut state, function, or),
                    Instruction::Xor(xor) => self.assemble_xor(&mut state, function, xor),
                    Instruction::Neg(_) => todo!(),
                    Instruction::Pop(pop) => self.assemble_pop(&mut state, function, pop),
                    Instruction::Push(push) => self.assemble_push(&mut state, function, push),
                    Instruction::Ret(ret) => self.assemble_ret(&mut state, function, ret),
                    Instruction::Sub(sub) => self.assemble_sub(&mut state, function, sub),
                    Instruction::SAL(_) => todo!(),
                    Instruction::SAR(sar) => self.assemble_sar(&mut state, function, sar),
                    Instruction::SetCC(setcc) => self.assemble_setcc(&mut state, function, setcc),
                    Instruction::SHL(shl) => self.assemble_shl(&mut state, function, shl),
                    Instruction::SHR(shr) => self.assemble_shr(&mut state, function, shr),
                    Instruction::XChg(xchg) => self.assemble_xchg(&mut state, function, xchg),
                    Instruction::XAdd(_) => todo!(),
                    Instruction::CmpXChg(_) => todo!(),
                    Instruction::Nop(_) => { /* Nothing to do here! */ }
                    Instruction::BSF(bsf) => self.assemble_bsf(&mut state, function, bsf),
                    Instruction::BSR(bsr) => self.assemble_bsr(&mut state, function, bsr),
                }

                let end = state.get_buffer().len();
                log::trace!(
                    "Assembled '{}' to {:02x?}",
                    instruction,
                    &state.get_buffer()[start..end]
                );
            }
        }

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

        // Step 2.2: Copy internal buffer to buffer
        fn_buffer.write_bytes(state.get_buffer());

        // Step 2.3: Replace all relocation using labels to ones with absolute addresses.
        state.resolve_local_relocations(fn_buffer.get_start());

        // Step 2.4: Apply relocations
        for relocation in state.relocations() {
            if let Err(error) = relocation.resolve(&mut fn_buffer) {
                log::error!("Unable to resolve relocation {}: {}", relocation, error);
                return Err(error);
            }
        }

        // Step 2.5: Register symbol at GDB
        self.gdb_interface.register_function(
            function.identifier(),
            true,
            fn_buffer.get_start(),
            fn_buffer.get_size(),
        );

        // Step 2.6: Commit changes
        let fn_buffer = self.allocator.promote_executable(fn_buffer);
        let fn_ptr = fn_buffer.get_start();
        let previous = self.functions.insert(symbol.id(), fn_buffer);
        assert!(previous.is_none());

        //
        // Step 3: Update global function pointer table
        //
        let gfp = self.gfp.take().unwrap();
        let mut gfp_buffer = self.allocator.demote_from_executable(gfp);
        let gfp_entry_ptr = self.symbols.get(&symbol.id()).unwrap();
        gfp_buffer.set_cursor_position_by_address(*gfp_entry_ptr);

        // Step 3.1: Write code tempalte
        #[rustfmt::skip]
        let compile_code_template: &[u8] = &[
            /* 0x0: */  0x48, 0x8d, 0x05, 0x10, 0x32, 0x54, 0x76, // lea    0x76543210(%rip),%rax
            /* 0x7: */  0xff, 0xe0,                               // jmp    *%rax
            /* 0x9: */  0xcc                                      // int3
        ];
        let redirect_code_offset_dst = 0x3;
        let redirect_code_rel_base_dst = 0x7;
        gfp_buffer.write_bytes(compile_code_template);

        // Step 3.2: Patch address of dst
        let displacement =
            unsafe { fn_ptr.offset_from(gfp_entry_ptr.byte_add(redirect_code_rel_base_dst)) };
        let displacement = i32::try_from(displacement).unwrap();
        gfp_buffer.set_cursor_position_by_address(*gfp_entry_ptr);
        gfp_buffer.set_cursor_position(gfp_buffer.get_cursor_position() + redirect_code_offset_dst);
        gfp_buffer.write_bytes(&displacement.to_le_bytes());

        // Step 3.3: Commit changes
        let buffer = self.allocator.promote_executable(gfp_buffer);
        self.gfp = Some(buffer);

        // Step 3.4: Make speculative execution happy ;-)
        //
        // For more details, see `8.1.3 Handling Self- and Cross-Modifying Code` of `Intel® 64 and
        // IA-32 Architectures Software Developer’s Manual Volume 3`
        arch::serialize();

        Ok(())
    }

    fn get_function(&self, id: SymbolID) -> NonNull<c_void> {
        *self.symbols.get(&id).unwrap()
    }

    fn as_elf<Asm>(&self, compiler: &Compiler<A, Asm>, id: SymbolID) -> Option<ELF>
    where
        Asm: Assembler<A>,
        Self: Sized,
    {
        // Create empty ELF
        let mut elf = ELF::new();

        // Fill primary sections of ELF
        let symbol = compiler.symbols.get_by_id(id);
        if symbol.is_function() {
            let buffer = self.functions.get(&symbol.id())?;
            let address = buffer.get_start();
            let size = buffer.get_size();
            elf.add_function(symbol.identifier(), symbol.global(), address, size);
            elf.add_text_section(address, size);
        } else if symbol.is_global_var() && !symbol.constant() {
            let buffer = self.global_symbols.get(&symbol.id())?;
            let address = buffer.get_start();
            let size = buffer.get_size();
            elf.add_global_symbol(symbol.identifier(), symbol.global(), false, address, size);
            elf.add_data_section(address, size);
        } else if symbol.is_global_var() && symbol.constant() {
            let buffer = self.const_global_symbols.get(&symbol.id())?;
            let address = buffer.get_start();
            let size = buffer.get_size();
            elf.add_global_symbol(symbol.identifier(), symbol.global(), true, address, size);
            elf.add_rodata_section(address, size);
        } else {
            panic!();
        }

        // Add relocations
        for (own_id, relocations) in self.relocations.iter() {
            if *own_id != id {
                continue;
            }

            for (target_id, relocation) in relocations.iter() {
                let target_symbol = compiler.symbols.get_by_id(*target_id);

                if symbol.is_function() {
                    elf.add_text_relocation(&target_symbol, relocation.clone());
                } else if !symbol.constant() {
                    elf.add_data_relocation(&target_symbol, relocation.clone());
                } else {
                    elf.add_rodata_relocation(&target_symbol, relocation.clone());
                }
            }
        }

        Some(elf)
    }
}

impl<A: Allocator> GenericAssembler<A> {
    /// Intialize *global function pointer* table (**GFP**) from `callback` of specialized
    /// [`Assembler`].
    pub fn initialize_function_pointer_table<
        'a,
        Iter: ExactSizeIterator<Item = &'a Symbol>,
        Fn: FnMut(&'a Symbol) -> Vec<u8>,
    >(
        &mut self,
        functions: Iter,
        callback: Fn,
    ) -> Result<(), AssemblerError> {
        log::trace!("Initializing global function pointer table");
        let mut callback = callback;

        //
        // Step 1: Create global function pointer entry for each function
        //
        let mut offset = 0;
        let mut entries = Vec::new();
        let mut names = BTreeMap::new();
        let mut lens = BTreeMap::new();
        let mut offsets = BTreeMap::new();
        for function in functions {
            let entry = callback(function);

            let len = entry.len();
            let identifier = alloc::format!("{}@gfp", function.identifier());

            lens.insert(function.id(), len);
            names.insert(function.id(), identifier);
            offsets.insert(function.id(), offset);

            entries.push(entry);

            offset += len;
        }

        //
        // Step 2: Allocate global function pointer table
        //
        let size = offset;
        let alignment = arch::CACHE_LINE_SIZE;
        let layout = Layout::from_size_align(size, alignment).unwrap();
        let mut buffer = match self.allocator.allocate_executable_buffer(layout) {
            Ok(buffer) => buffer,
            Err(error) => {
                log::error!(
                    "Unable to allocate buffer for global function pointer table: {}",
                    error
                );
                return Err(error);
            }
        };
        let start_addr = buffer.get_start();

        //
        // Step 3: Initialize global function pointer table
        //
        for entry in entries {
            buffer.write_bytes(entry.as_slice());
        }

        //
        // Step 4: Initialize symbol map
        //
        for (id, name) in names {
            let len = *lens.get(&id).unwrap();
            let offset = *offsets.get(&id).unwrap();

            let addr = unsafe { start_addr.byte_add(offset) };

            self.symbols.insert(id, addr);

            self.gdb_interface
                .register_function(name.as_str(), false, addr, len);
        }

        //
        // Step 5: Commit changes
        //
        self.gfp = Some(self.allocator.promote_executable(buffer));

        Ok(())
    }

    fn initialize_global_symbol(
        &mut self,
        global_variable: &GlobalVariable,
        initializer: &Operand,
        buffer: &mut WritableBuffer,
    ) {
        match initializer {
            Operand::Immediate(Immediate::Immediate8(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate16(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate32(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operand::Immediate(Immediate::Immediate64(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operand::Memory(_) => todo!(),
            Operand::Symbol(symbol) => {
                // Add ELF relocation
                let x86_64_relocation = ELF64Rela {
                    r_offset: buffer.get_cursor_position() as _,
                    r_info: ELF64Rela::R_X86_64_64,
                    r_addend: 0,
                };
                log::trace!("Adding ELF relocation {:?}", x86_64_relocation);
                match self.relocations.get_mut(&global_variable.id()) {
                    Some(relocations) => {
                        let unique = relocations.insert((symbol.id(), x86_64_relocation));
                        assert!(unique);
                    }
                    None => {
                        let mut relocations = BTreeSet::new();
                        relocations.insert((symbol.id(), x86_64_relocation));
                        self.relocations.insert(global_variable.id(), relocations);
                    }
                };

                let addr = self.symbols.get(&symbol.id()).unwrap().as_ptr() as u64;
                buffer.write_bytes(&addr.to_le_bytes())
            }
            Operand::Blob(operands) => {
                for operand in operands {
                    self.initialize_global_symbol(global_variable, operand, buffer);
                }
            }
            Operand::Null(operand) => {
                for _ in 0..*operand {
                    buffer.write_bytes(&[0x00])
                }
            }
            Operand::String(string) => {
                buffer.write_bytes(string.as_bytes());
            }
            _ => panic!("Unable to initialize global variable with {}", initializer),
        }
    }

    fn assemble_register(
        &self,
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
        &self,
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

                let (rm, rex, prefix) = self.assemble_register(base, false, false, true);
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
                let (rm, rex, prefix) = self.assemble_register(base, false, false, true);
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
                    self.assemble_register(base, false, false, true);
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
                    self.assemble_register(index, false, true, false);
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
        &self,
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
                let (reg, src_rex, src_prefix) = self.assemble_register(src, true, false, false);
                let (rm, dst_rex, dst_prefix) = self.assemble_register(dst, false, false, true);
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
                    self.assemble_memory(mem, opcode.unwrap());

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
                let (rm, rex, prefix) = self.assemble_register(reg, false, false, true);
                let reg = opcode.unwrap();
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                (rex, prefix, modrm, None, None, Some(*imm))
            }

            (Operand::Register(reg), Operand::Memory(mem))
            | (Operand::Memory(mem), Operand::Register(reg)) => {
                // Calculate REX/PREFIX based on source register
                let (reg, rex_reg, prefix_reg) = self.assemble_register(reg, true, false, false);

                let (rex_mem, prefix_mem, modrm, sib, displacement) =
                    self.assemble_memory(mem, reg as u8);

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

    fn assemble_push(&mut self, state: &mut State, function: &Function, push: &Push) {
        let _ = function;

        match push.get_src().unwrap() {
            Operand::Register(register) => {
                // Resolve register
                let (reg, rex, prefix) = self.assemble_register(register, false, false, true);

                // Write prefix (if necessary)
                if matches!(rex, Some(rex) if rex.b) {
                    state.add(&[0x41]);
                }

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write opcode
                let opcode = 0x50 + reg as u8;
                state.add(&[opcode]);
            }
            Operand::Immediate(Immediate::Immediate8(immediate)) => {
                state.add(&[0x6A]);
                state.add(&immediate.to_le_bytes());
            }
            Operand::Immediate(Immediate::Immediate16(immediate)) => {
                state.add(&[0x68]);
                state.add(&immediate.to_le_bytes());
            }
            Operand::Immediate(Immediate::Immediate32(immediate)) => {
                state.add(&[0x68]);
                state.add(&immediate.to_le_bytes());
            }
            Operand::Immediate(Immediate::Immediate64(immediate)) => {
                let immediate = i32::try_from(*immediate).unwrap();
                state.add(&[0x68]);
                state.add(&immediate.to_le_bytes());
            }
            Operand::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of PUSH!", operand),
        }
    }

    fn assemble_mov(&mut self, state: &mut State, function: &Function, mov: &Mov) {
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
                let (reg, rex_reg, prefix_reg) = self.assemble_register(reg, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix_reg {
                    state.add(&[prefix as u8]);
                }

                // Write REX
                let rex = REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                };
                match rex_reg {
                    Some(rex_reg) => state.add(&[u8::from(REX::merge(rex_reg, rex))]),
                    None => state.add(&[u8::from(rex)]),
                }

                // Write opcode
                let opcode = 0xB8 + reg as u8;
                state.add(&[opcode]);

                // Write immediate
                state.add(&imm.to_le_bytes());
                return;
            }
        }

        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(src, dst, Some(0));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_sub(&mut self, state: &mut State, function: &Function, sub: &Sub) {
        let _ = function;

        // Resolve operands
        let src = sub.get_src().unwrap();
        let dst = sub.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(src, dst, Some(5));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_pop(&mut self, state: &mut State, function: &Function, pop: &Pop) {
        let _ = function;

        match pop.get_dst().unwrap() {
            Operand::Register(register) => {
                // Resolve register
                let (reg, rex, prefix) = self.assemble_register(register, false, false, true);

                // Write prefix (if necessary)
                if matches!(rex, Some(rex) if rex.b) {
                    state.add(&[0x41]);
                }

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write opcode
                let opcode = 0x58 + reg as u8;
                state.add(&[opcode]);
            }
            Operand::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of POP!", operand),
        }
    }

    fn assemble_ret(&mut self, state: &mut State, function: &Function, ret: &Ret) {
        let _ = function;

        let _ = ret;
        state.add(&[0xC3]);
    }

    fn assemble_jmp(&mut self, state: &mut State, function: &Function, jmp: &Jmp) {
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
                let relocation = Relocation::new(
                    state.get_buffer().len(),
                    5,
                    1,
                    RelocationType::Label(*label),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);
                state.add(&[0xE9, 0x00, 0x00, 0x00, 0x00]);
            }
            (None, Operand::Symbol(_)) => todo!(),
            (Some(_), Operand::Register(_)) => todo!(),
            (Some(_), Operand::Immediate(Immediate::Immediate64(_))) => todo!(),
            (Some(_), Operand::Immediate(_)) => todo!(),
            (Some(_), Operand::Memory(_)) => todo!(),
            (Some(condition), Operand::Label(label)) => {
                // Use 32bit displacement, just to be sure ;-)
                // Encoding: 0F XX aa bb cc dd
                let relocation = Relocation::new(
                    state.get_buffer().len(),
                    6,
                    2,
                    RelocationType::Label(*label),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);
                state.add(&[0x0F]);
                state.add(&[condition]);
                state.add(&[0x00, 0x00, 0x00, 0x00]);
            }
            (Some(_), Operand::Symbol(_)) => todo!(),
            (None, operand) => panic!("Did not expect {} as input operand of JMP!", operand),
            (Some(condition), operand) => panic!(
                "Did not expect {} as input operand of J{}!",
                operand, condition
            ),
        }
    }

    fn assemble_cmp(&mut self, state: &mut State, function: &Function, cmp: &Cmp) {
        let _ = function;

        let left_src = cmp.get_left_src();
        let right_src = cmp.get_right_src();
        let size = right_src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(right_src, left_src, Some(7));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_setcc(&mut self, state: &mut State, function: &Function, setcc: &SetCC) {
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
                let (rm, rex, prefix) = self.assemble_register(register, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                state.add(&[0x0f]);

                // Write Condition
                state.add(&[condition]);

                let modrm = ModRM::new(Mod::Direct as u8, 0, rm as u8);
                state.add(&[u8::from(modrm)]);
            }
            Operand::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of POP!", operand),
        }
    }

    fn assemble_add(&mut self, state: &mut State, function: &Function, add: &Add) {
        let _ = function;

        // Resolve operands
        let src = add.get_src().unwrap();
        let dst = add.get_dst().unwrap();
        let size = dst.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(src, dst, Some(0));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_cmov(&mut self, state: &mut State, function: &Function, cmov: &CMov) {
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
            self.assemble_binary_operands(dst, src, Some(0));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write opcode
        state.add(&[0x0F]);

        // Write condition
        state.add(&[condition]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_call(&mut self, state: &mut State, function: &Function, call: &Call) {
        let _ = function;
        match call.get_target() {
            Operand::Register(register) => {
                let (rm, rex, prefix) = self.assemble_register(register, false, false, true);
                let modrm = ModRM::new(Mod::Direct as u8, 2, rm as u8);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                state.add(&[0xFF]);

                // Write modrm
                state.add(&[u8::from(modrm)]);
            }
            Operand::Immediate(Immediate::Immediate64(_)) => todo!(),
            Operand::Immediate(_) => todo!(),
            Operand::Memory(_) => todo!(),
            Operand::Symbol(symbol) => {
                // Use 32bit displacement, just to be sure ;-)
                // Encoding: E8 aa bb cc dd
                let address = self.symbols.get(&symbol.id()).unwrap();

                // Add internal relocation
                let relocation = Relocation::new(
                    state.get_buffer().len(),
                    5,
                    1,
                    RelocationType::Address(*address),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                // Add ELF relocation
                let x86_64_relocation = ELF64Rela {
                    r_offset: (state.get_buffer().len() + 1) as _,
                    r_info: ELF64Rela::R_X86_64_PC32,
                    r_addend: -4,
                };
                log::trace!("Adding ELF relocation {:?}", x86_64_relocation);
                match self.relocations.get_mut(&symbol.id()) {
                    Some(relocations) => {
                        let unique = relocations.insert((symbol.id(), x86_64_relocation));
                        assert!(unique);
                    }
                    None => {
                        let mut relocations = BTreeSet::new();
                        relocations.insert((symbol.id(), x86_64_relocation));
                        self.relocations.insert(symbol.id(), relocations);
                    }
                };

                state.add(&[0xE8, 0x00, 0x00, 0x00, 0x00]);
            }
            target => panic!("Unexpected target ({}) for CALL instruction", target),
        }
    }

    fn assemble_shl(&mut self, state: &mut State, function: &Function, shl: &SHL) {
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
                let (rm, rex, prefix) = self.assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xD2 } else { 0xD3 };
                state.add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 4, rm as u8);
                state.add(&[u8::from(modrm)]);
            }
            (Operand::Immediate(_), Operand::Memory(_)) => todo!(),
            (Operand::Immediate(imm), Operand::Register(reg)) => {
                // Resolve register
                let (rm, rex, prefix) = self.assemble_register(reg, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xC0 } else { 0xC1 };
                state.add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 4, rm as u8);
                state.add(&[u8::from(modrm)]);

                // Write immeidate
                let immediate = match imm {
                    Immediate::Immediate8(imm) => *imm as u8,
                    Immediate::Immediate16(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate32(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate64(imm) => i8::try_from(*imm).unwrap() as u8,
                };
                state.add(&[immediate]);
            }
            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for SHL instruction",
                src, dst
            ),
        };
    }

    fn assemble_shr(&mut self, state: &mut State, function: &Function, shr: &SHR) {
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
                let (rm, rex, prefix) = self.assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xD2 } else { 0xD3 };
                state.add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 5, rm as u8);
                state.add(&[u8::from(modrm)]);
            }
            (Operand::Immediate(_), Operand::Memory(_)) => todo!(),
            (Operand::Immediate(imm), Operand::Register(dst)) => {
                // Resolve register
                let (rm, rex, prefix) = self.assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xC0 } else { 0xC1 };
                state.add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 5, rm as u8);
                state.add(&[u8::from(modrm)]);

                // Write immeidate
                let immediate = match imm {
                    Immediate::Immediate8(imm) => *imm as u8,
                    Immediate::Immediate16(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate32(imm) => i8::try_from(*imm).unwrap() as u8,
                    Immediate::Immediate64(imm) => i8::try_from(*imm).unwrap() as u8,
                };
                state.add(&[immediate]);
            }
            (Operand::Register(_), Operand::Memory(_)) => todo!(),
            (Operand::Memory(_), Operand::Register(_)) => todo!(),
            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for SHL instruction",
                src, dst
            ),
        };
    }

    fn assemble_imul(&mut self, state: &mut State, function: &Function, imul: &IMul) {
        let _ = function;

        let src = imul.get_src().unwrap();
        let dst = imul.get_dst().unwrap();
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                // Resolve operands
                let (rex, prefix, modrm, sib, _, _) =
                    self.assemble_binary_operands(dst, src, Some(0));

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                state.add(&[0x0F, 0xAF]);

                // Write ModRM
                state.add(&[u8::from(modrm)]);

                // Write sib (if any)
                if let Some(sib) = sib {
                    state.add(&[u8::from(sib)]);
                }
            }
            (Operand::Immediate(src), Operand::Register(_)) => {
                // Resolve operands
                let (rex, prefix, modrm, sib, _, _) =
                    self.assemble_binary_operands(dst, dst, Some(0));

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = match src.size() {
                    1 => 0x6B,
                    _ => 0x69,
                };
                state.add(&[opcode]);

                // Write ModRM
                state.add(&[u8::from(modrm)]);

                // Write sib (if any)
                if let Some(sib) = sib {
                    state.add(&[u8::from(sib)]);
                }

                // Write immediate
                match src {
                    Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                    Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                    Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                    Immediate::Immediate64(immediate) => {
                        let immediate = i32::try_from(*immediate).unwrap();
                        state.add(&immediate.to_le_bytes());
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

    fn assemble_div(&mut self, state: &mut State, function: &Function, div: &Div) {
        let _ = function;

        let src = div.get_src().unwrap();
        match src {
            Operand::Register(register) => {
                let (rm, rex, prefix) = self.assemble_register(register, true, false, false);
                let modrm = ModRM::new(0b11, 6, rm as u8);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                if register.size() == 1 {
                    state.add(&[0xF6])
                } else {
                    state.add(&[0xF7])
                };

                // Write ModRM
                state.add(&[u8::from(modrm)]);
            }
            Operand::Memory(_) => todo!(),
            _ => panic!("Unexpected divisor ({}) for DIV instruction", src),
        };
    }

    fn assemble_idiv(&mut self, state: &mut State, function: &Function, idiv: &IDiv) {
        let _ = function;

        let src = idiv.get_src().unwrap();
        match src {
            Operand::Register(register) => {
                let (rm, rex, prefix) = self.assemble_register(register, true, false, false);
                let modrm = ModRM::new(0b11, 7, rm as u8);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                if register.size() == 1 {
                    state.add(&[0xF6])
                } else {
                    state.add(&[0xF7])
                };

                // Write ModRM
                state.add(&[u8::from(modrm)]);
            }
            Operand::Memory(_) => todo!(),
            _ => panic!("Unexpected divisor ({}) for DIV instruction", src),
        };
    }

    fn assemble_and(&mut self, state: &mut State, function: &Function, and: &And) {
        let _ = function;

        // Resolve operands
        let src = and.get_src().unwrap();
        let dst = and.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(src, dst, Some(4));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_or(&mut self, state: &mut State, function: &Function, or: &Or) {
        let _ = function;

        // Resolve operands
        let src = or.get_src().unwrap();
        let dst = or.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(src, dst, Some(1));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_xor(&mut self, state: &mut State, function: &Function, xor: &Xor) {
        let _ = function;

        // Resolve operands
        let src = xor.get_src().unwrap();
        let dst = xor.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, mut immediate) =
            self.assemble_binary_operands(src, dst, Some(6));

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_lea(&mut self, state: &mut State, function: &Function, lea: &Lea) {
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
                let (reg, rex, prefix) = self.assemble_register(register, true, false, false);
                let modrm = ModRM::new(0b00, reg as u8, 0b101);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Add internal relocation
                let addr = *self.symbols.get(&symbol.id()).unwrap();
                let relocation = Relocation::new(
                    state.get_buffer().len(),
                    6,
                    2,
                    RelocationType::Address(addr),
                    RelocationWidth::Word,
                );
                log::trace!("Adding internal relocation {}", relocation);
                state.add_relocation(relocation);

                // Add ELF relocation
                let x86_64_relocation = ELF64Rela {
                    r_offset: (state.get_buffer().len() + 1) as _,
                    r_info: ELF64Rela::R_X86_64_PC32,
                    r_addend: -4,
                };
                log::trace!("Adding ELF relocation {:?}", x86_64_relocation);
                match self.relocations.get_mut(&symbol.id()) {
                    Some(relocations) => {
                        let unique = relocations.insert((symbol.id(), x86_64_relocation));
                        assert!(unique);
                    }
                    None => {
                        let mut relocations = BTreeSet::new();
                        relocations.insert((symbol.id(), x86_64_relocation));
                        self.relocations.insert(symbol.id(), relocations);
                    }
                };

                // Write opcode
                state.add(&[0x8D]);

                // Write ModRM
                state.add(&[u8::from(modrm)]);

                // Write displacement
                state.add(&[0x00, 0x00, 0x00, 0x00]);
            }
            (Operand::Memory(_), Operand::Register(_)) => {
                let (rex, prefix, modrm, sib, displacement, immediate) =
                    self.assemble_binary_operands(src, dst, None);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[u8::from(prefix)]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                state.add(&[0x8D]);

                // Write ModRM
                state.add(&[u8::from(modrm)]);

                // Write sib (if any)
                if let Some(sib) = sib {
                    state.add(&[u8::from(sib)]);
                }

                // Write displacement (if any)
                if let Some(displacement) = displacement {
                    match displacement {
                        Immediate::Immediate8(displacement) => {
                            state.add(&displacement.to_le_bytes())
                        }
                        Immediate::Immediate16(displacement) => {
                            state.add(&displacement.to_le_bytes())
                        }
                        Immediate::Immediate32(displacement) => {
                            state.add(&displacement.to_le_bytes())
                        }
                        Immediate::Immediate64(displacement) => {
                            state.add(&displacement.to_le_bytes())
                        }
                    }
                }

                // Write immediate (if any)
                if let Some(immediate) = immediate {
                    match immediate {
                        Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                        Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                        Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                        Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
                    }
                }
            }
            _ => panic!(
                "Did not expect src ({}) and dst ({}) operand combination for LEA",
                src, dst
            ),
        }
    }

    fn assemble_movsx(&mut self, state: &mut State, function: &Function, movsx: &MovSX) {
        let _ = function;

        // Resolve operands
        let src = movsx.get_src().unwrap();
        let dst = movsx.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(dst, src, None);

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_))
            | (Operand::Register(_), Operand::Memory(_)) => match (src.size(), dst.size()) {
                (1, 2) | (1, 4) | (1, 8) => state.add(&[0x0F, 0xBE]),
                (2, 4) | (2, 8) => state.add(&[0x0F, 0xBF]),
                (4, 8) => state.add(&[0x63]),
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
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_movzx(&mut self, state: &mut State, function: &Function, movzx: &MovZX) {
        let _ = function;

        // Resolve operands
        let src = movzx.get_src().unwrap();
        let dst = movzx.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(dst, src, None);

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_))
            | (Operand::Register(_), Operand::Memory(_)) => match (src.size(), dst.size()) {
                (1, 2) | (1, 4) | (1, 8) => state.add(&[0x0F, 0xB6]),
                (2, 4) | (2, 8) => state.add(&[0x0F, 0xB7]),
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
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_movsb(&mut self, state: &mut State, function: &Function, _: &MovSB) {
        let _ = function;

        state.add(&[0xa4]);
    }

    fn assemble_movsq(&mut self, state: &mut State, function: &Function, _: &MovSQ) {
        let _ = function;

        state.add(&[0x48, 0xa5]);
    }

    fn assemble_sar(&mut self, state: &mut State, function: &Function, sar: &SAR) {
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
                let (rm, rex, prefix) = self.assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xD2 } else { 0xD3 };
                state.add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 7, rm as u8);
                state.add(&[u8::from(modrm)]);
            }
            (Operand::Immediate(src), Operand::Register(dst)) => {
                // Resolve register
                let (rm, rex, prefix) = self.assemble_register(dst, false, false, true);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write REX (if any)
                if let Some(rex) = rex {
                    state.add(&[u8::from(rex)]);
                }

                // Write opcode
                let opcode = if size == 1 { 0xC0 } else { 0xC1 };
                state.add(&[opcode]);

                let modrm = ModRM::new(Mod::Direct as u8, 7, rm as u8);
                state.add(&[u8::from(modrm)]);

                // Write immediate
                match src {
                    Immediate::Immediate8(src) => state.add(&src.to_le_bytes()),
                    Immediate::Immediate16(src) => {
                        state.add(&i8::try_from(*src).unwrap().to_le_bytes())
                    }
                    Immediate::Immediate32(src) => {
                        state.add(&i8::try_from(*src).unwrap().to_le_bytes())
                    }
                    Immediate::Immediate64(src) => {
                        state.add(&i8::try_from(*src).unwrap().to_le_bytes())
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

    fn assemble_cdq(&mut self, state: &mut State, function: &Function, _: &CDQ) {
        let _ = function;

        state.add(&[0x99]);
    }

    fn assemble_cwd(&mut self, state: &mut State, function: &Function, _: &CWD) {
        let _ = function;

        state.add(&[0x99]);
    }

    fn assemble_cqo(&mut self, state: &mut State, function: &Function, _: &CQO) {
        let _ = function;

        state.add(&[0x48, 0x99]);
    }

    fn assemble_xchg(&mut self, state: &mut State, function: &Function, xchg: &XChg) {
        let _ = function;

        // Resolve operands
        let src = xchg.get_src().unwrap();
        let dst = xchg.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(src, dst, None);
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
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
        state.add(&[opcode]);

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }
    }

    fn assemble_int3(&mut self, state: &mut State, function: &Function, _: &Int3) {
        let _ = function;

        state.add(&[0xCC]);
    }

    fn assemble_mfence(&mut self, state: &mut State, function: &Function, _: &MFence) {
        let _ = function;

        state.add(&[0x0F, 0xAE, 0xF0]);
    }

    fn assemble_stosb(&mut self, state: &mut State, function: &Function, _: &StoSB) {
        let _ = function;

        state.add(&[0xAA]);
    }

    fn assemble_stosw(&mut self, state: &mut State, function: &Function, _: &StoSW) {
        let _ = function;

        state.add(&[0xAB]);
    }

    fn assemble_stosd(&mut self, state: &mut State, function: &Function, _: &StoSD) {
        let _ = function;

        state.add(&[0xAB]);
    }

    fn assemble_stosq(&mut self, state: &mut State, function: &Function, _: &StoSQ) {
        let _ = function;

        state.add(&[0x48, 0xAB]);
    }

    fn assemble_bsf(&mut self, state: &mut State, function: &Function, bsf: &BSF) {
        let _ = function;

        // Resolve operands
        let src = bsf.get_src().unwrap();
        let dst = bsf.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(dst, src, Some(0));
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                state.add(&[0x0F, 0xBC]);
            }

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }

    fn assemble_bsr(&mut self, state: &mut State, function: &Function, bsr: &BSR) {
        let _ = function;

        // Resolve operands
        let src = bsr.get_src().unwrap();
        let dst = bsr.get_dst().unwrap();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(dst, src, Some(0));
        assert!(immediate.is_none());

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write opcode
        match (src, dst) {
            (Operand::Register(_), Operand::Register(_)) => {
                state.add(&[0x0F, 0xBD]);
            }

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for MOV instruction",
                src, dst
            ),
        };

        // Write ModRM
        state.add(&[u8::from(modrm)]);

        // Write sib (if any)
        if let Some(sib) = sib {
            state.add(&[u8::from(sib)]);
        }

        // Write displacement (if any)
        if let Some(displacement) = displacement {
            match displacement {
                Immediate::Immediate8(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate16(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate32(displacement) => state.add(&displacement.to_le_bytes()),
                Immediate::Immediate64(displacement) => state.add(&displacement.to_le_bytes()),
            }
        }

        // Write immediate (if any)
        if let Some(immediate) = immediate {
            match immediate {
                Immediate::Immediate8(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate16(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate32(immediate) => state.add(&immediate.to_le_bytes()),
                Immediate::Immediate64(immediate) => state.add(&immediate.to_le_bytes()),
            }
        }
    }
}

impl<A: Allocator> Drop for GenericAssembler<A> {
    fn drop(&mut self) {
        while let Some((_, global_symbol)) = self.global_symbols.pop_first() {
            self.allocator.deallocate_writable_buffer(global_symbol);
        }

        while let Some((_, const_global_symbol)) = self.const_global_symbols.pop_first() {
            self.allocator
                .deallocate_read_only_buffer(const_global_symbol);
        }

        while let Some((_, function)) = self.functions.pop_first() {
            self.allocator.deallocate_executable_buffer(function);
        }

        if let Some(gfp) = self.gfp.take() {
            self.allocator.deallocate_executable_buffer(gfp);
        }
    }
}
