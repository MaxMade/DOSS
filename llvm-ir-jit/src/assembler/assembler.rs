//! x86_64 Assembler

use core::alloc::Layout;
use core::error::Error;
use core::ffi::c_void;
use core::fmt::Display;
use core::ptr::NonNull;

use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::allocator::ExecutableBuffer;
use crate::assembler::allocator::ReadOnlyBuffer;
use crate::assembler::allocator::WritableBuffer;
use crate::assembler::operand::ModRM;
use crate::assembler::operand::Reg;
use crate::assembler::operand::SIB;
use crate::assembler::prefix::Prefix;
use crate::assembler::prefix::REX;
use crate::assembler::state::State;
use crate::assembly::function::Function;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::mov::Mov;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Memory;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;
use crate::assembly::operand::Register;
use crate::assembly::operand::Symbol;
use crate::assembly::operand::SymbolID;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::sub::Sub;
use crate::jit::JITCompiler;

use super::operand::Mod;

/// [`Assembler](crate:assembler] specific [`Error`]s.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AssemblerError {
    /// Out of memory.
    OutOfMemory,

    /// Invalid relocation.
    ///
    /// An invalid relocation may occur due to
    /// - a mismatch between the relocation value and its declared width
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

/// x86_64 Assembler using [`Allocator`].
#[derive(Debug)]
pub struct Assembler<A: Allocator> {
    allocator: A,
    symbols: BTreeMap<SymbolID, NonNull<c_void>>,
    gfp: Option<ExecutableBuffer>,

    global_symbols: Vec<WritableBuffer>,

    #[allow(dead_code)]
    const_global_symbols: Vec<ReadOnlyBuffer>,

    functions: Vec<ExecutableBuffer>,
}

impl<A: Allocator> Assembler<A> {
    /// Create a new [`Assembler`] using the given [`Allocator`].
    pub(crate) fn new(allocator: A) -> Self {
        Self {
            allocator,
            symbols: BTreeMap::new(),
            gfp: None,
            global_symbols: Vec::new(),
            const_global_symbols: Vec::new(),
            functions: Vec::new(),
        }
    }

    /// Prepare global symbols.
    ///
    /// Prior to the actual assembling process, the location (address) of every global variable
    /// must be fixed. [`prepare_global_variables`](Self::prepare_global_variables) will allocate and
    /// initialize the required memory.
    ///
    /// As the global variables may be initialized with function pointers, the respective address
    /// must be known at the point in time. Therefore,
    /// [`prepare_function_table`](Self::prepare_function_table`) must be used beforehand,
    /// otherwise `panic` may be triggered.
    pub(crate) fn prepare_global_variables<'a, Iter: Iterator<Item = &'a Symbol>>(
        &mut self,
        global_symbols: Iter,
    ) -> Result<(), AssemblerError> {
        log::debug!("Assembling global variables");

        for global_symbol in global_symbols {
            // Step 1: Allocate memory
            //
            // TODO: Distinguish between read-only and read-/writable symbols!
            let size = global_symbol.size();
            let alignment = global_symbol.alignment();
            let layout = Layout::from_size_align(size, alignment).unwrap();
            let mut buffer = match self.allocator.allocate_read_write_buffer(layout) {
                Ok(buffer) => buffer,
                Err(error) => {
                    log::error!("Unable to allocate buffer for {}: {}", global_symbol, error);
                    return Err(error);
                }
            };
            self.symbols.insert(global_symbol.id(), buffer.get_start());
            log::trace!("Allocated {} for {}", buffer, global_symbol);

            // Step 2: Fill uninitialized memory with known pattern
            //
            // XXX: Must be a single byte instruction to fit into buffer on any occasion! See
            // limitations the used fill function.
            let fill_pattern: &[u8] = &[0xaa];
            buffer.fill(fill_pattern);

            // Step 3: Initialize global_symbols
            self.initialize_global_symbol(global_symbol.initializer(), &mut buffer);

            // Step 4: Commit changes
            self.global_symbols.push(buffer);
        }

        Ok(())
    }

