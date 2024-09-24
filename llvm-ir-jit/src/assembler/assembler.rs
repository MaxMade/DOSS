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
use crate::assembly::function::Function;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Operands;
use crate::assembly::operand::Symbol;
use crate::assembly::operand::SymbolID;
use crate::jit::JITCompiler;

/// [`Assembler](crate:assembler] specific [`Error`]s.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AssemblerError {
    /// Out of memory.
    OutOfMemory,

    /// Invalid buffer.
    InvalidBuffer,
}

impl Display for AssemblerError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AssemblerError::OutOfMemory => write!(f, "Out of memory"),
            AssemblerError::InvalidBuffer => write!(f, "Invalid buffer"),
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
        #[rustfmt::skip]
        let compile_code_template: &[u8] = &[
                                                                   // L0:
            /* 00: */ 0x57,                                        // push   %rdi
            /* 01: */ 0x56,                                        // push   %rsi
            /* 02: */ 0x52,                                        // push   %rdx
            /* 03: */ 0x51,                                        // push   %rcx
            /* 04: */ 0x41, 0x50,                                  // push   %r8
            /* 06: */ 0x41, 0x51,                                  // push   %r9
            /* 08: */ 0x48, 0xbf, 0x11, 0x00, 0xff, 0xee, 0xdd,    // movabs $0xaabbccddeeff0011, %rdi ; rdi shoud contains address of JITCompiler
            /* 15: */ 0xcc, 0xbb, 0xaa,
            /* 18: */ 0x48, 0xbe, 0x11, 0x00, 0xff, 0xee, 0xdd,    // movabs $0xaabbccddeeff0011, %rsi ; rsi shoud contains function symbol ID
            /* 25: */ 0xcc, 0xbb, 0xaa,
            /* 28: */ 0x48, 0xb8, 0x11, 0x00, 0xff, 0xee, 0xdd,    // movabs $0xaabbccddeeff0011, %rax ; rax shoud contains address of compile function
            /* 35: */ 0xcc, 0xbb, 0xaa,
            /* 38: */ 0xff, 0xd0,                                  // call   *%rax
            /* 40: */ 0x41, 0x59,                                  // pop    %r9
            /* 42: */ 0x41, 0x58,                                  // pop    %r8
            /* 44: */ 0x59,                                        // pop    %rcx
            /* 45: */ 0x5a,                                        // pop    %rdx
            /* 46: */ 0x5e,                                        // pop    %rsi
            /* 47: */ 0x5f,                                        // pop    %rdi
            /* 48: */ 0xeb, 0xce                                   // jmp    L0
        ];
        let compile_code_offset_jit = 10;
        let compile_code_offset_symbol_id = 20;
        let compile_code_offset_compile = 30;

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
        self.gfp = Some(self.allocator.make_executable(buffer));

        Ok(())
    }

    /// Try to assemble a [`Function`].
    pub(crate) fn assemble_function(&mut self, function: &Function) -> Result<(), AssemblerError> {
        todo!();
    }

    /// Get pointer to **Function Pointer Table** entry corrosponding to `id`.
    ///
    /// # Panics
    ///
    /// `id` must refer to a valid function symbol, otherwise `panic` will be triggered.
    pub(crate) fn get_function(&self, id: SymbolID) -> NonNull<c_void> {
        *self.symbols.get(&id).unwrap()
    }
}
