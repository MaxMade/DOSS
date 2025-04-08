use std::env;
use std::error::Error;
use std::fmt::Display;
use std::fs::OpenOptions;
use std::io::Error as IOError;
use std::io::Write;
use std::path::Path;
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

fn path_bitcode_asm() -> String {
    let out_dir = env::var("OUT_DIR").unwrap();
    format!("{out_dir}/bitcode.S")
}

fn path_bitcode_obj() -> String {
    let out_dir = env::var("OUT_DIR").unwrap();
    format!("{out_dir}/bitcode.o")
}

fn path_bitcode_lib() -> String {
    let out_dir = env::var("OUT_DIR").unwrap();
    format!("{out_dir}/libbitcode.a")
}

fn assemble() -> Result<(), IOError> {
    let out_dir = env::var("OUT_DIR").unwrap();

    const AS: &str = "as";
    let mut cmd = Command::new(AS);
    cmd.arg(path_bitcode_asm())
        .arg("-o")
        .arg(path_bitcode_obj());

    match cmd.status() {
        Ok(exit_code) => {
            if !exit_code.success() {
                panic!(
                    "Unexpected exit code of assembler invocation: {}",
                    exit_code
                );
            }
        }
        Err(error) => {
            return Err(error);
        }
    }

    const AR: &str = "ar";
    let mut cmd = Command::new(AR);
    cmd.arg("rcs")
        .arg(path_bitcode_lib())
        .arg(path_bitcode_obj());

    match cmd.status() {
        Ok(exit_code) => {
            if !exit_code.success() {
                panic!(
                    "Unexpected exit code of archiving utility invocation: {}",
                    exit_code
                );
            }
        }
        Err(error) => {
            return Err(error);
        }
    }

    println!("cargo::rustc-link-search=native={}", out_dir);
    println!("cargo::rustc-link-lib=static=bitcode");
    Ok(())
}

fn create_empty_env_asm() -> Result<(), IOError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path_bitcode_asm())?;

    write!(
        file,
        "\
.global RAW_BITCODE
.global RAW_BITCODE_SIZE

.section .rodata

.align 8
RAW_BITCODE:
RAW_BITCODE_END:


.align 8
RAW_BITCODE_SIZE:
	.quad RAW_BITCODE_END - RAW_BITCODE

"
    )?;

    Ok(())
}

fn create_env_asm(target_bitcode: &str) -> Result<(), IOError> {
    let target_bitcode = shellexpand::tilde(target_bitcode);
    let target_bitcode = shellexpand::env(&target_bitcode).unwrap();

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path_bitcode_asm())?;

    write!(
        file,
        "\
.global RAW_BITCODE
.global RAW_BITCODE_SIZE

.section .rodata

.align 8
RAW_BITCODE:
	.incbin \"{target_bitcode}\"
RAW_BITCODE_END:


.align 8
RAW_BITCODE_SIZE:
	.quad RAW_BITCODE_END - RAW_BITCODE

"
    )?;

    Ok(())
}

const ENV_BITCODE_RS: &str = "./src/env/bitcode.rs";

fn create_empty_env_rs() -> Result<(), IOError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(ENV_BITCODE_RS)?;

    write!(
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
    )?;

    Ok(())
}

fn create_env_rs(imported_symbols: &[String], exported_symbols: &[String]) -> Result<(), IOError> {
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
            "\t\t(\"{}\", unsafe {{ Address::new((&{} as *const *const c_void) as *const c_void) }}),",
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
            "static __bitcode_{}: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());",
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
    if ptr.is_null() {{
        panic!(\"Use of uninitialized symbol: {symbol}\");
    }}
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

    writeln!(file, "")?;

    // Step 3: Include bitcode file
    writeln!(
        file,
        "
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
"
    )?;
    Ok(())
}

fn main() -> Result<(), BuildError> {
    // Rerun build script, if CFLAGS or TARGET_BITCODE environment variables has changed
    println!("cargo::rerun-if-env-changed=CFLAGS");

    // Check if thread_local environment variable exists
    let target_bitcode = match env::var("TARGET_BITCODE") {
        Ok(target_bitcode) => target_bitcode,
        Err(_) => {
            if let Err(error) = create_empty_env_rs() {
                println!(
                    "cargo::error=unable to create {}: {}",
                    ENV_BITCODE_RS, error
                );
                return Err(BuildError::new());
            };

            if let Err(error) = create_empty_env_asm() {
                println!(
                    "cargo::error=unable to create {}: {}",
                    path_bitcode_asm(),
                    error
                );
                return Err(BuildError::new());
            };

            if let Err(error) = assemble() {
                println!(
                    "cargo::error=unable to create {}: {}",
                    path_bitcode_obj(),
                    error
                );
                return Err(BuildError::new());
            };

            return Ok(());
        }
    };

    let path = Path::new(&target_bitcode);
    match path.exists() {
        true => println!("cargo:rerun-if-changed={}", path.display()),
        false => {
            println!(
                "cargo::error=unable to process {}: {}",
                path.display(),
                std::io::Error::from(std::io::ErrorKind::NotFound)
            );
            return Err(BuildError::new());
        }
    }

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
                    } else {
                        println!("cargo::warning=externally defined symbol `{}` in section `{}` will be ignored", symbol, section);
                    }
                } else {
                    println!("cargo::error=invalid output of {}: {}", COMMAND, line);
                    return Err(BuildError::new());
                }
            }
            exported_symbols
        }
        Err(error) => {
            println!("cargo::error=invocation of {} failed: {}", COMMAND, error);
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
            println!("cargo::error=invocation of {} failed: {}", COMMAND, error);
            return Err(BuildError::new());
        }
    };

    if let Err(error) = create_env_rs(&imported_symbols, &exported_symbols) {
        println!(
            "cargo::error=unable to create {}: {}",
            ENV_BITCODE_RS, error
        );
        return Err(BuildError::new());
    };

    if let Err(error) = create_env_asm(&target_bitcode) {
        println!(
            "cargo::error=unable to create {}: {}",
            path_bitcode_asm(),
            error
        );
        return Err(BuildError::new());
    };

    if let Err(error) = assemble() {
        println!(
            "cargo::error=unable to create {}: {}",
            path_bitcode_obj(),
            error
        );
        return Err(BuildError::new());
    };

    Ok(())
}
