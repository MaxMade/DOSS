extern crate std;

/// Initilize (optional) logging for tests
pub fn init() {
    let _ = env_logger::builder().is_test(true).try_init();
}

pub struct LogWriter {
    level: log::Level,
}

impl LogWriter {
    pub fn new(level: log::Level) -> Self {
        Self { level }
    }
}

impl core::fmt::Write for LogWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        match self.level {
            log::Level::Error => log::error!("{}", s),
            log::Level::Warn => log::warn!("{}", s),
            log::Level::Info => log::info!("{}", s),
            log::Level::Debug => log::debug!("{}", s),
            log::Level::Trace => log::trace!("{}", s),
        }

        Ok(())
    }
}
