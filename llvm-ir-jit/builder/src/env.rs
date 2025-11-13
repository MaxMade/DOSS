//! Helper to generate `env.rs`

use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use llvm_ir_parser::bitcode::bitcode::Bitcode;

use crate::BuilderError;

/// Helper to generate `env.rs`.
#[derive(Debug)]
pub struct Env<'a, 'b, P: AsRef<Path>> {
    bitcode_file: Option<&'a Bitcode>,
    project_root_dir: &'b P,
    defined_fns: Vec<String>,
    undefined_fns: Vec<String>,
    undefined_vars: Vec<String>,
}

impl<'a, 'b, P: AsRef<Path>> Env<'a, 'b, P> {
    const REL_PATH_BINDING: &'static str = "src/env/bitcode.rs";

    /// Create a new [`Env`].
    pub fn new(bitcode_file: Option<&'a Bitcode>, project_root_dir: &'b P) -> Self {
        Self {
            bitcode_file,
            project_root_dir,
            defined_fns: Vec::new(),
            undefined_fns: Vec::new(),
            undefined_vars: Vec::new(),
        }
    }

    fn is_mangled(identifier: &str) -> bool {
        identifier.starts_with("_Z")
    }

    fn helper_create_bindings(&self) -> Result<(PathBuf, File), BuilderError> {
        let path: PathBuf = Path::join(self.project_root_dir.as_ref(), Self::REL_PATH_BINDING);

        log::debug!("Creating {:?}", path);

        let file = match OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(error) => {
                log::error!("Unable to create file {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            }
        };

        Ok((path, file))
    }

    /// Create empty `bitcode.rs`.
    fn create_empty_bindings(&mut self) -> Result<PathBuf, BuilderError> {
        let (path, mut file) = self.helper_create_bindings()?;

        log::info!("Creating {:?}", path);

        if let Err(error) = write!(
            file,
            "\
//! Imported/exported symbols from bitcode file.

#![allow(unused)]

use core::ffi::c_void;

use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JIT;
use crate::utils::addr::Address;

/// Imported symbols from bitcode file.
pub static SYMBOLS: [(&'static str, Address<c_void>); 0] = [];

/// Initialize exported symbols with addresses of **GFP**.
pub fn initialize<CBs: Callbacks, Alloc: Allocator>(_: &mut JIT<CBs, Alloc>) {{ }}

extern \"C\" {{
    /// Raw input bitcode file.
    static RAW_BITCODE: *const c_void;

    /// Size of raw input bitcode file.
    static RAW_BITCODE_SIZE: u64;
}}


/// Try to get slice from raw linked bitcode.
pub fn bitcode() -> Option<&'static [u8]> {{
    None
}}
                "
        ) {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        Ok(path)
    }

    fn functions(&mut self) {
        let bitcode = match &mut self.bitcode_file {
            Some(bitcode) => bitcode,
            None => return,
        };

        // Iterate over all symbols
        for function in bitcode.declared_functions.iter() {
            // Ignore internal functions
            if function.identifier.starts_with("llvm.") {
                continue;
            }

            if function.prototype {
                self.undefined_fns.push(function.identifier.clone());
            } else {
                self.defined_fns.push(function.identifier.clone());
            }
        }

        // Sort array
        self.defined_fns.sort();
        ();
        self.undefined_fns.sort();
        ();
    }

    fn global_variables(&mut self) {
        let bitcode = match &mut self.bitcode_file {
            Some(bitcode) => bitcode,
            None => return,
        };

        // Iterate over all symbols
        for global_var in bitcode.global_variables.iter() {
            // Ignore internal global variables
            if global_var.identifier.starts_with("llvm.") {
                continue;
            }

            if global_var.initializer.is_none() {
                self.undefined_vars.push(global_var.identifier.clone());
            }
        }

        // Sort array
        self.defined_fns.sort();
        ();
        self.undefined_fns.sort();
        ();
    }

