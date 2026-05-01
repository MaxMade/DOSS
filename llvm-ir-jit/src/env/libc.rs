//! Imported symbols from `libc` crate

#[cfg(feature = "std")]
use libc;

#[cfg(feature = "std")]
use lazy_static::lazy_static;

use crate::utils::addr::Address;
use core::ffi::c_void;

/// Redirected output for `test`ing.
#[cfg(all(test, feature = "std"))]
pub mod test_output {
    use core::ffi::{c_char, c_int, c_size_t, c_ssize_t, c_void, CStr};
    use core::slice;

    use alloc::string::String;

    use crate::jit::{ticketlock::TicketLock, user_callbacks::UserspaceCallbacks};

    /// Capture of `stdout`, and `stderr`.
    pub static TEST_OUTPUT: TicketLock<String, UserspaceCallbacks> = TicketLock::new(String::new());

    /// Redirection for `write`.
    #[unsafe(no_mangle)]
    pub extern "C" fn __test_write(fd: c_int, buf: *const c_void, nbyte: c_size_t) -> c_ssize_t {
        let _ = fd;

        if fd == libc::STDOUT_FILENO {
            let slice: &[u8] = unsafe { slice::from_raw_parts(buf.cast(), nbyte) };

            let mut output = TEST_OUTPUT.lock();

            for c in slice.iter() {
                output.push(char::from_u32(*c as _).unwrap());
            }
        }

        nbyte as _
    }

    /// Redirection for `putc`.
    #[unsafe(no_mangle)]
    pub extern "C" fn __test_putc(c: c_int) -> c_int {
        let mut output = TEST_OUTPUT.lock();
        output.push(char::from_u32(c as _).unwrap());
        c
    }

    /// Redirection for `puts`.
    #[unsafe(no_mangle)]
    pub extern "C" fn __test_puts(s: *const c_char) -> c_int {
        let str = unsafe { CStr::from_ptr(s) };

        let mut output = TEST_OUTPUT.lock();

        for c in str.to_bytes() {
            output.push(char::from_u32(*c as _).unwrap());
        }

        output.push('\n');

        0
    }

    extern "C" {
        /// Redirection for `printf`.
        pub fn __test_printf(format: *const c_char, ...) -> c_int;

        /// Redirection for `fprintf`.
        pub fn __test_fprintf(file: *mut c_void, format: *const c_char, ...) -> c_int;
    }
}

#[cfg(feature = "std")]
lazy_static! {
    /// Export symbols from libc
    pub static ref SYMBOLS: [(&'static str, Address<c_void>); 25] = [
        ("atoi", Address::from(libc::atoi as *const c_void)),
        ("clock_gettime", Address::from(libc::clock_gettime as *const c_void)),

        #[cfg(not(all(test, feature = "std")))]
        ("fprintf", Address::from(libc::fprintf as *const c_void)),
        #[cfg(all(test, feature = "std"))]
        ("fprintf", Address::from(test_output::__test_fprintf as *const c_void)),

        #[cfg(not(all(test, feature = "std")))]
        ("printf", Address::from(libc::printf as *const c_void)),
        #[cfg(all(test, feature = "std"))]
        ("printf", Address::from(test_output::__test_printf as *const c_void)),

        #[cfg(not(all(test, feature = "std")))]
        ("putchar", Address::from(libc::putchar as *const c_void)),
        #[cfg(all(test, feature = "std"))]
        ("putchar", Address::from(test_output::__test_putc as *const c_void)),

        #[cfg(not(all(test, feature = "std")))]
        ("puts", Address::from(libc::puts as *const c_void)),
        #[cfg(all(test, feature = "std"))]
        ("puts", Address::from(test_output::__test_puts as *const c_void)),

        #[cfg(not(all(test, feature = "std")))]
        ("stderr", {
            let ptr = unsafe { libc::fdopen(libc::STDERR_FILENO, c"w".as_ptr()) } as *const c_void;
            let tmp = alloc::boxed::Box::new(ptr);
            // TODO: Fix memory leak here...
            Address::from(alloc::boxed::Box::into_raw(tmp) as *const c_void)
        }),
        #[cfg(all(test, feature = "std"))]
        ("stderr", Address::from(core::ptr::null_mut())),

        #[cfg(not(all(test, feature = "std")))]
        ("stdout", {
            let ptr = unsafe { libc::fdopen(libc::STDERR_FILENO, c"w".as_ptr()) } as *const c_void;
            let tmp = alloc::boxed::Box::new(ptr);
            // TODO: Fix memory leak here...
            Address::from(alloc::boxed::Box::into_raw(tmp) as *const c_void)
        }),
        #[cfg(all(test, feature = "std"))]
        ("stdout", Address::from(core::ptr::null_mut())),

        ("open", Address::from(libc::open as *const c_void)),
        ("read", Address::from(libc::read as *const c_void)),
        ("fstat", Address::from(libc::fstat as *const c_void)),
        ("close", Address::from(libc::close as *const c_void)),

        ("malloc", Address::from(libc::malloc as *const c_void)),
        ("free", Address::from(libc::free as *const c_void)),
        ("strcmp", Address::from(libc::strcmp as *const c_void)),
        ("strcpy", Address::from(libc::strcpy as *const c_void)),
        ("strlen", Address::from(libc::strlen as *const c_void)),
        ("strtol", Address::from(libc::strtol as *const c_void)),
        ("pthread_create", Address::from(libc::pthread_create as *const c_void)),
        ("pthread_join", Address::from(libc::pthread_join as *const c_void)),
        ("abort", Address::from(libc::abort as *const c_void)),
        ("srand", Address::from(libc::srand as *const c_void)),
        ("rand", Address::from(libc::rand as *const c_void)),
        ("perror", Address::from(libc::perror as *const c_void)),
        ("syscall", Address::from(libc::syscall as *const c_void)),
    ];
}

#[cfg(not(feature = "std"))]
/// Imported symbols from libc
pub static SYMBOLS: [(&'static str, Address<c_void>); 0] = [];
