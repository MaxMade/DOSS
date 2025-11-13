//! Freestanding implementation of [`Log`].

use core::cell::UnsafeCell;
use core::fmt::Write;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering as AtomicOrdering;

use log::Log;

use crate::jit::callbacks::Callbacks;
use crate::jit::freestanding_callbacks::FreestandingCallbacks;

struct InternalLogger {
    enabled: AtomicBool,
}

impl InternalLogger {
    const fn new() -> Self {
        Self {
            enabled: AtomicBool::new(true),
        }
    }

    /// Enable logging.
    pub fn enable(&self) {
        self.enabled.store(true, AtomicOrdering::Relaxed);
    }

    /// Disable logging temporarily.
    pub fn disable(&self) {
        self.enabled.store(false, AtomicOrdering::Relaxed);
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

impl Logger {
    /// Enable logging.
    pub fn enable(&self) {
        let logger = unsafe { &*self.0.get() };
        logger.enable();
    }

    /// Diable logging temporarily.
    pub fn disable(&self) {
        let logger = unsafe { &*self.0.get() };
        logger.disable();
    }
}

impl Log for Logger {
    fn enabled(&self, _: &log::Metadata) -> bool {
        let logger = unsafe { &*self.0.get() };
        logger.enabled.load(AtomicOrdering::Relaxed)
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
