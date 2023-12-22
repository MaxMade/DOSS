extern crate std;

/// Initilize (optional) logging for tests
pub fn init() {
    let _ = env_logger::builder().is_test(true).try_init();
}

pub struct WriteAdapter<T: std::io::Write>(T);

impl<T: std::io::Write> WriteAdapter<T> {
    pub fn new(t: T) -> Self {
        Self(t)
    }
}

impl<T: std::io::Write> core::fmt::Write for WriteAdapter<T> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write!(self.0, "{}", s).unwrap();
        Ok(())
    }
}
