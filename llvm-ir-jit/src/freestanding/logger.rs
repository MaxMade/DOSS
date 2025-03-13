//! Freestanding implementation of [`Log`].

use core::cell::UnsafeCell;
use core::fmt::Write;

use log::Log;

use crate::jit::callbacks::Callbacks;
use crate::jit::freestanding_callbacks::FreestandingCallbacks;

struct InternalLogger {}

impl InternalLogger {
    const fn new() -> Self {
        Self {}
    }

    fn flush(&mut self) {
        /* Currently nothing to do here! */
    }
}

impl Write for InternalLogger {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            FreestandingCallbacks::putchar(c);
        }

        Ok(())
    }
}

/// Freestanding implementation of [`Log`].
pub struct Logger(UnsafeCell<InternalLogger>);

unsafe impl Send for Logger {}
unsafe impl Sync for Logger {}

/// Default freestanding [`Logger`].
pub static FREESTANDING_LOGGER: Logger = Logger(UnsafeCell::new(InternalLogger::new()));

impl Log for Logger {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        let logger = unsafe { &mut *self.0.get() };
        let level = record.level();
        let args = record.args();
        if logger
            .write_fmt(format_args!("[{: >5}]: {}\n", level, args))
            .is_err()
        {
            // XXX: As panic! uses log::error! internally, this function must not panic. Therefore,
            // we use a busy loop here.
            loop {}
        }
    }

    fn flush(&self) {
        let logger = unsafe { &mut *self.0.get() };
        logger.flush()
    }
}
