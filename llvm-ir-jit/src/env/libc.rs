//! Imported symbols from [`libc`] crate

use core::{ffi::c_void, ptr::NonNull};

use libc;

#[cfg(feature = "std")]
/// List of imported symbols from [`libc`].
pub const SYMBOLS: &[(&'static str, NonNull<c_void>)] = &[
    ("atoi", unsafe {
        NonNull::new_unchecked(libc::atoi as *mut c_void)
    }),
    ("clock_gettime", unsafe {
        NonNull::new_unchecked(libc::clock_gettime as *mut c_void)
    }),
    ("printf", unsafe {
        NonNull::new_unchecked(libc::printf as *mut c_void)
    }),
    ("puts", unsafe {
        NonNull::new_unchecked(libc::puts as *mut c_void)
    }),
    ("strcmp", unsafe {
        NonNull::new_unchecked(libc::strcmp as *mut c_void)
    }),
    ("strcpy", unsafe {
        NonNull::new_unchecked(libc::strcpy as *mut c_void)
    }),
    ("strlen", unsafe {
        NonNull::new_unchecked(libc::strlen as *mut c_void)
    }),
    ("strtol", unsafe {
        NonNull::new_unchecked(libc::strtol as *mut c_void)
    }),
];
