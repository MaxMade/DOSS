use std::env;
use std::error::Error;
use std::fmt::Display;
use std::fs::OpenOptions;
use std::io::Error as IOError;
use std::io::Write;
use std::process::Command;

#[derive(Debug)]
pub struct BuildError {}

impl Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "build error")
    }
}

impl BuildError {
    const fn new() -> Self {
        Self {}
    }
}

impl Error for BuildError {}

const ENV_BITCODE_RS: &str = "./src/env/bitcode.rs";

fn create_empty_env_bitcode() -> Result<(), IOError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(ENV_BITCODE_RS)?;

    write!(
        file,
        "\
//! Imported/exported symbols from bitcode file.

use core::ffi::c_void;

use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JIT;
use crate::utils::addr::Address;

/// Imported symbols from bitcode file.
pub static SYMBOLS: [(&'static str, Address<c_void>); 0] = [];

/// Initialize exported symbols with addresses of **GFP**.
pub fn initialize<CBs: Callbacks, Alloc: Allocator>(_: &mut JIT<CBs, Alloc>) {{ }}
"
    )?;

    Ok(())
}

fn create_env_bitcode(
    imported_symbols: &[String],
    exported_symbols: &[String],
) -> Result<(), IOError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(ENV_BITCODE_RS)?;

    // Step 1.1: Write prologue for imported symbols
    write!(
        file,
        "\
//! Imported/exported symbols from bitcode file.

use core::ffi::c_void;
use core::sync::atomic::AtomicPtr;
use core::sync::atomic::Ordering as AtomicOrdering;
use core::mem;
use core::ptr;

use crate::jit::allocator::Allocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::jit::JIT;
use crate::utils::addr::Address;

use lazy_static::lazy_static;

lazy_static! {{
    /// Imported symbols from bitcode file.
    pub static ref SYMBOLS: [(&'static str, Address<c_void>); {}] = [
",
        imported_symbols.len()
    )?;

    // Step 1.2: Dump imported symbols
    for symbol in imported_symbols.iter() {
        writeln!(
            file,
            "\t\t(\"{}\", unsafe {{ Address::new({}) }}),",
            symbol, symbol
        )?;
    }

    // Step 1.3: Write epilogue for imported symbols
    writeln!(
        file,
        "\t];
}}"
    )?;

    writeln!(file, "")?;

    writeln!(file, "extern \"C\" {{")?;
    for symbol in imported_symbols.iter() {
        writeln!(file, "\t/// Imported bitcode symbol \"{}\"", symbol)?;
        writeln!(file, "\tstatic {}: *const c_void;", symbol)?;
    }

    writeln!(file, "}}")?;

    writeln!(file, "")?;

    for symbol in exported_symbols {
        // Step 2.1: Create indirektion for external symbols
        writeln!(
            file,
            "\
#[allow(non_upper_case_globals)]
static __bitcode_{}: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
",
            symbol
        )?;

        // Step 2.2: Create wrapper functions for external symbols
        writeln!(
            file,
            "\
/// Exported bitcode symbol \"{symbol}\"
#[no_mangle]
pub fn {symbol}(arg0: usize, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> usize {{
    let ptr = __bitcode_{symbol}.load(AtomicOrdering::Relaxed);
    let function: fn(usize, usize, usize, usize, usize, usize) -> usize = unsafe {{ mem::transmute(ptr) }};
    function(arg0, arg1, arg2, arg3, arg4, arg5)
}}
"
        )?;
    }

    // Step 2.3: Create initialization function for external functions
    writeln!(
        file,
        "\
/// Initialize exported symbols with addresses of **GFP**.
pub fn initialize<CBs: Callbacks, Alloc: Allocator>(jit: &mut JIT<CBs, Alloc>) {{"
    )?;
    for symbol in exported_symbols {
        writeln!(file, "    __bitcode_{symbol}.store(jit.address(\"{symbol}\").unwrap().as_ptr(), AtomicOrdering::Relaxed);")?;
    }
    writeln!(file, "}}")?;

    Ok(())
}

fn main() -> Result<(), BuildError> {
    // Rerun build script, if TARGET_BITCODE environment variables has changed
    println!("cargo::rerun-if-env-changed=TARGET_BITCODE");

    // Check if thread_local environment variable exists
    let target_bitcode = match env::var("TARGET_BITCODE") {
        Ok(target_bitcode) => target_bitcode,
        Err(_) => {
            if let Err(error) = create_empty_env_bitcode() {
                println!(
                    "cargo::error=Unable to create {}: {}",
                    ENV_BITCODE_RS, error
                );
                return Err(BuildError::new());
            };

            return Ok(());
        }
    };

    // Process externally defined symbols
    //
    // nm --format=posix --extern-only --defined-only $TARGET_BITCODE
    const COMMAND: &str = "llvm-nm";
    let mut cmd = Command::new(COMMAND);
    cmd.arg("--format=posix")
        .arg("--extern-only")
        .arg("--defined-only")
        .arg(&target_bitcode);
    let exported_symbols = match cmd.output() {
        Ok(output) => {
            let mut exported_symbols = Vec::new();
            for line in String::from_utf8(output.stdout).unwrap().split('\n') {
                if line.is_empty() {
                    continue;
                }

                let mut rows = line.split(" ");
                if let (Some(symbol), Some(section)) = (rows.next(), rows.next()) {
                    if section == "T" {
                        exported_symbols.push(symbol.to_string());
                        continue;
                    }
                }

                println!("cargo::error=Invalid output of {}: {}", COMMAND, line);
                return Err(BuildError::new());
            }
            exported_symbols
        }
        Err(error) => {
            println!("cargo::error=Invocation of {} failed: {}", COMMAND, error);
            return Err(BuildError::new());
        }
    };

    // Process externally undefined symbols
    //
    // nm --format=just-symbol --extern-only --undefined-only $TARGET_BITCODE
    let mut cmd = Command::new(COMMAND);
    cmd.arg("--format=just-symbols")
        .arg("--extern-only")
        .arg("--undefined-only")
        .arg(&target_bitcode);
    let imported_symbols = match cmd.output() {
        Ok(output) => {
            let mut imported_symbols = Vec::new();
            for line in String::from_utf8(output.stdout).unwrap().split('\n') {
                if line.is_empty() {
                    continue;
                }

                imported_symbols.push(line.to_string());
            }
            imported_symbols
        }
        Err(error) => {
            println!("cargo::error=Invocation of {} failed: {}", COMMAND, error);
            return Err(BuildError::new());
        }
    };

    if let Err(error) = create_env_bitcode(&imported_symbols, &exported_symbols) {
        println!(
            "cargo::error=Unable to create {}: {}",
            ENV_BITCODE_RS, error
        );
        return Err(BuildError::new());
    };

    Ok(())
}
