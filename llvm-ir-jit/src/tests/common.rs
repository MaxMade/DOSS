extern crate std;

/// Initilize (optional) logging for tests
pub fn init() {
    let _ = env_logger::builder().is_test(true).try_init();
}

pub struct CoreWriteAdapter<Writer: std::io::Write>(Writer);

impl<Writer: std::io::Write> CoreWriteAdapter<Writer> {
    pub fn new(writer: Writer) -> Self {
        Self { 0: writer }
    }
}

impl<Writer: std::io::Write> core::fmt::Write for CoreWriteAdapter<Writer> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        write!(self.0, "{}", s).unwrap();
        return Ok(());
    }
}