    /// Create `bitcode.rs`.
    fn create_bindings(&mut self) -> Result<PathBuf, BuilderError> {
        let (path, mut file) = self.helper_create_bindings()?;

        log::info!("Creating {:?}", path);

        // Categorize function/variable symbols
        self.functions();
        self.global_variables();

        if let Err(error) = write!(
            file,
            "\
//! Imported/exported symbols from bitcode file.

#![allow(unused)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use core::sync::atomic::AtomicPtr;
use core::sync::atomic::Ordering as AtomicOrdering;
use core::mem;
use core::ptr;
use core::slice;

use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JIT;
use crate::utils::addr::Address;

extern \"C\" {{
    /// Raw input bitcode file.
    static RAW_BITCODE: *const c_void;

    /// Size of raw input bitcode file.
    static RAW_BITCODE_SIZE: u64;
    }}

/// Try to get slice from raw linked bitcode.
pub fn bitcode() -> Option<&'static [u8]> {{
    unsafe {{
        let ptr: *const *const c_void = &RAW_BITCODE;
        let ptr = ptr as *const u8;
        if ptr.is_null() {{
            return None;
        }}
        Some(slice::from_raw_parts(ptr, RAW_BITCODE_SIZE as _))
    }}
}}

use lazy_static::lazy_static;

lazy_static! {{
    /// Imported symbols from bitcode file.
    pub static ref SYMBOLS: [(&'static str, Address<c_void>); {}] = [
                ",
            self.undefined_fns.len() + self.undefined_vars.len()
        ) {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        // Step 1.2: Dump imported symbols
        for symbol in self.undefined_fns.iter().chain(self.undefined_vars.iter()) {
            if let Err(error) = writeln!(
                file,
                "\t\t(\"{}\", unsafe {{ Address::new((&{} as *const *const c_void) as *const c_void) }}),",
                symbol, symbol
            ) {
                log::error!("Unable to create {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            }
        }

        // Step 1.3: Write epilogue for imported symbols
        if let Err(error) = writeln!(
            file,
            "\t];
}}"
        ) {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        if let Err(error) = writeln!(file, "") {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        if let Err(error) = writeln!(file, "extern \"C\" {{") {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }
        for symbol in self.undefined_fns.iter().chain(self.undefined_vars.iter()) {
            if let Err(error) = writeln!(file, "\t/// Imported bitcode symbol \"{}\"", symbol) {
                log::error!("Unable to create {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            }
            if let Err(error) = writeln!(file, "\tstatic {}: *const c_void;", symbol) {
                log::error!("Unable to create {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            }
        }

        if let Err(error) = writeln!(file, "}}") {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        if let Err(error) = writeln!(file, "") {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        for symbol in self.defined_fns.iter() {
            if Self::is_mangled(symbol) {
                continue;
            }

            // Step 2.1: Create indirection for external symbols
            if let Err(error) = writeln!(
                file,
                "static __bitcode_{}: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());",
                symbol
            ) {
                log::error!("Unable to create {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            };

            // Step 2.2: Create wrapper functions for external symbols
            if let Err(error) = writeln!(
                file,
                "\
/// Exported bitcode symbol \"{symbol}\"
#[no_mangle]
pub fn {symbol}(arg0: usize, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> usize {{
    let ptr = __bitcode_{symbol}.load(AtomicOrdering::Relaxed);
    if ptr.is_null() {{
        panic!(\"Use of uninitialized symbol: {symbol}\");
    }}
    let function: fn(usize, usize, usize, usize, usize, usize) -> usize = unsafe {{ mem::transmute(ptr) }};
    function(arg0, arg1, arg2, arg3, arg4, arg5)
}}
"
            ) {
                log::error!("Unable to create {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            };
        }

        // Step 2.3: Create initialization function for external functions
        if let Err(error) = writeln!(
            file,
            "\
/// Initialize exported symbols with addresses of **GFP**.
pub fn initialize<CBs: Callbacks, Alloc: Allocator>(jit: &mut JIT<CBs, Alloc>) {{"
        ) {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }
        for symbol in self.defined_fns.iter() {
            if Self::is_mangled(symbol) {
                continue;
            }

            if let Err(error) = writeln!(
                file,
                "    __bitcode_{symbol}.store(jit.address(\"{symbol}\").unwrap().as_ptr(), AtomicOrdering::Relaxed);"
            ) {
                log::error!("Unable to create {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            }
        }

        if let Err(error) = writeln!(file, "}}") {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        if let Err(error) = writeln!(file, "") {
            log::error!("Unable to create {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        Ok(path)
    }

    /// Try to generate `env.rs`.
    pub fn generate(&mut self) -> Result<PathBuf, BuilderError> {
        let path: PathBuf = Path::join(self.project_root_dir.as_ref(), Self::REL_PATH_BINDING);

        log::info!("Creating {:?}", path);

        let path = match self.bitcode_file {
            Some(_) => self.create_bindings()?,
            None => self.create_empty_bindings()?,
        };

        Ok(path)
    }
}
