//! Imported symbols from `libc` crate

use core::ffi::c_void;

#[cfg(feature = "std")]
use libc;

#[cfg(feature = "std")]
use lazy_static::lazy_static;

use crate::utils::addr::Address;

#[cfg(feature = "std")]
lazy_static! {
    /// Imported symbols from libc
    pub static ref SYMBOLS: [(&'static str, Address<c_void>); 14] = [
        ("atoi", Address::new(libc::atoi as *const c_void)),
        ("clock_gettime", Address::new(libc::clock_gettime as *const c_void)),
        ("fprintf", Address::from(libc::fprintf as *const c_void)),
        ("printf", Address::from(libc::printf as *const c_void)),
        ("putchar", Address::from(libc::putchar as *const c_void)),
        ("puts", Address::from(libc::puts as *const c_void)),
        ("stderr", unsafe { Address::from(libc::fdopen(libc::STDERR_FILENO, c"w".as_ptr()) as *const c_void) }),
        ("stdout", unsafe { Address::from(libc::fdopen(libc::STDOUT_FILENO, c"w".as_ptr()) as *const c_void) }),
        ("strcmp", Address::from(libc::strcmp as *const c_void)),
        ("strcpy", Address::from(libc::strcpy as *const c_void)),
        ("strlen", Address::from(libc::strlen as *const c_void)),
        ("strtol", Address::from(libc::strtol as *const c_void)),
        ("pthread_create", Address::from(libc::pthread_create as *const c_void)),
        ("pthread_join", Address::from(libc::pthread_join as *const c_void))
    ];
}

#[cfg(not(feature = "std"))]
/// Imported symbols from libc
pub static SYMBOLS: [(&'static str, Address<c_void>); 0] = [];
