//! Just-in-Time Compiler Interface

use core::error::Error;
use core::marker::PhantomData;

use alloc::fmt;
use alloc::rc::Rc;
use alloc::rc::Weak;
use alloc::string::String;

use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::SymbolID;
use crate::debug::gdb::GDBInterface;
use crate::jit::allocator::Allocator;
use crate::jit::assembler::Assembler;
use crate::jit::assembler::AssemblerError;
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

/// Just-in-Time Compiler Interface
pub struct JIT<'a, Alloc: Allocator, Asm: Assembler<'a, Alloc>> {
    compiler: Compiler<'a>,
    assembler: Asm,
    gdb_interface: TicketLock<GDBInterface>,

    phantom: PhantomData<Alloc>,
}

/// Shared reference to [`JIT`].
pub type JITRef<'a, Alloc, Asm> = Rc<JIT<'a, Alloc, Asm>>;

impl<'a, Alloc: Allocator, Asm: Assembler<'a, Alloc>> JIT<'a, Alloc, Asm> {
    /// Create new [`JIT`] instance.
    pub fn new(compiler: Compiler<'a>, allocator: Alloc) -> JITRef<'a, Alloc, Asm> {
        Rc::new_cyclic(|jit| {
            let assembler = Asm::new(jit.clone(), allocator);

            JIT {
                compiler,
                assembler,
                gdb_interface: TicketLock::new(GDBInterface::new()),
                phantom: PhantomData,
            }
        })
    }

    /// Get [`Compiler`] instance.
    pub fn compiler(&self) -> &Compiler {
        &self.compiler
    }

    /// Get [`Assembler`] instance.
    pub fn assembler(&self) -> &Asm {
        &self.assembler
    }

    /// Executable callback `cb` on [`GDBInterface`] instance.
    pub fn gdb<F: FnOnce(&mut GDBInterface)>(&self, cb: F) {
        let mut gdb = self.gdb_interface.lock();
        cb(&mut *gdb);
    }

    /// Run the `main` function with the specified `args`.
    #[cfg(feature = "std")]
    pub fn run<'c, Iter: Iterator<Item = &'c str> + Clone>(
        &self,
        args: Iter,
    ) -> Result<core::ffi::c_int, JITError> {
        //
        // Prepare Function Pointer Table
        //

        use core::ffi::c_void;

        use alloc::{string::ToString, vec::Vec};
        if let Err(error) = self.assembler().prepare_gfp() {
            log::error!("Unable to prepare function pointer table: {}", error);
            return Err(JITError::AssemblerError(error));
        }

        //
        // Prepare Global Variables
        //
        if let Err(error) = self.assembler().prepare_global_variables() {
            log::error!("Unable to prepare global variables: {}", error);
            return Err(JITError::AssemblerError(error));
        }

        //
        // Run main function
        //
        log::info!("Run main function");
        let main = match self.compiler.symbols.get_by_identifier("main") {
            Some(symbol) => symbol,
            None => {
                let error = JITError::MissingSymbol("main".to_string());
                log::error!("Unable to invoke compiler: {}", error);
                return Err(error);
            }
        };
        let main_ptr = self.assembler.get_address(main.id());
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

    /// Compile routine of [`JIT`].
    ///
    /// # Safety
    /// This function will be directly called from the *global function pointer* table (*GFP*) which
    /// is generated using [`prepare_gfp`](Assembler::prepare_gfp) at runtime.
    ///
    /// The embedded code does not/can not known the restrictions imposed by the Rust's safety
    /// guarantees. Thus, it is the responsibility of the programmer to enforce these, e.g. to ensure
    /// that, there is only valid `id`s are passed
    pub unsafe extern "C" fn compile(id: u64, jit: *const Self) {
        // Convert raw values to Rust types
        let jit = Weak::from_raw(jit).upgrade().unwrap();
        let target = SymbolID::from_raw(usize::try_from(id).unwrap());
        let symbol = jit.compiler.symbols.get_by_id(target);

        log::info!("Compiling function \"{}\"", symbol.identifier());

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

        if let Err(error) = jit.assembler.assemble_function(state.assembly_function()) {
            panic!(
                "Unable to generate machine code for function \"{}\": {}",
                symbol.identifier(),
                error
            );
        }
    }
}
