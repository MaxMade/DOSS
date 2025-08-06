//! Imported symbols from `libc` crate

use alloc::collections::btree_map::BTreeMap;

#[cfg(feature = "std")]
use libc;

#[cfg(feature = "std")]
use lazy_static::lazy_static;

#[cfg(feature = "std")]
lazy_static! {
    /// Export symbols from libc
    pub static ref SYMBOLS: BTreeMap<&'static str, usize> = {
        let mut symbols = BTreeMap::new();

        symbols.insert("atoi", libc::atoi as usize);
        symbols.insert("clock_gettime", libc::clock_gettime as usize);
        symbols.insert("fprintf", libc::fprintf as usize);
        symbols.insert("printf", libc::printf as usize);
        symbols.insert("putchar", libc::putchar as usize);
        symbols.insert("puts", libc::puts as usize);
        symbols.insert("stderr", unsafe { libc::fdopen(libc::STDERR_FILENO, c"w".as_ptr()) } as usize);
        symbols.insert("stdout", unsafe { libc::fdopen(libc::STDOUT_FILENO, c"w".as_ptr()) } as usize);
        symbols.insert("malloc", libc::malloc as usize);
        symbols.insert("free", libc::free as usize);
        symbols.insert("strcmp", libc::strcmp as usize);
        symbols.insert("strcpy", libc::strcpy as usize);
        symbols.insert("strlen", libc::strlen as usize);
        symbols.insert("strtol", libc::strtol as usize);
        symbols.insert("pthread_create", libc::pthread_create as usize);
        symbols.insert("pthread_join", libc::pthread_join as usize);
        symbols.insert("abort", libc::abort as usize);
        symbols.insert("srand", libc::srand as usize);
        symbols.insert("rand", libc::rand as usize);

        symbols
    };
}

#[cfg(not(feature = "std"))]
/// Export symbols from libc
pub static SYMBOLS: BTreeMap<&'static str, usize> = BTreeMap::new();
