//! Freestanding implementation of [`Log`](log::Log).

use core::fmt::Write;

use log::{Level, Log};

use crate::jit::callbacks::Callbacks;
use crate::jit::freestanding_callbacks::FreestandingCallbacks;
use crate::utils::ticketlock::TicketLock;

struct InternalLogger<const BUFFER_LEN: usize> {
    buffer: [char; BUFFER_LEN],
    pos: usize,
}

impl<const BUFFER_LEN: usize> InternalLogger<BUFFER_LEN> {
    const fn new() -> Self {
        Self {
            buffer: ['\0'; BUFFER_LEN],
            pos: 0,
        }
    }

    fn flush(&mut self) {
        for c in &self.buffer[0..self.pos] {
            FreestandingCallbacks::putchar(*c);
        }
        self.pos = 0;
    }
}

impl<const BUFFER_LEN: usize> Write for InternalLogger<BUFFER_LEN> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            if self.pos >= BUFFER_LEN {
                break;
            }

            self.buffer[self.pos] = c;
            self.pos += 1;
        }

        Ok(())
    }
}

/// Freestanding implementation of [`Log`](log::Log).
pub struct Logger<const BUFFER_LEN: usize>(TicketLock<InternalLogger<BUFFER_LEN>>);

/// Default freestanding [`Logger`].
pub static FREESTANDING_LOGGER: Logger<512> = Logger(TicketLock::new(InternalLogger::new()));

impl<const BUFFER_LEN: usize> Log for Logger<BUFFER_LEN> {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        if cfg!(debug_assertions) {
            metadata.level() <= Level::Trace
        } else {
            metadata.level() <= Level::Info
        }
    }

    fn log(&self, record: &log::Record) {
        let mut logger = self.0.lock();
        let level = record.level();
        let args = record.args();
        if logger
            .write_fmt(format_args!("[{: >5}]: {}", level, args))
            .is_err()
        {
            // XXX: As panic! uses log::error! internally, this function must not panic. Therefore,
            // we use a busy loop here.
            loop {}
        }
    }

    fn flush(&self) {
        let mut logger = self.0.lock();
        logger.flush();
    }
}