    fn initialize_global_symbol(&self, initializer: &Operands, buffer: &mut WritableBuffer) {
        match initializer {
            Operands::Immediate(Immediate::Immediate8(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operands::Immediate(Immediate::Immediate16(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operands::Immediate(Immediate::Immediate32(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operands::Immediate(Immediate::Immediate64(operand)) => {
                buffer.write_bytes(&operand.to_le_bytes())
            }
            Operands::Memory(_) => todo!(),
            Operands::Symbol(operand) => {
                let addr = self.symbols.get(&operand.id()).unwrap().as_ptr() as u64;
                buffer.write_bytes(&addr.to_le_bytes())
            }
            Operands::Blob(operands) => {
                for operand in operands {
                    self.initialize_global_symbol(operand, buffer);
                }
            }
            Operands::Null(operand) => {
                for _ in 0..*operand {
                    buffer.write_bytes(&[0x00])
                }
            }
            Operands::String(_) => todo!(),
            _ => panic!("Unable to initialize global variable with {}", initializer),
        }
    }

    /// Prepare global function table.
    ///
    /// To provide seamless compiling/updating mechanism for the
    /// [`JITCompiler`], every [`Function`] is address using a separate
    /// entry in the **global function pointer table** (*GFP*) which will be allocated and
    /// initialized by [`prepare_function_table`](Self::prepare_function_table`).
    pub(crate) fn prepare_function_table<'a, Iter: Iterator<Item = &'a Function>>(
        &mut self,
        functions: Iter,
        num_functions: usize,
        jit: NonNull<JITCompiler>,
        compile: NonNull<fn(*mut JITCompiler, u64)>,
    ) -> Result<(), AssemblerError> {
        log::debug!("Assembling global function table");
        // Code template for invoking the JIT to compile the referenced function. Ultimately, this
        // will call [`assemble_function`]:
        //
        // TODO: Replace absolute by intruction-pointer-relative addresses.
        #[rustfmt::skip]
        let compile_code_template: &[u8] = &[
                                                                   // L0:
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
            /* 0x34: */ 0x48, 0xb8, 0x11, 0x00, 0xff, 0xee, 0xdd,  // movabs $0xaabbccddeeff0011,%rax
            /* 0x3b: */ 0xcc, 0xbb, 0xaa,
            /* 0x3e: */ 0xff, 0xd0,                                // call   *%rax
            /* 0x40: */ 0x4c, 0x8b, 0x4d, 0xf8,                    // mov    -0x8(%rbp),%r9
            /* 0x44: */ 0x4c, 0x8b, 0x45, 0xf0,                    // mov    -0x10(%rbp),%r8
            /* 0x48: */ 0x48, 0x8b, 0x4d, 0xe8,                    // mov    -0x18(%rbp),%rcx
            /* 0x4c: */ 0x48, 0x8b, 0x55, 0xe0,                    // mov    -0x20(%rbp),%rdx
            /* 0x50: */ 0x48, 0x8b, 0x75, 0xd8,                    // mov    -0x28(%rbp),%rsi
            /* 0x54: */ 0x48, 0x8b, 0x7d, 0xd0,                    // mov    -0x30(%rbp),%rdi
            /* 0x58: */ 0x48, 0x89, 0xec,                          // mov    %rbp,%rsp
            /* 0x5b: */ 0x5d,                                      // pop    %rbp
            /* 0x5c: */ 0xeb, 0xa2                                 // jmp    L0
        ];
        let compile_code_offset_jit = 0x22;
        let compile_code_offset_symbol_id = 0x2c;
        let compile_code_offset_compile = 0x36;

        // Code to initialize potentially unused bytes of each global function pointer table entry.
        // The instruction (sequence) should trap to indicate an error situation.
        //
        // XXX: Must be a single byte instruction to fit into buffer on any occasion! See
        // limitations the used fill function.
        let fill_code: &[u8] = &[
            0xcc, // CC    int3
        ];

        //
        // Step 1: Allocate global function pointer table
        //

        // Step 1.1: Calculate entry size and round it up to the next multiple of cache line size.
        let entry_size = (compile_code_template.len() + arch::CACHE_LINE_SIZE - 1)
            & !(arch::CACHE_LINE_SIZE - 1);

        // Step 1.2: Allocate function table
        let size = entry_size * num_functions;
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

        // Step 1.3: Fill uninitialized global function pointer table with valid code.
        buffer.fill(fill_code);

        //
        // Step 2: Initialize function table
        //
        for (i, function) in functions.enumerate() {
            // Step 2.1: Adjust cursor
            let offset = i * entry_size;
            buffer.set_cursor_position(offset);
            self.symbols
                .insert(function.id(), buffer.get_cursor_position_as_address());
            // Step 2.2: Write template code into entry
            buffer.write_bytes(compile_code_template);

            // Step 2.3: Patch template code to contain the correct function addresses/parameters
            buffer.set_cursor_position(offset + compile_code_offset_jit);
            buffer.write_bytes(&(jit.as_ptr() as u64).to_le_bytes());

            buffer.set_cursor_position(offset + compile_code_offset_jit);
            buffer.write_bytes(&(jit.as_ptr() as u64).to_le_bytes());

            buffer.set_cursor_position(offset + compile_code_offset_symbol_id);
            buffer.write_bytes(&function.id().raw().to_le_bytes());

            buffer.set_cursor_position(offset + compile_code_offset_compile);
            buffer.write_bytes(&(compile.as_ptr() as u64).to_le_bytes());
        }

        //
        // Step 3: Commit changes and make buffer executable
        //
        self.gfp = Some(self.allocator.promote_executable(buffer));

        Ok(())
    }

    /// Try to assemble a [`Function`].
    pub(crate) fn assemble_function(&mut self, function: &Function) -> Result<(), AssemblerError> {
        log::trace!("Assembling function \"{}\"", function.identifier());

        // Step 1: Assemble function instruction-wise
        let mut state = State::new();
        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                match instruction {
                    Instruction::Label(label) => state.add_label(*label),
                    Instruction::Add(_) => todo!(),
                    Instruction::And(_) => todo!(),
                    Instruction::Call(_) => todo!(),
                    Instruction::Cmp(_) => todo!(),
                    Instruction::CWD(_) => todo!(),
                    Instruction::CDQ(_) => todo!(),
                    Instruction::CQO(_) => todo!(),
                    Instruction::Div(_) => todo!(),
                    Instruction::IDiv(_) => todo!(),
                    Instruction::IMul(_) => todo!(),
                    Instruction::Jmp(_) => todo!(),
                    Instruction::Int(_) => todo!(),
                    Instruction::Int0(_) => todo!(),
                    Instruction::Int1(_) => todo!(),
                    Instruction::Int3(_) => todo!(),
                    Instruction::Lea(_) => todo!(),
                    Instruction::MFence(_) => todo!(),
                    Instruction::Mov(mov) => self.assemble_mov(&mut state, mov),
                    Instruction::MovSX(_) => todo!(),
                    Instruction::MovZX(_) => todo!(),
                    Instruction::CMov(_) => todo!(),
                    Instruction::MovSB(_) => todo!(),
                    Instruction::MovSW(_) => todo!(),
                    Instruction::MovSD(_) => todo!(),
                    Instruction::MovSQ(_) => todo!(),
                    Instruction::StoSB(_) => todo!(),
                    Instruction::StoSW(_) => todo!(),
                    Instruction::StoSD(_) => todo!(),
                    Instruction::StoSQ(_) => todo!(),
                    Instruction::Or(_) => todo!(),
                    Instruction::Xor(_) => todo!(),
                    Instruction::Neg(_) => todo!(),
                    Instruction::Pop(pop) => self.assemble_pop(&mut state, pop),
                    Instruction::Push(push) => self.assemble_push(&mut state, push),
                    Instruction::Ret(ret) => self.assemble_ret(&mut state, ret),
                    Instruction::Sub(sub) => self.assemble_sub(&mut state, sub),
                    Instruction::SAL(_) => todo!(),
                    Instruction::SAR(_) => todo!(),
                    Instruction::SetCC(_) => todo!(),
                    Instruction::SHL(_) => todo!(),
                    Instruction::SHR(_) => todo!(),
                    Instruction::XChg(_) => todo!(),
                    Instruction::XAdd(_) => todo!(),
                    Instruction::CmpXChg(_) => todo!(),
                }
            }
        }
        let fn_buffer = match self.finalize(state) {
            Ok(buffer) => buffer,
            Err(error) => {
                log::error!(
                    "Unable to assemble function \"{}\": {}",
                    function.identifier(),
                    error
                );
                return Err(error);
            }
        };
        let fn_ptr = fn_buffer.get_start();
        self.functions.push(fn_buffer);

        //
        // Step 2: Update global function pointer table
        //
        let gfp = self.gfp.take().unwrap();
        let mut gfp_buffer = self.allocator.demote_from_executable(gfp);
        let gfp_entry_ptr = self.symbols.get(&function.id()).unwrap();
        gfp_buffer.set_cursor_position_by_address(*gfp_entry_ptr);

        // Step 2.1: Write code tempalte
        #[rustfmt::skip]
        let compile_code_template: &[u8] = &[
            /* 0x0: */  0x48, 0x8d, 0x05, 0x10, 0x32, 0x54, 0x76, // lea    0x76543210(%rip),%rax        # 76543217 <main+0x76543217>
            /* 0x7: */  0xff, 0xe0,                               // jmp    *%rax
            /* 0x9: */  0xcc                                      // int3
        ];
        let redirect_code_offset_dst = 0x3;
        let redirect_code_rel_base_dst = 0x7;
        gfp_buffer.write_bytes(compile_code_template);

        // Step 2.2: Patch address of dst
        let displacement =
            unsafe { fn_ptr.offset_from(gfp_entry_ptr.byte_add(redirect_code_rel_base_dst)) };
        let displacement = i32::try_from(displacement).unwrap();
        gfp_buffer.set_cursor_position_by_address(*gfp_entry_ptr);
        gfp_buffer.set_cursor_position(gfp_buffer.get_cursor_position() + redirect_code_offset_dst);
        gfp_buffer.write_bytes(&displacement.to_le_bytes());

        // Step 2.3: Commit changes
        let buffer = self.allocator.promote_executable(gfp_buffer);
        self.gfp = Some(buffer);

        // Step 2.4: Make speculative execution happy ;-)
        //
        // For more details, see `8.1.3 Handling Self- and Cross-Modifying Code` of `Intel® 64 and
        // IA-32 Architectures Software Developer’s Manual Volume 3`
        unsafe { core::arch::x86_64::__cpuid(0x80000001) };

        Ok(())
    }

    /// Write [`State`] to
    pub(crate) fn finalize(
        &mut self,
        mut state: State,
    ) -> Result<ExecutableBuffer, AssemblerError> {
        // Step 1: Allocate writable buffer
        let layout =
            Layout::from_size_align(state.get_buffer().len(), arch::FUNCTION_ALIGNMENT).unwrap();
        let mut buffer = match self.allocator.allocate_executable_buffer(layout) {
            Ok(buffer) => buffer,
            Err(error) => {
                log::error!("Unable to allocate writable buffer: {}", error);
                return Err(error);
            }
        };

        // Step 2: Copy internal buffer to buffer
        buffer.write_bytes(state.get_buffer());

        // Step 3: Replace all relocation using labels to ones with absolute addresses.
        state.resolve_local_relocations(buffer.get_start());

        // Step 4: Apply relocations
        for relocation in state.relocations() {
            if let Err(error) = relocation.resolve(&mut buffer) {
                log::error!("Unable to resolve relocation {}: {}", relocation, error);
                return Err(error);
            }
        }

        Ok(self.allocator.promote_executable(buffer))
    }

    /// Get pointer to **Function Pointer Table** entry corrosponding to `id`.
    ///
    /// # Panics
    ///
    /// `id` must refer to a valid function symbol, otherwise `panic` will be triggered.
    pub(crate) fn get_function(&self, id: SymbolID) -> NonNull<c_void> {
        *self.symbols.get(&id).unwrap()
    }

    fn assemble_register(&self, register: &Register) -> (Reg, Option<REX>, Option<Prefix>) {
        match register {
            Register::RAX => (
                Reg::RaxR8,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RBX => (
                Reg::RbxR11,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RCX => (
                Reg::RcxR9,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RDX => (
                Reg::RdxR10,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RDI => (
                Reg::RdiR15,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RSI => (
                Reg::RsiR14,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RBP => (
                Reg::RbpR13,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::RSP => (
                Reg::RspR12,
                Some(REX {
                    w: true,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::R8 => (
                Reg::RaxR8,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R9 => (
                Reg::RcxR9,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R10 => (
                Reg::RdxR10,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R11 => (
                Reg::RbxR11,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R12 => (
                Reg::RspR12,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R13 => (
                Reg::RbpR13,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R14 => (
                Reg::RsiR14,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R15 => (
                Reg::RdiR15,
                Some(REX {
                    w: true,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::RIP => panic!("Unable to directly address {}", register),
            Register::RFLAGS => panic!("Unable to directly address {}", register),
            Register::EAX => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::EBX => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::ECX => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::EDX => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::EDI => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::ESI => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::EBP => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::ESP => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                None,
            ),
            Register::R8D => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R9D => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R10D => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R11D => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R12D => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R13D => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R14D => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::R15D => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                None,
            ),
            Register::EIP => panic!("Unable to directly address {}", register),
            Register::EFLAGS => panic!("Unable to directly address {}", register),
            Register::AX => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::BX => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::CX => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::DX => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::DI => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::SI => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::BP => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::SP => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: false,
                    x: false,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R8W => (
                Reg::RaxR8,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R9W => (
                Reg::RcxR9,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R10W => (
                Reg::RdxR10,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R11W => (
                Reg::RbxR11,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R12W => (
                Reg::RspR12,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R13W => (
                Reg::RbpR13,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R14W => (
                Reg::RsiR14,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::R15W => (
                Reg::RdiR15,
                Some(REX {
                    w: false,
                    r: false,
                    x: true,
                    b: false,
                }),
                Some(Prefix::OperandSizeOverwrite),
            ),
            Register::IP => panic!("Unable to directly address {}", register),
            Register::FLAGS => panic!("Unable to directly address {}", register),
            Register::AH => todo!(),
            Register::BH => todo!(),
            Register::CH => todo!(),
            Register::DH => todo!(),
            Register::AL => todo!(),
            Register::BL => todo!(),
            Register::CL => todo!(),
            Register::DL => todo!(),
            Register::SIL => todo!(),
            Register::DIL => todo!(),
            Register::BPL => todo!(),
            Register::SPL => todo!(),
            Register::R8B => todo!(),
            Register::R9B => todo!(),
            Register::R10B => todo!(),
            Register::R11B => todo!(),
            Register::R12B => todo!(),
            Register::R13B => todo!(),
            Register::R14B => todo!(),
            Register::R15B => todo!(),
        }
    }

    fn assemble_memory(&self, memory: &Memory, reg: u8) -> (ModRM, Option<SIB>, Option<Immediate>) {
        // Handle special case: Symbols, e.g. `mov %eax, (foo)`.
        if let Some(_) = &memory.symbol {
            todo!();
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
            (Some(_), None, _, None) => todo!(),
            (Some(base), None, _, Some(displacement)) => {
                // XXX: Currently only 8-byte registers are supported as base
                assert!(base.size() == 8);

                let mode = match displacement {
                    Immediate::Immediate8(_) => Mod::IndirectDisplacement8,
                    Immediate::Immediate32(_) => Mod::IndirectDisplacement32,
                    _ => panic!("Unsupported displacement {:?}", displacement),
                };
                let (rm, _, _) = self.assemble_register(base);

                // Check if SIB byte is required!
                if rm as u8 == 0b100 {
                    todo!();
                }

                // Combine RegRM byte
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                return (modrm, None, Some(*displacement));
            }
            (Some(_), Some(_), None, None) => todo!(),
            (Some(_), Some(_), None, Some(_)) => todo!(),
            (Some(_), Some(_), Some(_), None) => todo!(),
            (Some(_), Some(_), Some(_), Some(_)) => todo!(),
        };
    }

    fn assemble_binary_operands(
        &self,
        src: &Operands,
        dst: &Operands,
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
            (Operands::Register(src), Operands::Register(dst)) => {
                // Combine RegRM byte
                let mode = Mod::Direct;
                let (reg, src_rex, src_prefix) = self.assemble_register(src);
                let (rm, dst_rex, dst_prefix) = self.assemble_register(dst);
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                // Combine REX byte
                let rex = match (src_rex, dst_rex) {
                    (None, None) => None,
                    (None, Some(rex)) | (Some(rex), None) => Some(rex),
                    (Some(src_rex), Some(dst_rex)) => Some(REX {
                        w: src_rex.w || dst_rex.w,
                        r: src_rex.r || dst_rex.r,
                        x: src_rex.x || dst_rex.x,
                        b: src_rex.b || dst_rex.b,
                    }),
                };

                let prefix = match (src_prefix, dst_prefix) {
                    (None, None) => None,
                    (Some(src_prefix), Some(dst_prefix)) => {
                        assert!(src_prefix == dst_prefix);
                        Some(src_prefix)
                    }
                    _ => panic!(),
                };

                (rex, prefix, modrm, None, None, None)
            }

            (Operands::Immediate(imm), Operands::Memory(mem)) => {
                let (modrm, sib, displacement) = self.assemble_memory(mem, opcode.unwrap());

                // Calculate REX/PREFIX based on immediate src
                let (rex, prefix) = match imm {
                    Immediate::Immediate8(_) => todo!(),
                    Immediate::Immediate16(_) => todo!(),
                    Immediate::Immediate32(_) => (None, None),
                    Immediate::Immediate64(_) => todo!(),
                };

                (rex, prefix, modrm, sib, displacement, Some(*imm))
            }

            (Operands::Immediate(imm), Operands::Register(reg)) => {
                // Combine RegRM byte
                let mode = Mod::Direct;
                let (rm, rex, prefix) = self.assemble_register(reg);
                let reg = opcode.unwrap();
                let modrm = ModRM::new(mode as u8, reg as u8, rm as u8);

                (rex, prefix, modrm, None, None, Some(*imm))
            }

            (Operands::Register(reg), Operands::Memory(mem))
            | (Operands::Memory(mem), Operands::Register(reg)) => {
                // Calculate REX/PREFIX based on source register
                let (reg, rex, prefix) = self.assemble_register(reg);

                let (modrm, sib, displacement) = self.assemble_memory(mem, reg as u8);

                (rex, prefix, modrm, sib, displacement, None)
            }

            _ => panic!(
                "Unexpected src ({}) and dst ({}) combination for binary instruction",
                src, dst
            ),
        }
    }

    fn assemble_push(&self, state: &mut State, push: &Push) {
        let start = state.get_buffer().len();

        match push.get_src().unwrap() {
            Operands::Register(register) => {
                // Resolve register
                let (reg, _, prefix) = self.assemble_register(register);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write opcode
                let opcode = 0x50 + reg as u8;
                state.add(&[opcode]);
            }
            Operands::Immediate(_) => todo!(),
            Operands::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of PUSH!", operand),
        }

        let end = state.get_buffer().len();
        log::trace!(
            "Assembled '{}' to {:02x?}",
            push,
            &state.get_buffer()[start..end]
        );
    }

    fn assemble_mov(&self, state: &mut State, mov: &Mov) {
        let start = state.get_buffer().len();

        // Resolve operands
        let src = mov.get_src().unwrap();
        let dst = mov.get_dst().unwrap();
        assert!(src.size() == dst.size());
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(src, dst, Some(0));

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operands::Register(_), Operands::Register(_)) => {
                if size == 1 {
                    0x88
                } else {
                    0x89
                }
            }
            (Operands::Immediate(_), Operands::Memory(_)) => {
                if size == 1 {
                    0xC6
                } else {
                    0xC7
                }
            }
            (Operands::Register(_), Operands::Immediate(_)) => todo!(),
            (Operands::Immediate(_), Operands::Register(_)) => {
                if size == 1 {
                    0xC6
                } else {
                    0xC7
                }
            }
            (Operands::Register(_), Operands::Memory(_)) => {
                if size == 1 {
                    0x88
                } else {
                    0x89
                }
            }
            (Operands::Memory(_), Operands::Register(_)) => todo!(),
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

        let end = state.get_buffer().len();
        log::trace!(
            "Assembled '{}' to {:02x?}",
            mov,
            &state.get_buffer()[start..end]
        );
    }

    fn assemble_sub(&self, state: &mut State, sub: &Sub) {
        let start = state.get_buffer().len();

        // Resolve operands
        let src = sub.get_src().unwrap();
        let dst = sub.get_dst().unwrap();
        let size = src.size();
        let (rex, prefix, modrm, sib, displacement, immediate) =
            self.assemble_binary_operands(src, dst, Some(5));

        // Write REX (if any)
        if let Some(rex) = rex {
            state.add(&[u8::from(rex)]);
        }

        // Write prefix (if any)
        if let Some(prefix) = prefix {
            state.add(&[u8::from(prefix)]);
        }

        // Write opcode
        let opcode = match (src, dst) {
            (Operands::Register(_), Operands::Register(_)) => todo!(),

            (Operands::Immediate(_), Operands::Memory(_)) => todo!(),

            (Operands::Immediate(_), Operands::Register(_)) => {
                if size == 1 {
                    0x80
                } else {
                    0x81
                }
            }

            (Operands::Register(_), Operands::Memory(_)) => todo!(),
            (Operands::Memory(_), Operands::Register(_)) => todo!(),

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

        let end = state.get_buffer().len();
        log::trace!(
            "Assembled '{}' to {:02x?}",
            sub,
            &state.get_buffer()[start..end]
        );
    }

    fn assemble_pop(&self, state: &mut State, pop: &Pop) {
        let start = state.get_buffer().len();

        match pop.get_dst().unwrap() {
            Operands::Register(register) => {
                // Resolve register
                let (reg, _, prefix) = self.assemble_register(register);

                // Write prefix (if any)
                if let Some(prefix) = prefix {
                    state.add(&[prefix as u8]);
                }

                // Write opcode
                let opcode = 0x58 + reg as u8;
                state.add(&[opcode]);
            }
            Operands::Memory(_) => todo!(),
            operand => panic!("Did not expect {} as input operand of POP!", operand),
        }

        let end = state.get_buffer().len();
        log::trace!(
            "Assembled '{}' to {:02x?}",
            pop,
            &state.get_buffer()[start..end]
        );
    }

    fn assemble_ret(&self, state: &mut State, ret: &Ret) {
        let start = state.get_buffer().len();

        let _ = ret;
        state.add(&[0xC3]);

        let end = state.get_buffer().len();
        log::trace!(
            "Assembled '{}' to {:02x?}",
            ret,
            &state.get_buffer()[start..end]
        );
    }
}

impl<A: Allocator> Drop for Assembler<A> {
    fn drop(&mut self) {
        while let Some(global_symbol) = self.global_symbols.pop() {
            self.allocator.deallocate_writable_buffer(global_symbol);
        }

        while let Some(const_global_symbol) = self.global_symbols.pop() {
            self.allocator
                .deallocate_writable_buffer(const_global_symbol);
        }

        while let Some(function) = self.functions.pop() {
            self.allocator.deallocate_executable_buffer(function);
        }

        if let Some(gfp) = self.gfp.take() {
            self.allocator.deallocate_executable_buffer(gfp);
        }
    }
}
