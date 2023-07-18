#![cfg(test)]

extern crate std;

use std::io;

/// Initilize (optional) logging for tests
pub(crate) fn init() {
    let _ = env_logger::builder().is_test(true).try_init();
}

/// Wrapper for implementing core::format::write trait
pub struct WriteWrapper<T: Sized + std::io::Write>(T);

impl<T: Sized + io::Write> WriteWrapper<T> {
    pub fn new(t: T) -> Self {
        Self { 0: t }
    }
}

impl<T: Sized + std::io::Write> core::fmt::Write for WriteWrapper<T> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes()).unwrap();
        self.0.flush().unwrap();
        Ok(())
    }
}
